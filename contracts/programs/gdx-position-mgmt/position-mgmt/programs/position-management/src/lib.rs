use anchor_lang::prelude::*;

declare_id!("Gdu24TgaP7HAuuBqBx4RKcBgGN29kKUodZFTKVmJNZYn");

#[program]
pub mod position_management {
    use super::*;

    /// Open a new leveraged position
    pub fn open_position(
        ctx: Context<OpenPosition>,
        symbol: String,
        side: Side,
        size: u64,
        leverage: u16,
        entry_price: u64,
    ) -> Result<()> {
        let position = &mut ctx.accounts.position;
        let user_account = &mut ctx.accounts.user_account;
        let clock = Clock::get()?;

        // Validate leverage tier
        let tier = get_leverage_tier(leverage, size)?;
        
        // Calculate required margin
        let position_value = size
            .checked_mul(entry_price)
            .ok_or(PositionError::Overflow)?;
        let initial_margin = position_value
            .checked_div(leverage as u64)
            .ok_or(PositionError::InvalidLeverage)?;
        
        // Validate sufficient collateral
        require!(
            user_account.total_collateral >= user_account.locked_collateral + initial_margin,
            PositionError::InsufficientMargin
        );

        // Calculate liquidation price
        let liquidation_price = calculate_liquidation_price(
            side,
            entry_price,
            leverage,
            tier.maintenance_margin_rate,
        )?;

        // Initialize position
        position.owner = ctx.accounts.owner.key();
        position.symbol = symbol.clone();
        position.side = side;
        position.size = size;
        position.entry_price = entry_price;
        position.margin = initial_margin;
        position.leverage = leverage;
        position.unrealized_pnl = 0;
        position.realized_pnl = 0;
        position.funding_accrued = 0;
        position.liquidation_price = liquidation_price;
        position.last_update = clock.unix_timestamp;
        position.bump = ctx.bumps.position;

        // Update user account
        user_account.locked_collateral = user_account
            .locked_collateral
            .checked_add(initial_margin)
            .ok_or(PositionError::Overflow)?;
        user_account.position_count = user_account
            .position_count
            .checked_add(1)
            .ok_or(PositionError::Overflow)?;

        // Emit event
        emit!(PositionOpened {
            position: position.key(),
            owner: position.owner,
            symbol: position.symbol.clone(),
            side: position.side,
            size,
            leverage,
            entry_price,
            margin: initial_margin,
            liquidation_price,
            timestamp: clock.unix_timestamp,
        });

        msg!("Opened position: {} {} {:?} at {}", size, symbol, side, entry_price);
        Ok(())
    }

    /// Modify an existing position
    pub fn modify_position(
        ctx: Context<ModifyPosition>,
        modification_type: ModificationType,
        size_delta: Option<i64>,
        margin_delta: Option<i64>,
        new_price: Option<u64>,
    ) -> Result<()> {
        let position = &mut ctx.accounts.position;
        let user_account = &mut ctx.accounts.user_account;
        let clock = Clock::get()?;

        match modification_type {
            ModificationType::IncreaseSize => {
                let delta = size_delta.ok_or(PositionError::InvalidModification)? as u64;
                let price = new_price.ok_or(PositionError::InvalidModification)?;
                
                // Calculate new entry price (weighted average)
                let old_value = position.size
                    .checked_mul(position.entry_price)
                    .ok_or(PositionError::Overflow)?;
                let new_value = delta
                    .checked_mul(price)
                    .ok_or(PositionError::Overflow)?;
                let total_value = old_value
                    .checked_add(new_value)
                    .ok_or(PositionError::Overflow)?;
                let new_size = position.size
                    .checked_add(delta)
                    .ok_or(PositionError::Overflow)?;
                
                position.entry_price = total_value
                    .checked_div(new_size)
                    .ok_or(PositionError::Overflow)?;
                position.size = new_size;
                
                // Calculate additional margin required
                let additional_margin = delta
                    .checked_mul(price)
                    .ok_or(PositionError::Overflow)?
                    .checked_div(position.leverage as u64)
                    .ok_or(PositionError::Overflow)?;
                
                position.margin = position.margin
                    .checked_add(additional_margin)
                    .ok_or(PositionError::Overflow)?;
                user_account.locked_collateral = user_account.locked_collateral
                    .checked_add(additional_margin)
                    .ok_or(PositionError::Overflow)?;
            }
            ModificationType::DecreaseSize => {
                let delta = size_delta.ok_or(PositionError::InvalidModification)? as u64;
                require!(delta <= position.size, PositionError::InvalidModification);
                
                // Calculate realized PnL for closed portion
                let price = new_price.ok_or(PositionError::InvalidModification)?;
                let pnl = calculate_realized_pnl(position.side, delta, price, position.entry_price)?;
                
                // Return margin proportionally
                let margin_returned = position.margin
                    .checked_mul(delta)
                    .ok_or(PositionError::Overflow)?
                    .checked_div(position.size)
                    .ok_or(PositionError::Overflow)?;
                
                position.size = position.size
                    .checked_sub(delta)
                    .ok_or(PositionError::Overflow)?;
                position.margin = position.margin
                    .checked_sub(margin_returned)
                    .ok_or(PositionError::Overflow)?;
                position.realized_pnl = position.realized_pnl
                    .checked_add(pnl)
                    .ok_or(PositionError::Overflow)?;
                
                user_account.locked_collateral = user_account.locked_collateral
                    .checked_sub(margin_returned)
                    .ok_or(PositionError::Overflow)?;
                user_account.total_pnl = user_account.total_pnl
                    .checked_add(pnl)
                    .ok_or(PositionError::Overflow)?;
            }
            ModificationType::AddMargin => {
                let delta = margin_delta.ok_or(PositionError::InvalidModification)? as u64;
                position.margin = position.margin
                    .checked_add(delta)
                    .ok_or(PositionError::Overflow)?;
                user_account.locked_collateral = user_account.locked_collateral
                    .checked_add(delta)
                    .ok_or(PositionError::Overflow)?;
            }
            ModificationType::RemoveMargin => {
                let delta = margin_delta.ok_or(PositionError::InvalidModification)? as u64;
                require!(delta <= position.margin, PositionError::InvalidModification);
                
                // Validate margin ratio after removal
                let new_margin = position.margin
                    .checked_sub(delta)
                    .ok_or(PositionError::Overflow)?;
                let position_value = position.size
                    .checked_mul(position.entry_price)
                    .ok_or(PositionError::Overflow)?;
                let margin_ratio = (new_margin as f64) / (position_value as f64);
                let tier = get_leverage_tier(position.leverage, position.size)?;
                
                require!(
                    margin_ratio >= tier.maintenance_margin_rate as f64,
                    PositionError::InsufficientMargin
                );
                
                position.margin = new_margin;
                user_account.locked_collateral = user_account.locked_collateral
                    .checked_sub(delta)
                    .ok_or(PositionError::Overflow)?;
            }
        }

        // Recalculate liquidation price
        let tier = get_leverage_tier(position.leverage, position.size)?;
        position.liquidation_price = calculate_liquidation_price(
            position.side,
            position.entry_price,
            position.leverage,
            tier.maintenance_margin_rate,
        )?;
        position.last_update = clock.unix_timestamp;

        emit!(PositionModified {
            position: position.key(),
            modification_type,
            size: position.size,
            margin: position.margin,
            timestamp: clock.unix_timestamp,
        });

        Ok(())
    }

    /// Close a position completely
    pub fn close_position(
        ctx: Context<ClosePosition>,
        exit_price: u64,
    ) -> Result<()> {
        let position = &mut ctx.accounts.position;
        let user_account = &mut ctx.accounts.user_account;
        let clock = Clock::get()?;

        // Calculate final realized PnL
        let realized_pnl = calculate_realized_pnl(
            position.side,
            position.size,
            exit_price,
            position.entry_price,
        )?;

        // Apply funding accrued
        let final_pnl = realized_pnl
            .checked_add(position.funding_accrued)
            .ok_or(PositionError::Overflow)?;

        // Calculate total return (margin + PnL, handle negative PnL)
        let _total_return = if final_pnl >= 0 {
            position.margin
                .checked_add(final_pnl as u64)
                .ok_or(PositionError::Overflow)?
        } else {
            let loss = (-final_pnl) as u64;
            position.margin
                .checked_sub(loss)
                .ok_or(PositionError::Underflow)?
        };

        // Update user account
        user_account.locked_collateral = user_account.locked_collateral
            .checked_sub(position.margin)
            .ok_or(PositionError::Overflow)?;
        
        // Update total collateral (handle negative PnL)
        if final_pnl >= 0 {
            user_account.total_collateral = user_account.total_collateral
                .checked_add(final_pnl as u64)
                .ok_or(PositionError::Overflow)?;
        } else {
            let loss = (-final_pnl) as u64;
            user_account.total_collateral = user_account.total_collateral
                .checked_sub(loss)
                .ok_or(PositionError::Underflow)?;
        }
        
        user_account.total_pnl = user_account.total_pnl
            .checked_add(final_pnl)
            .ok_or(PositionError::Overflow)?;
        user_account.position_count = user_account.position_count
            .checked_sub(1)
            .ok_or(PositionError::Overflow)?;

        position.realized_pnl = final_pnl;
        position.size = 0;

        emit!(PositionClosed {
            position: position.key(),
            owner: position.owner,
            realized_pnl: final_pnl,
            timestamp: clock.unix_timestamp,
        });

        msg!("Closed position: PnL = {}", final_pnl);
        Ok(())
    }
}

// Helper functions

fn get_leverage_tier(leverage: u16, position_size: u64) -> Result<LeverageTier> {
    for tier in &LEVERAGE_TIERS {
        if leverage <= tier.max_leverage && position_size <= tier.max_position_size {
            return Ok(tier.clone());
        }
    }
    Err(PositionError::LeverageExceeded.into())
}

fn calculate_liquidation_price(
    side: Side,
    entry_price: u64,
    leverage: u16,
    maintenance_margin_rate: u16,
) -> Result<u64> {
    let leverage_f64 = leverage as f64;
    let maintenance_f64 = (maintenance_margin_rate as f64) / 10000.0; // Convert from basis points
    
    let liquidation_price = match side {
        Side::Long => {
            entry_price as f64 * (1.0 - 1.0 / leverage_f64 + maintenance_f64)
        }
        Side::Short => {
            entry_price as f64 * (1.0 + 1.0 / leverage_f64 - maintenance_f64)
        }
    };
    
    Ok(liquidation_price as u64)
}

fn calculate_realized_pnl(
    side: Side,
    size: u64,
    exit_price: u64,
    entry_price: u64,
) -> Result<i64> {
    let pnl = match side {
        Side::Long => {
            (exit_price as i64)
                .checked_sub(entry_price as i64)
                .ok_or(PositionError::Overflow)?
                .checked_mul(size as i64)
                .ok_or(PositionError::Overflow)?
        }
        Side::Short => {
            (entry_price as i64)
                .checked_sub(exit_price as i64)
                .ok_or(PositionError::Overflow)?
                .checked_mul(size as i64)
                .ok_or(PositionError::Overflow)?
        }
    };
    Ok(pnl)
}

#[derive(Accounts)]
#[instruction(symbol: String)]
pub struct OpenPosition<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Position::LEN,
        seeds = [b"position", owner.key().as_ref(), symbol.as_bytes()],
        bump
    )]
    pub position: Account<'info, Position>,
    
    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + UserAccount::LEN,
        seeds = [b"user", owner.key().as_ref()],
        bump
    )]
    pub user_account: Account<'info, UserAccount>,
    
    #[account(mut)]
    pub owner: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ModifyPosition<'info> {
    #[account(
        mut,
        seeds = [b"position", position.owner.as_ref(), position.symbol.as_bytes()],
        bump = position.bump
    )]
    pub position: Account<'info, Position>,
    
    #[account(
        mut,
        seeds = [b"user", position.owner.as_ref()],
        bump = user_account.bump
    )]
    pub user_account: Account<'info, UserAccount>,
    
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct ClosePosition<'info> {
    #[account(
        mut,
        seeds = [b"position", position.owner.as_ref(), position.symbol.as_bytes()],
        bump = position.bump,
        close = owner
    )]
    pub position: Account<'info, Position>,
    
    #[account(
        mut,
        seeds = [b"user", position.owner.as_ref()],
        bump = user_account.bump
    )]
    pub user_account: Account<'info, UserAccount>,
    
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
pub struct Position {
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

impl Position {
    pub const LEN: usize = 32 + 4 + 32 + 1 + 8 + 8 + 8 + 2 + 8 + 8 + 8 + 8 + 8 + 1;
}

#[account]
pub struct UserAccount {
    pub owner: Pubkey,
    pub total_collateral: u64,
    pub locked_collateral: u64,
    pub total_pnl: i64,
    pub position_count: u32,
    pub bump: u8,
}

impl UserAccount {
    pub const LEN: usize = 32 + 8 + 8 + 8 + 4 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Long,
    Short,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum ModificationType {
    IncreaseSize,
    DecreaseSize,
    AddMargin,
    RemoveMargin,
}

#[derive(Debug, Clone, Copy)]
pub struct LeverageTier {
    pub max_leverage: u16,
    pub initial_margin_rate: u16,      // In basis points (e.g., 500 = 5%)
    pub maintenance_margin_rate: u16, // In basis points (e.g., 250 = 2.5%)
    pub max_position_size: u64,
}

pub const LEVERAGE_TIERS: [LeverageTier; 5] = [
    LeverageTier {
        max_leverage: 20,
        initial_margin_rate: 500,      // 5.0%
        maintenance_margin_rate: 250,  // 2.5%
        max_position_size: u64::MAX,
    },
    LeverageTier {
        max_leverage: 50,
        initial_margin_rate: 200,      // 2.0%
        maintenance_margin_rate: 100,  // 1.0%
        max_position_size: 100_000,
    },
    LeverageTier {
        max_leverage: 100,
        initial_margin_rate: 100,      // 1.0%
        maintenance_margin_rate: 50,   // 0.5%
        max_position_size: 50_000,
    },
    LeverageTier {
        max_leverage: 500,
        initial_margin_rate: 50,       // 0.5%
        maintenance_margin_rate: 25,   // 0.25%
        max_position_size: 20_000,
    },
    LeverageTier {
        max_leverage: 1000,
        initial_margin_rate: 20,       // 0.2%
        maintenance_margin_rate: 10,   // 0.1%
        max_position_size: 5_000,
    },
];

#[event]
pub struct PositionOpened {
    pub position: Pubkey,
    pub owner: Pubkey,
    pub symbol: String,
    pub side: Side,
    pub size: u64,
    pub leverage: u16,
    pub entry_price: u64,
    pub margin: u64,
    pub liquidation_price: u64,
    pub timestamp: i64,
}

#[event]
pub struct PositionModified {
    pub position: Pubkey,
    pub modification_type: ModificationType,
    pub size: u64,
    pub margin: u64,
    pub timestamp: i64,
}

#[event]
pub struct PositionClosed {
    pub position: Pubkey,
    pub owner: Pubkey,
    pub realized_pnl: i64,
    pub timestamp: i64,
}

#[error_code]
pub enum PositionError {
    #[msg("Leverage exceeds tier limits")]
    LeverageExceeded,
    #[msg("Insufficient margin")]
    InsufficientMargin,
    #[msg("Invalid leverage")]
    InvalidLeverage,
    #[msg("Invalid modification")]
    InvalidModification,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Arithmetic underflow")]
    Underflow,
}

