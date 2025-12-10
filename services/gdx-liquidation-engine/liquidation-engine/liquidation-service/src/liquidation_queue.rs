use std::sync::Arc;
use std::collections::{HashSet, HashMap};
use tokio::sync::RwLock;
use tokio::time::Instant;
use uuid::Uuid;
use rust_decimal::Decimal;
use std::collections::BinaryHeap;
use std::cmp::Ordering;
use tracing::{info, warn};
use crate::database::Database;
use crate::error::{Result, LiquidationError};

pub struct LiquidationQueue {
    queue: Arc<RwLock<PriorityQueue<Uuid, Decimal>>>,
    processing: Arc<RwLock<HashSet<Uuid>>>,
    cooldowns: Arc<RwLock<HashMap<Uuid, Instant>>>,
    db: Arc<Database>,
    cooldown_seconds: u64,
}

impl LiquidationQueue {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            queue: Arc::new(RwLock::new(BinaryHeap::new())),
            processing: Arc::new(RwLock::new(HashSet::new())),
            cooldowns: Arc::new(RwLock::new(HashMap::new())),
            db,
            cooldown_seconds: 30,
        }
    }

    /// Add position to liquidation queue
    pub async fn add_to_queue(
        &self,
        position_id: Uuid,
        priority_score: Decimal,
        margin_ratio: Decimal,
    ) -> Result<()> {
        // Check if already processing
        let is_processing = {
            let processing = self.processing.read().await;
            processing.contains(&position_id)
        };
        
        if is_processing {
            return Ok(()); // Already processing, skip
        }

        // Check cooldown
        let in_cooldown = {
            let cooldowns = self.cooldowns.read().await;
            if let Some(&last_attempt) = cooldowns.get(&position_id) {
                last_attempt.elapsed().as_secs() < self.cooldown_seconds
            } else {
                false
            }
        };
        
        if in_cooldown {
            return Ok(()); // Still in cooldown, skip
        }

        // Add to in-memory queue
        {
            let mut queue = self.queue.write().await;
            queue.push(QueuedItem {
                position_id,
                priority_score,
            });
        }

        // Save to database
        self.db.save_queued_liquidation(position_id, margin_ratio, priority_score).await
            .map_err(|e| LiquidationError::Database(e))?;

        info!("Added position {} to liquidation queue (priority: {})", position_id, priority_score);
        Ok(())
    }

    /// Get next liquidation from queue
    pub async fn get_next_liquidation(&self) -> Option<Uuid> {
        // First try in-memory queue
        {
            let mut queue = self.queue.write().await;
            if let Some(item) = queue.pop() {
                let mut processing = self.processing.write().await;
                processing.insert(item.position_id);
                return Some(item.position_id);
            }
        }

        // Fallback to database
        if let Ok(Some(queued)) = self.db.get_next_queued_liquidation().await {
            let position_id = queued.position_id;
            
            // Mark as processing
            let mut processing = self.processing.write().await;
            processing.insert(position_id);
            
            // Update database
            let _ = self.db.mark_liquidation_processing(position_id).await;
            
            return Some(position_id);
        }

        None
    }

    /// Mark liquidation as completed
    pub async fn mark_completed(&self, position_id: Uuid) -> Result<()> {
        {
            let mut processing = self.processing.write().await;
            processing.remove(&position_id);
        }

        {
            let mut cooldowns = self.cooldowns.write().await;
            cooldowns.insert(position_id, Instant::now());
        }

        self.db.mark_liquidation_completed(position_id).await
            .map_err(|e| LiquidationError::Database(e))?;

        info!("Marked liquidation {} as completed", position_id);
        Ok(())
    }

    /// Mark liquidation as failed
    pub async fn mark_failed(&self, position_id: Uuid, error: &str) -> Result<()> {
        {
            let mut processing = self.processing.write().await;
            processing.remove(&position_id);
        }

        {
            let mut cooldowns = self.cooldowns.write().await;
            cooldowns.insert(position_id, Instant::now());
        }

        self.db.mark_liquidation_failed(position_id, error).await
            .map_err(|e| LiquidationError::Database(e))?;

        warn!("Marked liquidation {} as failed: {}", position_id, error);
        Ok(())
    }

    /// Check if position is in cooldown
    pub async fn is_in_cooldown(&self, position_id: Uuid) -> bool {
        let cooldowns = self.cooldowns.read().await;
        if let Some(&last_attempt) = cooldowns.get(&position_id) {
            last_attempt.elapsed().as_secs() < self.cooldown_seconds
        } else {
            false
        }
    }

    /// Get queue size
    pub async fn size(&self) -> usize {
        let queue = self.queue.read().await;
        queue.len()
    }
}

