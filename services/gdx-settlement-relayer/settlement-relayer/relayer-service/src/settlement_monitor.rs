use crate::database::Database;
use std::sync::Arc;
use tracing::{info, error, warn};

pub struct SettlementMonitor {
    db: Arc<Database>,
}

impl SettlementMonitor {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub async fn track_settlement(
        &self,
        batch_id: &str,
        status: &str,
        tx_signature: Option<&str>,
    ) -> anyhow::Result<()> {
        self.db.update_batch_status(batch_id, status, tx_signature).await?;
        
        match status {
            "CONFIRMED" => info!("Settlement confirmed: batch_id={}, tx={:?}", batch_id, tx_signature),
            "FAILED" => error!("Settlement failed: batch_id={}", batch_id),
            _ => {}
        }
        
        Ok(())
    }

    pub async fn retry_failed_settlement(&self, batch_id: &str) -> anyhow::Result<()> {
        warn!("Retrying failed settlement: batch_id={}", batch_id);
        // TODO: Implement retry logic
        // 1. Fetch failed batch from database
        // 2. Rebuild transaction
        // 3. Resubmit with exponential backoff
        Ok(())
    }

    pub async fn get_settlement_stats(&self) -> anyhow::Result<SettlementStats> {
        // Query database for statistics
        let total_settled = self.db.get_total_settled_trades().await?;
        
        let total_batches = self.db.get_total_batches().await?;
        let confirmed_batches = self.db.get_confirmed_batches().await?;
        
        // Calculate success rate: confirmed batches / total batches
        // If no batches exist, return 0.0
        let success_rate = if total_batches > 0 {
            confirmed_batches as f64 / total_batches as f64
        } else {
            0.0
        };
        
        let avg_latency_ms = self.db.get_avg_confirmation_time_ms().await?.unwrap_or(0);
        let pending_batches = self.db.get_pending_batches().await?;
        let failed_batches = self.db.get_failed_batches().await?;
        
        Ok(SettlementStats {
            total_settled,
            success_rate,
            avg_latency_ms,
            pending_batches,
            failed_batches,
        })
    }
}

pub struct SettlementStats {
    pub total_settled: u64,
    pub success_rate: f64,
    pub avg_latency_ms: u64,
    pub pending_batches: u32,
    pub failed_batches: u32,
}

