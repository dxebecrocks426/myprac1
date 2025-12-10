use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{info, warn};
use rust_decimal::Decimal;
use crate::database::Database;
use crate::error::{Result, FundingServiceError};

pub struct RateAggregator {
    db: Arc<Database>,
    aggregation_interval_seconds: u64,
}

impl RateAggregator {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            aggregation_interval_seconds: 3600, // 1 hour
        }
    }

    /// Aggregate hourly rate from samples
    pub async fn aggregate_hourly_rate(
        &self,
        symbol: &str,
        samples: &[Decimal],
    ) -> Result<Decimal> {
        if samples.is_empty() {
            return Err(FundingServiceError::NoSamples);
        }

        // Calculate simple average
        let sum: Decimal = samples.iter().sum();
        let count = Decimal::from(samples.len());
        
        let avg_rate = sum
            .checked_div(count)
            .ok_or_else(|| FundingServiceError::Calculation("Division by zero".to_string()))?;

        info!("Aggregated hourly rate for {}: {} (from {} samples)", symbol, avg_rate, samples.len());
        Ok(avg_rate)
    }

    /// Calculate weighted average (if needed)
    pub fn calculate_weighted_average(&self, samples: &[(Decimal, Decimal)]) -> Result<Decimal> {
        // samples: (rate, weight) pairs
        if samples.is_empty() {
            return Err(FundingServiceError::NoSamples);
        }

        let mut weighted_sum = Decimal::ZERO;
        let mut total_weight = Decimal::ZERO;

        for (rate, weight) in samples {
            weighted_sum += rate * weight;
            total_weight += weight;
        }

        if total_weight == Decimal::ZERO {
            return Err(FundingServiceError::Calculation("Total weight is zero".to_string()));
        }

        weighted_sum
            .checked_div(total_weight)
            .ok_or_else(|| FundingServiceError::Calculation("Division by zero".to_string()))
    }

    /// Store aggregated rate
    pub async fn store_aggregated_rate(
        &self,
        symbol: &str,
        rate: Decimal,
        timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Result<()> {
        // Store in funding_rate_history table
        let record = crate::database::FundingRateRecord {
            id: uuid::Uuid::new_v4(),
            symbol: symbol.to_string(),
            timestamp,
            funding_rate: rate,
            mark_price: Decimal::ZERO, // Will be filled from samples
            index_price: Decimal::ZERO,
            premium_index: Decimal::ZERO,
            interest_rate: Decimal::ZERO,
            created_at: chrono::Utc::now(),
        };

        self.db.save_funding_rate(&record).await
            .map_err(|e| FundingServiceError::Database(e))?;

        info!("Stored aggregated rate for {}: {}", symbol, rate);
        Ok(())
    }

    /// Start hourly aggregation loop
    pub async fn start(&self, get_samples_fn: impl Fn(&str) -> Result<Vec<Decimal>>) {
        // Calculate next hour boundary
        let now = chrono::Utc::now();
        let next_hour = (now.timestamp() / 3600 + 1) * 3600;
        let delay_seconds = next_hour - now.timestamp();
        
        // Wait until next hour
        tokio::time::sleep(Duration::from_secs(delay_seconds as u64)).await;

        // Then run every hour
        let mut timer = interval(Duration::from_secs(self.aggregation_interval_seconds));
        
        info!("Starting hourly rate aggregation loop");

        loop {
            timer.tick().await;
            
            // TODO: Get samples for all symbols and aggregate
            // This would be called from the main service with proper symbol list
            info!("Hourly aggregation triggered");
        }
    }
}

