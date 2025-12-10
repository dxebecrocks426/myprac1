use std::sync::Arc;
use chrono::{DateTime, Utc, NaiveDate};
use rust_decimal::Decimal;
use tracing::{info, warn};
use crate::database::Database;
use crate::error::{Result, FundingServiceError};

#[derive(Debug, Clone)]
pub struct FundingStats {
    pub avg_rate: Decimal,
    pub max_rate: Decimal,
    pub min_rate: Decimal,
    pub total_samples: usize,
}

pub struct HistoryManager {
    db: Arc<Database>,
}

impl HistoryManager {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Store funding rate
    pub async fn store_funding_rate(
        &self,
        symbol: &str,
        timestamp: DateTime<Utc>,
        funding_rate: Decimal,
        mark_price: Decimal,
        index_price: Decimal,
        premium_index: Decimal,
        interest_rate: Decimal,
    ) -> Result<()> {
        let record = crate::database::FundingRateRecord {
            id: uuid::Uuid::new_v4(),
            symbol: symbol.to_string(),
            timestamp,
            funding_rate,
            mark_price,
            index_price,
            premium_index,
            interest_rate,
            created_at: Utc::now(),
        };

        self.db.save_funding_rate(&record).await
            .map_err(|e| FundingServiceError::Database(e))?;

        Ok(())
    }

    /// Get funding history
    pub async fn get_funding_history(
        &self,
        symbol: &str,
        start: Option<DateTime<Utc>>,
        end: Option<DateTime<Utc>>,
        limit: Option<i64>,
    ) -> Result<Vec<crate::database::FundingRateRecord>> {
        self.db.get_funding_history(symbol, start, end, limit).await
            .map_err(|e| FundingServiceError::Database(e))
    }

    /// Calculate statistics for a period
    pub async fn calculate_statistics(
        &self,
        symbol: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<FundingStats> {
        let history = self.get_funding_history(symbol, Some(start), Some(end), None).await?;

        if history.is_empty() {
            return Err(FundingServiceError::NoSamples);
        }

        let rates: Vec<Decimal> = history.iter().map(|r| r.funding_rate).collect();
        let sum: Decimal = rates.iter().sum();
        let count = Decimal::from(rates.len());
        let avg_rate = sum / count;

        let max_rate = rates.iter().max().copied().unwrap_or(Decimal::ZERO);
        let min_rate = rates.iter().min().copied().unwrap_or(Decimal::ZERO);

        Ok(FundingStats {
            avg_rate,
            max_rate,
            min_rate,
            total_samples: rates.len(),
        })
    }

    /// Compress old data
    pub async fn compress_old_data(&self, retention_days: i64) -> Result<()> {
        let cutoff_date = Utc::now() - chrono::Duration::days(retention_days);
        
        // TODO: Implement data compression/archival
        // For now, just log
        info!("Compressing data older than {} days", retention_days);
        Ok(())
    }
}

