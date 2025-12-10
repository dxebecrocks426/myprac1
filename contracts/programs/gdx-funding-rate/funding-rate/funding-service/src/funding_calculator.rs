use std::sync::Arc;
use std::time::Instant;
use tokio::time::{interval, Duration};
use tokio::task::JoinSet;
use tracing::{info, warn, error};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::database::Database;
use crate::oracle_manager::OracleManager;
use crate::redis_cache::RedisCache;
use crate::error::{Result, FundingServiceError};

#[derive(Debug, Clone, serde::Serialize)]
pub struct FundingRate {
    pub symbol: String,
    pub funding_rate: Decimal,
    pub premium_index: Decimal,
    pub mark_price: Decimal,
    pub index_price: Decimal,
    pub timestamp: i64,
}

pub struct FundingRateCalculator {
    db: Arc<Database>,
    oracle_manager: Arc<OracleManager>,
    redis_cache: Arc<RedisCache>,
    symbols: Vec<String>,
    calculation_interval_ms: u64,
    target_calculation_time_ms: u64,
}

impl FundingRateCalculator {
    pub fn new(
        db: Arc<Database>,
        oracle_manager: Arc<OracleManager>,
        redis_cache: Arc<RedisCache>,
        symbols: Vec<String>,
    ) -> Self {
        Self {
            db,
            oracle_manager,
            redis_cache,
            symbols,
            calculation_interval_ms: 1000, // 1 second
            target_calculation_time_ms: 50, // Target: < 50ms
        }
    }

    /// Calculate funding rate for a single symbol
    pub async fn calculate_funding_rate(
        &self,
        symbol: &str,
        mark_price: u64,
        index_price: u64,
    ) -> Result<FundingRate> {
        // Validate prices
        if index_price == 0 {
            return Err(FundingServiceError::InvalidPrice("Index price cannot be zero".to_string()));
        }
        if mark_price == 0 {
            return Err(FundingServiceError::InvalidPrice("Mark price cannot be zero".to_string()));
        }

        // Calculate premium index: (Mark Price - Index Price) / Index Price
        let mark_decimal = Decimal::from(mark_price);
        let index_decimal = Decimal::from(index_price);
        
        let price_diff = mark_decimal
            .checked_sub(index_decimal)
            .ok_or_else(|| FundingServiceError::Calculation("Price diff overflow".to_string()))?;
        
        let premium_index = price_diff
            .checked_div(index_decimal)
            .ok_or_else(|| FundingServiceError::Calculation("Division by zero".to_string()))?;

        // Interest rate component: 0.01% daily / 86400 seconds
        // 0.01% = 0.0001
        // Per second: 0.0001 / 86400 ≈ 0.000000001157
        let interest_rate = dec!(0.0001) / dec!(86400);

        // Calculate funding rate: Premium Index + Interest Rate
        let funding_rate = premium_index
            .checked_add(interest_rate)
            .ok_or_else(|| FundingServiceError::Calculation("Funding rate overflow".to_string()))?;

        // Clamp funding rate to ±0.05%
        let max_rate = dec!(0.0005); // 0.05%
        let min_rate = dec!(-0.0005); // -0.05%
        let clamped_rate = funding_rate.max(min_rate).min(max_rate);

        Ok(FundingRate {
            symbol: symbol.to_string(),
            funding_rate: clamped_rate,
            premium_index,
            mark_price: mark_decimal,
            index_price: index_decimal,
            timestamp: chrono::Utc::now().timestamp(),
        })
    }

    /// Calculate funding rates for all symbols in parallel
    pub async fn calculate_all_rates(&self) -> Result<Vec<FundingRate>> {
        let start = Instant::now();
        let mut tasks = JoinSet::new();

        // Spawn parallel tasks for each symbol
        for symbol in &self.symbols {
            let symbol = symbol.clone();
            let oracle = self.oracle_manager.clone();

            tasks.spawn(async move {
                // Fetch prices
                let mark_price = oracle.get_mark_price(&symbol).await?;
                let index_price = oracle.get_index_price(&symbol).await?;

                // Calculate funding rate
                let calculator = FundingRateCalculator::new(
                    // Note: This is a simplified version, actual implementation would pass references
                    crate::database::Database::new().await?,
                    oracle.clone(),
                    crate::redis_cache::RedisCache::new().await?,
                    vec![symbol.clone()],
                );
                
                calculator.calculate_funding_rate(&symbol, mark_price, index_price).await
            });
        }

        // Collect results
        let mut funding_rates = Vec::new();
        let mut errors = 0;

        while let Some(result) = tasks.join_next().await {
            match result {
                Ok(Ok(rate)) => funding_rates.push(rate),
                Ok(Err(e)) => {
                    error!("Funding rate calculation error: {:?}", e);
                    errors += 1;
                }
                Err(e) => {
                    error!("Task join error: {:?}", e);
                    errors += 1;
                }
            }
        }

        let duration = start.elapsed();
        let duration_ms = duration.as_secs_f64() * 1000.0;

        // Store in Redis cache
        for rate in &funding_rates {
            self.redis_cache.cache_funding_rate(rate).await?;
        }

        // Store samples in database
        for rate in &funding_rates {
            let timestamp = chrono::DateTime::from_timestamp(rate.timestamp, 0)
                .unwrap_or_else(|| chrono::Utc::now());
            self.db.save_funding_sample(
                &rate.symbol,
                timestamp,
                rate.funding_rate,
                rate.mark_price,
                rate.index_price,
            ).await
            .map_err(|e| FundingServiceError::Database(e))?;
        }

        // Log metrics
        if duration_ms > self.target_calculation_time_ms as f64 {
            warn!("Funding rate calculation exceeded target: {}ms > {}ms", 
                duration_ms, self.target_calculation_time_ms);
        }

        // Save calculation metrics
        let _ = self.db.save_calculation_metrics(
            chrono::Utc::now(),
            self.symbols.len() as i32,
            Decimal::from(duration_ms as i64) / Decimal::from(self.symbols.len() as i64),
            Decimal::from(duration_ms as i64),
            errors,
        ).await;

        info!("Calculated {} funding rates in {}ms (errors: {})", 
            funding_rates.len(), duration_ms, errors);

        Ok(funding_rates)
    }

    /// Clamp funding rate to prevent manipulation
    pub fn clamp_funding_rate(&self, rate: Decimal) -> Decimal {
        let max_rate = dec!(0.0005); // 0.05%
        let min_rate = dec!(-0.0005); // -0.05%
        rate.max(min_rate).min(max_rate)
    }

    /// Start calculation loop (runs every 1 second)
    pub async fn start(&self) {
        let mut timer = interval(Duration::from_millis(self.calculation_interval_ms));
        
        info!("Starting funding rate calculation loop (1-second interval)");

        loop {
            timer.tick().await;
            
            match self.calculate_all_rates().await {
                Ok(rates) => {
                    if !rates.is_empty() {
                        info!("Calculated {} funding rates", rates.len());
                    }
                }
                Err(e) => {
                    error!("Error calculating funding rates: {:?}", e);
                }
            }
        }
    }
}

