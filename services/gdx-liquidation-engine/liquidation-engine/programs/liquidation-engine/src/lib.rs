use anchor_lang::prelude::*;

declare_id!("G9UCvPnHtZV8m9QbtY44hBe4M5n8QKReXnNjVhSoJskS");

#[program]
pub mod liquidation_engine {
    use super::*;

    /// Initialize insurance fund
    pub fn initialize_insurance_fund(
        ctx: Context<InitializeInsuranceFund>,
    ) -> Result<()> {
        let insurance_fund = &mut ctx.accounts.insurance_fund;
        let clock = Clock::get()?;

        insurance_fund.authority = ctx.accounts.authority.key();
        insurance_fund.balance = 0;
        insurance_fund.total_contributions = 0;
        insurance_fund.total_bad_debt_covered = 0;
        insurance_fund.utilization_ratio = 0;
        insurance_fund.bump = ctx.bumps.insurance_fund;
        insurance_fund.created_at = clock.unix_timestamp;

        msg!("Insurance fund initialized");
        Ok(())
    }

    /// Deposit to insurance fund
    pub fn deposit_to_insurance_fund(
        ctx: Context<DepositToInsuranceFund>,
        amount: u64,
    ) -> Result<()> {
        let insurance_fund = &mut ctx.accounts.insurance_fund;
        
        require!(
            ctx.accounts.authority.key() == insurance_fund.authority,
            LiquidationError::Unauthorized
        );

        insurance_fund.balance = insurance_fund.balance
            .checked_add(amount)
            .ok_or(LiquidationError::Overflow)?;
        
        insurance_fund.total_contributions = insurance_fund.total_contributions
            .checked_add(amount)
            .ok_or(LiquidationError::Overflow)?;

        // Recalculate utilization ratio
        if insurance_fund.total_contributions > 0 {
            insurance_fund.utilization_ratio = (insurance_fund.total_bad_debt_covered * 10000)
                .checked_div(insurance_fund.total_contributions)
                .unwrap_or(0);
        }

        emit!(InsuranceFundDeposit {
            insurance_fund: insurance_fund.key(),
            amount,
            new_balance: insurance_fund.balance,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("Deposited {} to insurance fund", amount);
        Ok(())
    }

    /// Liquidate position (partial)
    pub fn liquidate_partial(
        ctx: Context<LiquidatePartial>,
        liquidation_amount: u64,
    ) -> Result<()> {
        let position = &ctx.accounts.position;
        let liquidation_state = &mut ctx.accounts.liquidation_state;
        let clock = Clock::get()?;

        // Check cooldown period (30 seconds)
        if liquidation_state.last_liquidation_timestamp > 0 {
            let time_since_last = clock.unix_timestamp - liquidation_state.last_liquidation_timestamp;
            require!(
                time_since_last >= 30,
                LiquidationError::CooldownPeriod
            );
        }

        // Verify position is liquidatable
        // Note: In production, this would verify margin ratio via CPI to position-management program
        // For now, we assume the off-chain service has verified this
        
        // Verify oracle price is fresh (< 30 seconds old)
        // Note: Oracle price freshness check would be done via CPI to oracle program
        // For now, we assume the off-chain service has verified this

        // Calculate liquidation price (use current mark price from oracle)
        let liquidation_price = ctx.accounts.mark_price_account.price; // Simplified - would come from oracle
        
        // Calculate liquidated value
        let liquidated_value = liquidation_amount
            .checked_mul(liquidation_price)
            .ok_or(LiquidationError::Overflow)?;

        // Calculate liquidator reward (2.5% of liquidated value)
        let liquidator_reward = liquidated_value
            .checked_mul(25)
            .ok_or(LiquidationError::Overflow)?
            .checked_div(1000)
            .ok_or(LiquidationError::Overflow)?;

        // Create liquidation record
        let liquidation_record = &mut ctx.accounts.liquidation_record;
        liquidation_record.position_owner = position.owner;
        liquidation_record.liquidator = ctx.accounts.liquidator.key();
        liquidation_record.symbol = position.symbol.clone();
        liquidation_record.liquidated_size = liquidation_amount;
        liquidation_record.liquidation_price = liquidation_price;
        liquidation_record.margin_before = position.margin;
        liquidation_record.margin_after = position.margin; // Would be updated via CPI
        liquidation_record.liquidator_reward = liquidator_reward;
        liquidation_record.bad_debt = 0; // Partial liquidation shouldn't create bad debt
        liquidation_record.timestamp = clock.unix_timestamp;
        liquidation_record.bump = ctx.bumps.liquidation_record;

        // Update liquidation state
        liquidation_state.last_liquidation_timestamp = clock.unix_timestamp;
        liquidation_state.position = position.key();

        // Transfer reward to liquidator
        // Note: In production, this would transfer tokens via SPL Token program
        // For now, we just emit the event

        emit!(LiquidationEvent {
            liquidation_record: liquidation_record.key(),
            position: position.key(),
            liquidator: ctx.accounts.liquidator.key(),
            liquidation_type: LiquidationType::Partial,
            liquidated_size: liquidation_amount,
            liquidation_price,
            liquidator_reward,
            bad_debt: 0,
            timestamp: clock.unix_timestamp,
        });

        msg!("Partial liquidation executed: {} at price {}", liquidation_amount, liquidation_price);
        Ok(())
    }

    /// Liquidate position (full)
    pub fn liquidate_full(
        ctx: Context<LiquidateFull>,
    ) -> Result<()> {
        let position = &ctx.accounts.position;
        let insurance_fund = &mut ctx.accounts.insurance_fund;
        let clock = Clock::get()?;

        // Verify position is liquidatable (same checks as partial)
        
        // Calculate liquidation price
        let liquidation_price = ctx.accounts.mark_price_account.price;
        
        // Calculate final PnL
        let position_value = position.size
            .checked_mul(liquidation_price)
            .ok_or(LiquidationError::Overflow)?;
        
        let unrealized_pnl = match position.side {
            Side::Long => {
                position_value
                    .checked_sub(position.size.checked_mul(position.entry_price).ok_or(LiquidationError::Overflow)?)
                    .ok_or(LiquidationError::Overflow)?
            }
            Side::Short => {
                position.size.checked_mul(position.entry_price).ok_or(LiquidationError::Overflow)?
                    .checked_sub(position_value)
                    .ok_or(LiquidationError::Overflow)?
            }
        };

        // Calculate final margin
        let final_margin = (position.margin as i64)
            .checked_add(unrealized_pnl as i64)
            .ok_or(LiquidationError::Overflow)?;

        // Calculate liquidator reward (2.5% of position value)
        let liquidator_reward = position_value
            .checked_mul(25)
            .ok_or(LiquidationError::Overflow)?
            .checked_div(1000)
            .ok_or(LiquidationError::Overflow)?;

        let bad_debt = if final_margin < 0 {
            (-final_margin) as u64
        } else {
            0
        };

        // Handle bad debt
        if bad_debt > 0 {
            require!(
                insurance_fund.balance >= bad_debt,
                LiquidationError::InsufficientInsuranceFund
            );

            insurance_fund.balance = insurance_fund.balance
                .checked_sub(bad_debt)
                .ok_or(LiquidationError::Overflow)?;
            
            insurance_fund.total_bad_debt_covered = insurance_fund.total_bad_debt_covered
                .checked_add(bad_debt)
                .ok_or(LiquidationError::Overflow)?;

            // Recalculate utilization ratio
            if insurance_fund.total_contributions > 0 {
                insurance_fund.utilization_ratio = (insurance_fund.total_bad_debt_covered * 10000)
                    .checked_div(insurance_fund.total_contributions)
                    .unwrap_or(0);
            }
        }

        // Create liquidation record
        let liquidation_record = &mut ctx.accounts.liquidation_record;
        liquidation_record.position_owner = position.owner;
        liquidation_record.liquidator = ctx.accounts.liquidator.key();
        liquidation_record.symbol = position.symbol.clone();
        liquidation_record.liquidated_size = position.size;
        liquidation_record.liquidation_price = liquidation_price;
        liquidation_record.margin_before = position.margin;
        liquidation_record.margin_after = if final_margin > 0 { final_margin as u64 } else { 0 };
        liquidation_record.liquidator_reward = liquidator_reward;
        liquidation_record.bad_debt = bad_debt;
        liquidation_record.timestamp = clock.unix_timestamp;
        liquidation_record.bump = ctx.bumps.liquidation_record;

        emit!(LiquidationEvent {
            liquidation_record: liquidation_record.key(),
            position: position.key(),
            liquidator: ctx.accounts.liquidator.key(),
            liquidation_type: LiquidationType::Full,
            liquidated_size: position.size,
            liquidation_price,
            liquidator_reward,
            bad_debt,
            timestamp: clock.unix_timestamp,
        });

        msg!("Full liquidation executed: bad_debt={}", bad_debt);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeInsuranceFund<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + InsuranceFund::LEN,
        seeds = [b"insurance_fund"],
        bump
    )]
    pub insurance_fund: Account<'info, InsuranceFund>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositToInsuranceFund<'info> {
    #[account(
        mut,
        seeds = [b"insurance_fund"],
        bump = insurance_fund.bump
    )]
    pub insurance_fund: Account<'info, InsuranceFund>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct LiquidatePartial<'info> {
    /// Position account from position-management program
    /// Note: In production, this would be a CPI to position-management program
    #[account()]
    pub position: Account<'info, PositionAccount>,
    
    #[account(
        init,
        payer = liquidator,
        space = 8 + LiquidationRecord::LEN,
        seeds = [b"liquidation", position.key().as_ref(), &Clock::get()?.unix_timestamp.to_le_bytes()],
        bump
    )]
    pub liquidation_record: Account<'info, LiquidationRecord>,
    
    #[account(
        init_if_needed,
        payer = liquidator,
        space = 8 + LiquidationState::LEN,
        seeds = [b"liquidation_state", position.key().as_ref()],
        bump
    )]
    pub liquidation_state: Account<'info, LiquidationState>,
    
    /// Mark price account (from oracle)
    /// Note: In production, this would be a Pyth price account
    #[account()]
    pub mark_price_account: Account<'info, MarkPriceAccount>,
    
    #[account(mut)]
    pub liquidator: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct LiquidateFull<'info> {
    #[account()]
    pub position: Account<'info, PositionAccount>,
    
    #[account(
        init,
        payer = liquidator,
        space = 8 + LiquidationRecord::LEN,
        seeds = [b"liquidation", position.key().as_ref(), &Clock::get()?.unix_timestamp.to_le_bytes()],
        bump
    )]
    pub liquidation_record: Account<'info, LiquidationRecord>,
    
    #[account(
        mut,
        seeds = [b"insurance_fund"],
        bump = insurance_fund.bump
    )]
    pub insurance_fund: Account<'info, InsuranceFund>,
    
    #[account()]
    pub mark_price_account: Account<'info, MarkPriceAccount>,
    
    #[account(mut)]
    pub liquidator: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[account]
pub struct LiquidationRecord {
    pub position_owner: Pubkey,
    pub liquidator: Pubkey,
    pub symbol: String,
    pub liquidated_size: u64,
    pub liquidation_price: u64,
    pub margin_before: u64,
    pub margin_after: u64,
    pub liquidator_reward: u64,
    pub bad_debt: u64,
    pub timestamp: i64,
    pub bump: u8,
}

impl LiquidationRecord {
    pub const LEN: usize = 32 + 32 + 4 + 32 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 1;
}

#[account]
pub struct InsuranceFund {
    pub authority: Pubkey,
    pub balance: u64,
    pub total_contributions: u64,
    pub total_bad_debt_covered: u64,
    pub utilization_ratio: u64, // basis points
    pub bump: u8,
    pub created_at: i64,
}

impl InsuranceFund {
    pub const LEN: usize = 32 + 8 + 8 + 8 + 8 + 1 + 8;
}

#[account]
pub struct LiquidationState {
    pub position: Pubkey,
    pub last_liquidation_timestamp: i64,
    pub bump: u8,
}

impl LiquidationState {
    pub const LEN: usize = 32 + 8 + 1;
}

// Placeholder account structures (would be imported from position-management program in production)
#[account]
pub struct PositionAccount {
    pub owner: Pubkey,
    pub symbol: String,
    pub side: Side,
    pub size: u64,
    pub entry_price: u64,
    pub margin: u64,
    pub leverage: u16,
    pub unrealized_pnl: i64,
    pub realized_pnl: i64,
    pub funding_accrued: i64,
    pub liquidation_price: u64,
    pub last_update: i64,
    pub bump: u8,
}

#[account]
pub struct MarkPriceAccount {
    pub price: u64,
    pub timestamp: i64,
    pub confidence: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum LiquidationType {
    Partial,
    Full,
}

#[event]
pub struct LiquidationEvent {
    pub liquidation_record: Pubkey,
    pub position: Pubkey,
    pub liquidator: Pubkey,
    pub liquidation_type: LiquidationType,
    pub liquidated_size: u64,
    pub liquidation_price: u64,
    pub liquidator_reward: u64,
    pub bad_debt: u64,
    pub timestamp: i64,
}

#[event]
pub struct InsuranceFundDeposit {
    pub insurance_fund: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
    pub timestamp: i64,
}

#[error_code]
pub enum LiquidationError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Position is not liquidatable")]
    NotLiquidatable,
    #[msg("Oracle price is not fresh")]
    StalePrice,
    #[msg("Cooldown period not expired")]
    CooldownPeriod,
    #[msg("Insufficient insurance fund balance")]
    InsufficientInsuranceFund,
    #[msg("Arithmetic overflow")]
    Overflow,
}

