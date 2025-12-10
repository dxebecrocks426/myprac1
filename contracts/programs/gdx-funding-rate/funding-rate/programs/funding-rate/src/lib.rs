use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

declare_id!("zVnpsbtUgvLgLcFkrc3Z7XhC46KLfkr2opdqWMTGSCn");

#[program]
pub mod funding_rate {
    use super::*;

    /// Initialize funding rate state for a symbol
    pub fn initialize_funding_state(
        ctx: Context<InitializeFundingState>,
        symbol: String,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        let clock = Clock::get()?;

        state.symbol = symbol;
        state.current_rate = 0;
        state.mark_price = 0;
        state.index_price = 0;
        state.premium_index = 0;
        state.interest_rate = 1; // 0.01% / 86400 = 1 basis point per second (scaled)
        state.last_update = clock.unix_timestamp;
        state.sample_index = 0;
        
        // Initialize hourly_samples array to zero
        state.hourly_samples = [0; 3600];

        emit!(FundingStateInitialized {
            symbol: state.symbol.clone(),
            timestamp: clock.unix_timestamp,
        });

        msg!("Initialized funding state for symbol: {}", state.symbol);
        Ok(())
    }

    /// Update funding rate (called every second)
    pub fn update_funding_rate(
        ctx: Context<UpdateFundingRate>,
        mark_price: u64,
        index_price: u64,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        let clock = Clock::get()?;

        // Validate prices
        require!(index_price > 0, FundingError::InvalidPrice);
        require!(mark_price > 0, FundingError::InvalidPrice);

        // Calculate premium index: (Mark Price - Index Price) / Index Price
        // Using fixed-point arithmetic: scaled by 1e8
        let price_diff = mark_price
            .checked_sub(index_price)
            .ok_or(FundingError::Overflow)?;
        
        // Premium index in basis points (scaled by 1e8)
        // premium_index = (price_diff * 1e8) / index_price
        let premium_index_scaled = (price_diff as u128)
            .checked_mul(100_000_000)
            .ok_or(FundingError::Overflow)?
            .checked_div(index_price as u128)
            .ok_or(FundingError::DivisionByZero)? as i64;

        // Interest rate component: 0.01% daily / 86400 seconds
        // 0.01% = 1 basis point = 10000 scaled units
        // Per second: 10000 / 86400 ≈ 0.1157 scaled units per second
        // Using 1 basis point per second for simplicity (can be adjusted)
        let interest_rate_component = state.interest_rate;

        // Calculate funding rate: Premium Index + Interest Rate
        let funding_rate = premium_index_scaled
            .checked_add(interest_rate_component)
            .ok_or(FundingError::Overflow)?;

        // Clamp funding rate to ±0.05% (±500 basis points scaled)
        let max_rate = 500; // 0.05% = 500 basis points
        let min_rate = -500; // -0.05% = -500 basis points
        let clamped_rate = funding_rate.max(min_rate).min(max_rate);

        // Store in circular buffer
        let idx = state.sample_index as usize;
        state.hourly_samples[idx] = clamped_rate;
        state.sample_index = ((state.sample_index + 1) % 3600) as u16;

        // Update state
        state.current_rate = clamped_rate;
        state.mark_price = mark_price;
        state.index_price = index_price;
        state.premium_index = premium_index_scaled;
        state.last_update = clock.unix_timestamp;

        emit!(FundingRateUpdated {
            symbol: state.symbol.clone(),
            funding_rate: clamped_rate,
            mark_price,
            index_price,
            premium_index: premium_index_scaled,
            timestamp: clock.unix_timestamp,
        });

        msg!("Updated funding rate for {}: {} (mark: {}, index: {})", 
            state.symbol, clamped_rate, mark_price, index_price);
        Ok(())
    }

    /// Apply hourly funding payment to a position
    pub fn apply_hourly_funding(
        ctx: Context<ApplyHourlyFunding>,
        position_size: u64,
    ) -> Result<()> {
        let state = &ctx.accounts.state;
        let clock = Clock::get()?;

        // Calculate average funding rate from hourly_samples
        let mut sum: i128 = 0;
        let mut count = 0;
        
        for &sample in state.hourly_samples.iter() {
            if sample != 0 || count > 0 { // Count non-zero samples or all if initialized
                sum += sample as i128;
                count += 1;
            }
        }

        if count == 0 {
            return Err(FundingError::NoSamples.into());
        }

        let avg_rate = (sum / count as i128) as i64;

        // Calculate payment: Position Size × Average Rate × 1 hour
        // Payment is in basis points, so divide by 10000 to get percentage
        // Then multiply by position size
        // For 1 hour: multiply by 3600 seconds / 86400 seconds = 1/24
        let payment_scaled = (position_size as i128)
            .checked_mul(avg_rate as i128)
            .ok_or(FundingError::Overflow)?
            .checked_div(24) // 1 hour = 1/24 of daily rate
            .ok_or(FundingError::DivisionByZero)? as i64;

        // Determine payment direction
        // Positive rate: longs pay shorts (deduct from long margin)
        // Negative rate: shorts pay longs (deduct from short margin)
        let payment_direction = if payment_scaled > 0 {
            "LONG_PAYS_SHORT"
        } else {
            "SHORT_PAYS_LONG"
        };

        // Note: Actual margin update would be done via CPI to position-management program
        // This instruction calculates and emits the payment amount

        emit!(FundingPaymentApplied {
            position: ctx.accounts.position.key(),
            symbol: state.symbol.clone(),
            position_size,
            avg_funding_rate: avg_rate,
            payment_amount: payment_scaled,
            payment_direction: payment_direction.to_string(),
            timestamp: clock.unix_timestamp,
        });

        msg!("Applied hourly funding: {} for position {}, payment: {}", 
            state.symbol, ctx.accounts.position.key(), payment_scaled);
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(symbol: String)]
pub struct InitializeFundingState<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + FundingRateState::LEN,
        seeds = [b"funding_rate", symbol.as_bytes()],
        bump
    )]
    pub state: Account<'info, FundingRateState>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateFundingRate<'info> {
    #[account(
        mut,
        seeds = [b"funding_rate", state.symbol.as_bytes()],
        bump
    )]
    pub state: Account<'info, FundingRateState>,
    
    /// CHECK: Oracle authority (can be program or signer)
    pub oracle_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct ApplyHourlyFunding<'info> {
    #[account(
        seeds = [b"funding_rate", state.symbol.as_bytes()],
        bump
    )]
    pub state: Account<'info, FundingRateState>,
    
    /// CHECK: Position account (from position-management program)
    pub position: UncheckedAccount<'info>,
    
    /// CHECK: Authority that can apply funding
    pub authority: Signer<'info>,
}

#[account]
pub struct FundingRateState {
    pub symbol: String,
    pub current_rate: i64,  // Signed, basis points (scaled)
    pub mark_price: u64,
    pub index_price: u64,
    pub premium_index: i64,
    pub interest_rate: i64,
    pub last_update: i64,
    pub hourly_samples: [i64; 3600],  // Circular buffer for 1 hour of samples
    pub sample_index: u16,
}

impl FundingRateState {
    // String: 4 bytes (length prefix) + max_length bytes
    // Using 32 as max symbol length (e.g., "BTC-USDT-PERP" = 13 chars, but allow up to 32)
    pub const MAX_SYMBOL_LEN: usize = 32;
    pub const LEN: usize = 4 + Self::MAX_SYMBOL_LEN + 8 + 8 + 8 + 8 + 8 + 8 + (3600 * 8) + 2;
}

#[event]
pub struct FundingStateInitialized {
    pub symbol: String,
    pub timestamp: i64,
}

#[event]
pub struct FundingRateUpdated {
    pub symbol: String,
    pub funding_rate: i64,
    pub mark_price: u64,
    pub index_price: u64,
    pub premium_index: i64,
    pub timestamp: i64,
}

#[event]
pub struct FundingPaymentApplied {
    pub position: Pubkey,
    pub symbol: String,
    pub position_size: u64,
    pub avg_funding_rate: i64,
    pub payment_amount: i64,
    pub payment_direction: String,
    pub timestamp: i64,
}

#[error_code]
pub enum FundingError {
    #[msg("Invalid price")]
    InvalidPrice,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Division by zero")]
    DivisionByZero,
    #[msg("No samples available")]
    NoSamples,
    #[msg("Unauthorized")]
    Unauthorized,
}

