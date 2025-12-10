use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;

declare_id!("2ZwnbUhnAL5phE2Sy7nF4pvvqWopkq69HuxmgNkeDS4X");

#[program]
pub mod oracle_integration {
    use super::*;

    /// Initialize oracle configuration for a symbol
    pub fn initialize_oracle_config(
        ctx: Context<InitializeOracleConfig>,
        symbol: String,
        pyth_feed: Pubkey,
        switchboard_aggregator: Pubkey,
        max_staleness: i64,
        max_confidence: u64,
        max_deviation: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let clock = Clock::get()?;

        config.symbol = symbol;
        config.pyth_feed = pyth_feed;
        config.switchboard_aggregator = switchboard_aggregator;
        config.max_staleness = max_staleness;
        config.max_confidence = max_confidence;
        config.max_deviation = max_deviation;
        config.bump = ctx.bumps.config;

        emit!(OracleConfigInitialized {
            symbol: config.symbol.clone(),
            pyth_feed,
            switchboard_aggregator,
            timestamp: clock.unix_timestamp,
        });

        msg!("Initialized oracle config for symbol: {}", config.symbol);
        Ok(())
    }

    /// Get Pyth price (placeholder - actual implementation would read Pyth account)
    pub fn get_pyth_price(
        ctx: Context<GetPythPrice>,
        price_feed: Pubkey,
    ) -> Result<PriceData> {
        let clock = Clock::get()?;
        let config = &ctx.accounts.config;

        // TODO: Read actual Pyth price account
        // For now, return placeholder structure
        // In production, this would:
        // 1. Read the Pyth price account
        // 2. Deserialize PriceFeed struct
        // 3. Extract price, confidence, timestamp
        // 4. Validate staleness
        // 5. Validate confidence interval

        let price_data = PriceData {
            price: 0, // Placeholder
            confidence: 0, // Placeholder
            expo: -8, // Typical Pyth exponent
            timestamp: clock.unix_timestamp,
            source: PriceSource::Pyth,
        };

        // Validate staleness
        let age = clock.unix_timestamp
            .checked_sub(price_data.timestamp)
            .ok_or(OracleError::InvalidTimestamp)?;
        
        require!(
            age < config.max_staleness,
            OracleError::PriceStale
        );

        // Validate confidence (if available)
        // require!(
        //     price_data.confidence <= config.max_confidence,
        //     OracleError::ConfidenceTooHigh
        // );

        emit!(PythPriceRead {
            symbol: config.symbol.clone(),
            price: price_data.price,
            confidence: price_data.confidence,
            timestamp: price_data.timestamp,
        });

        Ok(price_data)
    }

    /// Get Switchboard price (placeholder - actual implementation would read Switchboard account)
    pub fn get_switchboard_price(
        ctx: Context<GetSwitchboardPrice>,
        aggregator: Pubkey,
    ) -> Result<PriceData> {
        let clock = Clock::get()?;
        let config = &ctx.accounts.config;

        // TODO: Read actual Switchboard aggregator account
        // For now, return placeholder structure
        // In production, this would:
        // 1. Read the Switchboard aggregator account
        // 2. Deserialize AggregatorAccountData struct
        // 3. Extract current result
        // 4. Check update timestamp
        // 5. Validate confidence level

        let price_data = PriceData {
            price: 0, // Placeholder
            confidence: 0, // Placeholder
            expo: -8, // Typical Switchboard exponent
            timestamp: clock.unix_timestamp,
            source: PriceSource::Switchboard,
        };

        // Validate staleness
        let age = clock.unix_timestamp
            .checked_sub(price_data.timestamp)
            .ok_or(OracleError::InvalidTimestamp)?;
        
        require!(
            age < config.max_staleness,
            OracleError::PriceStale
        );

        emit!(SwitchboardPriceRead {
            symbol: config.symbol.clone(),
            price: price_data.price,
            confidence: price_data.confidence,
            timestamp: price_data.timestamp,
        });

        Ok(price_data)
    }

    /// Validate price consensus from multiple sources
    pub fn validate_price_consensus(
        ctx: Context<ValidatePrice>,
        prices: Vec<PriceData>,
    ) -> Result<u64> {
        let config = &ctx.accounts.config;

        require!(!prices.is_empty(), OracleError::NoPricesProvided);
        require!(prices.len() >= 2, OracleError::InsufficientSources);

        // Normalize prices to same scale (handle different exponents)
        let mut normalized_prices: Vec<i64> = Vec::new();
        for price_data in &prices {
            // Normalize to base scale (e.g., -8 exponent)
            let normalized = if price_data.expo < -8 {
                price_data.price * 10_i64.pow((price_data.expo + 8) as u32)
            } else if price_data.expo > -8 {
                price_data.price / 10_i64.pow((price_data.expo + 8) as u32)
            } else {
                price_data.price
            };
            normalized_prices.push(normalized);
        }

        // Calculate median (manipulation resistant)
        normalized_prices.sort();
        let median = if normalized_prices.len() % 2 == 0 {
            let mid = normalized_prices.len() / 2;
            (normalized_prices[mid - 1] + normalized_prices[mid]) / 2
        } else {
            normalized_prices[normalized_prices.len() / 2]
        };

        // Validate prices within threshold (max_deviation in basis points)
        // Convert max_deviation from basis points to fraction
        let max_deviation_fraction = config.max_deviation as u128 * 1_000_000 / 100_000_000; // basis points to fraction
        let max_deviation_amount = (median as u128 * max_deviation_fraction) / 1_000_000;

        for (i, &normalized_price) in normalized_prices.iter().enumerate() {
            let deviation = if normalized_price > median {
                (normalized_price as u128).checked_sub(median as u128)
            } else {
                (median as u128).checked_sub(normalized_price as u128)
            };

            if let Some(dev) = deviation {
                if dev > max_deviation_amount {
                    // Outlier detected - reject
                    emit!(OutlierDetected {
                        symbol: config.symbol.clone(),
                        source: prices[i].source.clone(),
                        price: normalized_price,
                        median,
                        deviation: dev as u64,
                    });
                    return Err(OracleError::OutlierDetected.into());
                }
            }
        }

        emit!(ConsensusPriceValidated {
            symbol: config.symbol.clone(),
            consensus_price: median as u64,
            source_count: prices.len() as u8,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(median as u64)
    }
}

#[derive(Accounts)]
#[instruction(symbol: String)]
pub struct InitializeOracleConfig<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + OracleConfig::LEN,
        seeds = [b"oracle_config", symbol.as_bytes()],
        bump
    )]
    pub config: Account<'info, OracleConfig>,
    
    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GetPythPrice<'info> {
    #[account(
        seeds = [b"oracle_config", config.symbol.as_bytes()],
        bump = config.bump
    )]
    pub config: Account<'info, OracleConfig>,
    
    /// CHECK: Pyth price feed account
    pub pyth_feed: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct GetSwitchboardPrice<'info> {
    #[account(
        seeds = [b"oracle_config", config.symbol.as_bytes()],
        bump = config.bump
    )]
    pub config: Account<'info, OracleConfig>,
    
    /// CHECK: Switchboard aggregator account
    pub switchboard_aggregator: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct ValidatePrice<'info> {
    #[account(
        seeds = [b"oracle_config", config.symbol.as_bytes()],
        bump = config.bump
    )]
    pub config: Account<'info, OracleConfig>,
}

#[account]
pub struct OracleConfig {
    pub symbol: String,
    pub pyth_feed: Pubkey,
    pub switchboard_aggregator: Pubkey,
    pub max_staleness: i64,  // seconds
    pub max_confidence: u64,  // basis points
    pub max_deviation: u64,   // basis points
    pub bump: u8,
}

impl OracleConfig {
    pub const LEN: usize = 4 + 32 + 32 + 32 + 8 + 8 + 8 + 1; // 125 bytes
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PriceData {
    pub price: i64,
    pub confidence: u64,
    pub expo: i32,
    pub timestamp: i64,
    pub source: PriceSource,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum PriceSource {
    Pyth,
    Switchboard,
    Internal,
}

#[event]
pub struct OracleConfigInitialized {
    pub symbol: String,
    pub pyth_feed: Pubkey,
    pub switchboard_aggregator: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct PythPriceRead {
    pub symbol: String,
    pub price: i64,
    pub confidence: u64,
    pub timestamp: i64,
}

#[event]
pub struct SwitchboardPriceRead {
    pub symbol: String,
    pub price: i64,
    pub confidence: u64,
    pub timestamp: i64,
}

#[event]
pub struct OutlierDetected {
    pub symbol: String,
    pub source: PriceSource,
    pub price: i64,
    pub median: i64,
    pub deviation: u64,
}

#[event]
pub struct ConsensusPriceValidated {
    pub symbol: String,
    pub consensus_price: u64,
    pub source_count: u8,
    pub timestamp: i64,
}

#[error_code]
pub enum OracleError {
    #[msg("Price is stale")]
    PriceStale,
    #[msg("Confidence interval too high")]
    ConfidenceTooHigh,
    #[msg("Invalid timestamp")]
    InvalidTimestamp,
    #[msg("No prices provided")]
    NoPricesProvided,
    #[msg("Insufficient sources for consensus")]
    InsufficientSources,
    #[msg("Outlier detected")]
    OutlierDetected,
    #[msg("Unauthorized")]
    Unauthorized,
}

