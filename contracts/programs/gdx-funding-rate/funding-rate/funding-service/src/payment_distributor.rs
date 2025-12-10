use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{info, warn, error};
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::database::{Database, FundingPayment};
use crate::error::{Result, FundingServiceError};

pub struct PaymentDistributor {
    db: Arc<Database>,
    distribution_interval_seconds: u64,
}

impl PaymentDistributor {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            distribution_interval_seconds: 3600, // 1 hour
        }
    }

    /// Calculate payment for a position
    pub fn calculate_payment(
        &self,
        position_size: Decimal,
        avg_funding_rate: Decimal,
    ) -> Decimal {
        // Payment = Position Size × Average Rate × 1 hour
        // 1 hour = 1/24 of daily rate
        position_size * avg_funding_rate / Decimal::from(24)
    }

    /// Distribute hourly payments for a symbol
    pub async fn distribute_hourly_payments(
        &self,
        symbol: &str,
        avg_funding_rate: Decimal,
        positions: Vec<(Uuid, Decimal, String)>, // (position_id, size, side)
    ) -> Result<()> {
        info!("Distributing hourly payments for {} ({} positions)", symbol, positions.len());

        let payment_timestamp = chrono::Utc::now();
        let mut successful = 0;
        let mut failed = 0;

        for (position_id, position_size, side) in positions {
            // Calculate payment
            let payment_amount = self.calculate_payment(position_size, avg_funding_rate);

            // Determine payment direction
            // Positive rate: longs pay shorts
            // Negative rate: shorts pay longs
            let payment_direction = if avg_funding_rate > Decimal::ZERO {
                if side == "LONG" {
                    "LONG_PAYS_SHORT"
                } else {
                    "SHORT_RECEIVES"
                }
            } else {
                if side == "SHORT" {
                    "SHORT_PAYS_LONG"
                } else {
                    "LONG_RECEIVES"
                }
            };

            // Create payment record
            let payment = FundingPayment {
                id: uuid::Uuid::new_v4(),
                position_id,
                symbol: symbol.to_string(),
                payment_timestamp,
                funding_rate: avg_funding_rate,
                position_size,
                payment_amount,
                payment_direction: payment_direction.to_string(),
                solana_tx_signature: None,
                status: "PENDING".to_string(),
                created_at: chrono::Utc::now(),
            };

            // Save payment record
            match self.db.save_funding_payment(&payment).await {
                Ok(_) => {
                    // TODO: Build and submit transaction to update position margin
                    // For now, just mark as confirmed
                    successful += 1;
                }
                Err(e) => {
                    error!("Failed to save payment for position {}: {:?}", position_id, e);
                    failed += 1;
                }
            }
        }

        info!("Payment distribution complete: {} successful, {} failed", successful, failed);
        Ok(())
    }

    /// Build payment transaction
    pub async fn build_payment_transaction(
        &self,
        _positions: &[(Uuid, Decimal)],
        _payments: &[Decimal],
    ) -> Result<solana_sdk::transaction::Transaction> {
        // TODO: Build actual Solana transaction
        // This would create CPI instructions to position-management program
        Err(FundingServiceError::TransactionFailed("Not implemented".to_string()))
    }

    /// Retry failed payments
    pub async fn retry_failed_payments(&self) -> Result<()> {
        // TODO: Query failed payments and retry
        info!("Retrying failed payments");
        Ok(())
    }

    /// Start hourly payment distribution loop
    pub async fn start(&self, get_positions_fn: impl Fn(&str) -> Result<Vec<(Uuid, Decimal, String)>>) {
        // Calculate next hour boundary
        let now = chrono::Utc::now();
        let next_hour = (now.timestamp() / 3600 + 1) * 3600;
        let delay_seconds = next_hour - now.timestamp();
        
        // Wait until next hour
        tokio::time::sleep(Duration::from_secs(delay_seconds as u64)).await;

        // Then run every hour
        let mut timer = interval(Duration::from_secs(self.distribution_interval_seconds));
        
        info!("Starting hourly payment distribution loop");

        loop {
            timer.tick().await;
            
            // TODO: Get aggregated rates and positions, then distribute
            // This would be called from the main service with proper data
            info!("Hourly payment distribution triggered");
        }
    }
}

