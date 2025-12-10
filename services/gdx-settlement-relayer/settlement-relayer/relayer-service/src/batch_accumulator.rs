use crate::database::{Database, Trade};
use crate::error::Result;
use crate::net_position::NetPositionCalculator;
use crate::merkle_tree::MerkleTreeBuilder;
use crate::transaction_builder::TransactionBuilder;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{interval, Duration};
use tracing::{info, error, debug};
use std::collections::HashMap;

#[derive(Clone)]
pub struct BatchAccumulator {
    pending_trades: Arc<Mutex<Vec<Trade>>>,
    db: Arc<Database>,
    batch_window_ms: u64,
    max_batch_size: usize,
    net_position_calc: NetPositionCalculator,
    merkle_builder: MerkleTreeBuilder,
    tx_builder: Arc<TransactionBuilder>,
}

impl BatchAccumulator {
    pub async fn new(
        pending_trades: Arc<Mutex<Vec<Trade>>>,
        db: Arc<Database>,
        tx_builder: Arc<TransactionBuilder>,
    ) -> Arc<Self> {
        Arc::new(Self {
            pending_trades,
            db,
            batch_window_ms: 1000, // 1 second
            max_batch_size: 50,
            net_position_calc: NetPositionCalculator::new(),
            merkle_builder: MerkleTreeBuilder::new(),
            tx_builder,
        })
    }

    pub async fn start(self: Arc<Self>) {
        info!("Starting batch accumulator with {}ms window", self.batch_window_ms);
        
        let mut interval = interval(Duration::from_millis(self.batch_window_ms));
        
        loop {
            interval.tick().await;
            
            if let Err(e) = self.settle_batch().await {
                error!("Error settling batch: {}", e);
            }
        }
    }

    pub async fn add_trade(&self, trade: Trade) -> Result<()> {
        // Store trade in database first (persistence)
        self.db.save_pending_trade(&trade).await?;
        
        // Add to pending batch
        let mut pending = self.pending_trades.lock().await;
        pending.push(trade);
        
        let current_size = pending.len();
        debug!("Added trade. Pending batch size: {}", current_size);
        
        // Trigger immediate settlement if batch is full
        if current_size >= self.max_batch_size {
            drop(pending); // Release lock before settling
            info!("Batch size limit reached ({}), triggering immediate settlement", self.max_batch_size);
            self.settle_batch().await?;
        }
        
        Ok(())
    }

    async fn settle_batch(&self) -> Result<()> {
        // Extract trades from pending queue
        let trades_to_settle = {
            let mut pending = self.pending_trades.lock().await;
            if pending.is_empty() {
                return Ok(());
            }
            
            let trades = pending.drain(..).collect::<Vec<_>>();
            trades
        };
        
        if trades_to_settle.is_empty() {
            return Ok(());
        }
        
        info!("Settling batch with {} trades", trades_to_settle.len());
        
        // Step 1: Calculate net positions per user/symbol
        let net_positions = self.net_position_calc.calculate_net_positions(&trades_to_settle);
        debug!("Calculated {} net position changes", net_positions.len());
        
        // Step 2: Build merkle tree for batch integrity
        let merkle_tree = self.merkle_builder.build(&trades_to_settle)?;
        let merkle_root = merkle_tree.get_root();
        info!("Merkle root: {}", hex::encode(merkle_root));
        
        // Step 3: Group trades by user for CPI calls
        // For each user/symbol combination, we need to call position management contract
        let mut user_trades: HashMap<String, Vec<&Trade>> = HashMap::new();
        for trade in &trades_to_settle {
            user_trades.entry(trade.user_id.clone()).or_insert_with(Vec::new).push(trade);
        }
        
        // Step 4: Build and submit transactions for each user's position updates
        // Note: In a real implementation, we'd need to handle user signatures or use a relayer authority
        // For now, we'll build the transaction structure but note that user signature is required
        for (user_id, user_trade_list) in user_trades.iter() {
            // Group by symbol
            let mut symbol_trades: HashMap<String, Vec<&Trade>> = HashMap::new();
            for trade in user_trade_list {
                symbol_trades.entry(trade.symbol.clone()).or_insert_with(Vec::new).push(trade);
            }
            
            // For each symbol, calculate net position change
            for (symbol, trades) in symbol_trades.iter() {
                let net_size_delta = trades.iter().fold(0i64, |acc, trade| {
                    let delta = match trade.side.as_str() {
                        "LONG" => trade.quantity as i64,
                        "SHORT" => -(trade.quantity as i64),
                        _ => 0,
                    };
                    acc + delta
                });
                
                if net_size_delta == 0 {
                    continue; // Skip if no net change
                }
                
                // Calculate average entry price from trades
                let total_notional: f64 = trades.iter()
                    .map(|t| t.quantity * t.price)
                    .sum();
                let total_quantity: f64 = trades.iter()
                    .map(|t| t.quantity)
                    .sum();
                let avg_entry_price = if total_quantity > 0.0 {
                    (total_notional / total_quantity) as u64
                } else {
                    continue;
                };
                
                debug!(
                    "User {} symbol {}: net_size_delta={}, avg_price={}",
                    user_id, symbol, net_size_delta, avg_entry_price
                );
                
                // Build CPI instruction to call position management contract
                // Note: This requires user signature. In production, users would need to
                // pre-sign transactions or use a relayer authority pattern.
                let user_pubkey = match Pubkey::from_str(user_id) {
                    Ok(pk) => pk,
                    Err(e) => {
                        error!("Invalid user pubkey {}: {}", user_id, e);
                        continue;
                    }
                };
                
                // Determine side from net position
                let side = if net_size_delta > 0 {
                    // For LONG positions, side is "LONG"
                    // For SHORT positions, we'd need to track the original side
                    // For simplicity, assume LONG for positive delta
                    "LONG"
                } else {
                    "SHORT"
                };
                
                // Default leverage (could be extracted from trades if available)
                let leverage = 10u16;
                
                // Build transaction for position update
                match self.tx_builder.build_position_update_transaction(
                    &user_pubkey,
                    symbol,
                    side,
                    net_size_delta,
                    avg_entry_price,
                    leverage,
                ).await {
                    Ok(transaction) => {
                        info!(
                            "Built position update transaction for user {} symbol {}",
                            user_id, symbol
                        );
                        
                        // TODO: Submit transaction
                        // Note: Transaction requires user signature, so this would need to be
                        // handled differently in production (pre-signed txs, relayer authority, etc.)
                        // For now, we'll log that the transaction was built but not submitted
                        debug!("Transaction built but not submitted (requires user signature)");
                    }
                    Err(e) => {
                        error!(
                            "Failed to build position update transaction for user {} symbol {}: {}",
                            user_id, symbol, e
                        );
                    }
                }
            }
        }
        
        // Step 5: Mark trades as settled in database
        // In production, this should happen after successful on-chain confirmation
        for trade in &trades_to_settle {
            self.db.mark_trade_settled(&trade.id).await?;
        }
        
        info!("Batch settlement completed for {} trades", trades_to_settle.len());
        Ok(())
    }
}

