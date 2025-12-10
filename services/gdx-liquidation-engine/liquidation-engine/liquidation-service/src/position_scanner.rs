use std::sync::Arc;
use std::collections::HashMap;
use tokio::time::{interval, Duration};
use tracing::{info, warn};
use rust_decimal::Decimal;
use uuid::Uuid;
use crate::database::{Database, Position};
use crate::liquidation_queue::LiquidationQueue;
use crate::error::{Result, LiquidationError};

#[derive(Debug, Clone)]
pub struct LiquidatablePosition {
    pub position_id: Uuid,
    pub owner: String,
    pub symbol: String,
    pub margin_ratio: Decimal,
    pub priority_score: Decimal,
    pub mark_price: Decimal,
}

pub struct PositionScanner {
    db: Arc<Database>,
    liquidation_queue: Arc<LiquidationQueue>,
    check_interval_ms: u64,
}

impl PositionScanner {
    pub fn new(
        db: Arc<Database>,
        liquidation_queue: Arc<LiquidationQueue>,
    ) -> Self {
        Self {
            db,
            liquidation_queue,
            check_interval_ms: 1000, // 1 second
        }
    }

    /// Scan all positions and identify liquidatable ones
    pub async fn scan_positions(&self) -> Result<Vec<LiquidatablePosition>> {
        // Get all open positions from database
        let positions = self.db.get_all_open_positions().await
            .map_err(|e| LiquidationError::Database(e))?;

        let mut liquidatable = Vec::new();
        let mut price_cache: HashMap<String, Decimal> = HashMap::new();

        for position in positions {
            // Get mark price (cache per symbol)
            let mark_price = if let Some(&cached) = price_cache.get(&position.symbol) {
                cached
            } else {
                // In production, get from oracle client
                // For now, use placeholder
                let price = Decimal::from(50000); // Placeholder
                price_cache.insert(position.symbol.clone(), price);
                price
            };

            // Calculate margin ratio
            let position_value = position.size.clone() * mark_price.clone();
            let unrealized_pnl = self.calculate_unrealized_pnl(
                position,
                mark_price.clone(),
            )?;
            
            let margin_ratio = if position_value > Decimal::ZERO {
                (position.margin.clone() + unrealized_pnl.clone()) / position_value
            } else {
                Decimal::ZERO
            };

            // Get maintenance margin ratio based on leverage
            let maintenance_margin_ratio = self.get_maintenance_margin_ratio(position.leverage as u16);

            // Check if liquidatable
            if margin_ratio < maintenance_margin_ratio {
                let priority_score = self.calculate_priority_score(margin_ratio.clone());
                
                liquidatable.push(LiquidatablePosition {
                    position_id: position.id,
                    owner: position.owner.clone(),
                    symbol: position.symbol.clone(),
                    margin_ratio,
                    priority_score,
                    mark_price,
                });
            }
        }

        Ok(liquidatable)
    }

    /// Check if position is liquidatable
    pub fn is_liquidatable(
        &self,
        margin_ratio: Decimal,
        leverage: u16,
    ) -> bool {
        let maintenance_margin_ratio = self.get_maintenance_margin_ratio(leverage);
        margin_ratio < maintenance_margin_ratio
    }

    /// Calculate priority score (lower margin ratio = higher priority)
    fn calculate_priority_score(&self, margin_ratio: Decimal) -> Decimal {
        // Priority score = 1 / margin_ratio (higher score = more urgent)
        // Clamp to avoid division by zero
        if margin_ratio <= Decimal::ZERO {
            Decimal::from(1_000_000) // Maximum priority
        } else {
            Decimal::from(1) / margin_ratio
        }
    }

    /// Get maintenance margin ratio based on leverage tier
    fn get_maintenance_margin_ratio(&self, leverage: u16) -> Decimal {
        match leverage {
            1..=20 => Decimal::from(25) / Decimal::from(1000),   // 2.5%
            21..=50 => Decimal::from(10) / Decimal::from(1000),  // 1.0%
            51..=100 => Decimal::from(5) / Decimal::from(1000),  // 0.5%
            101..=500 => Decimal::from(25) / Decimal::from(10000), // 0.25%
            501..=1000 => Decimal::from(1) / Decimal::from(1000),  // 0.1%
            _ => Decimal::from(25) / Decimal::from(1000), // Default to safest
        }
    }

    /// Calculate unrealized PnL
    fn calculate_unrealized_pnl(
        &self,
        position: &crate::database::Position,
        mark_price: Decimal,
    ) -> Result<Decimal> {
        let price_diff = if position.side == "LONG" {
            mark_price
                .checked_sub(position.entry_price.clone())
                .ok_or_else(|| LiquidationError::Calculation("Overflow".to_string()))?
        } else {
            position.entry_price.clone()
                .checked_sub(mark_price)
                .ok_or_else(|| LiquidationError::Calculation("Overflow".to_string()))?
        };
        
        position.size.clone()
            .checked_mul(price_diff)
            .ok_or_else(|| LiquidationError::Calculation("Overflow in PnL calculation".to_string()))
    }

    /// Start scanning loop
    pub async fn start(&self) {
        let mut timer = interval(Duration::from_millis(self.check_interval_ms));
        
        loop {
            timer.tick().await;
            
            match self.scan_positions().await {
                Ok(liquidatable) => {
                    if !liquidatable.is_empty() {
                        info!("Found {} liquidatable positions", liquidatable.len());
                        
                        // Add to liquidation queue
                        for pos in liquidatable {
                            if let Err(e) = self.liquidation_queue.add_to_queue(
                                pos.position_id,
                                pos.priority_score,
                                pos.margin_ratio,
                            ).await {
                                warn!("Failed to add position {} to queue: {:?}", pos.position_id, e);
                            }
                        }
                    }
                }
                Err(e) => {
                    warn!("Error scanning positions: {:?}", e);
                }
            }
        }
    }
}

