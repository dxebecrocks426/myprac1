use std::sync::Arc;
use std::collections::HashMap;
use tokio::time::{interval, Duration};
use tracing::{info, warn, error};
use dashmap::DashMap;
use tokio::sync::RwLock;
use rust_decimal::Decimal;
use crate::database::Database;
use crate::oracle_client::OracleClient;
use crate::pnl_tracker::PnLTracker;
use crate::margin_calculator::MarginCalculator;
use crate::error::Result;

pub struct PositionMonitor {
        db: Arc<Database>,
        oracle_client: Arc<OracleClient>,
        position_cache: Arc<RwLock<DashMap<String, crate::database::Position>>>,
        pnl_tracker: Arc<PnLTracker>,
        margin_calc: Arc<MarginCalculator>,
}

#[derive(Debug, Clone)]
pub struct LiquidationRisk {
    pub position_id: uuid::Uuid,
    pub margin_ratio: Decimal,
    pub liquidation_price: Decimal,
    pub mark_price: Decimal,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    Safe,
    Warning,
    Critical,
}

impl PositionMonitor {
    pub fn new(
        db: Arc<Database>,
        oracle_client: Arc<OracleClient>,
        position_cache: Arc<RwLock<DashMap<String, Position>>>,
        pnl_tracker: Arc<PnLTracker>,
    ) -> Self {
        Self {
            db,
            oracle_client,
            position_cache,
            pnl_tracker,
            margin_calc: Arc::new(MarginCalculator::new()),
        }
    }

    pub async fn start(&self) {
        info!("Starting position monitor");
        
        let mut update_interval = interval(Duration::from_millis(100)); // 100ms for < 100ms latency
        
        loop {
            update_interval.tick().await;
            
            if let Err(e) = self.update_all_positions().await {
                error!("Error updating positions: {}", e);
            }
        }
    }

    async fn update_all_positions(&self) -> Result<()> {
        // Get all open positions from database
        let positions = self.db.get_all_open_positions().await
            .map_err(|e| crate::error::PositionError::Database(e))?;
        
        // Get unique symbols
        let symbols: Vec<String> = positions.iter()
            .map(|p| p.symbol.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        
                // Get mark prices for all symbols
        let mark_prices = self.oracle_client.get_prices_batch(&symbols).await
            .map_err(|e| crate::error::PositionError::Oracle(e.to_string()))?;
        
        // Update each position
        for position in positions {
            if let Some(&mark_price_scaled) = mark_prices.get(&position.symbol) {
                let mark_price = Decimal::from(mark_price_scaled) / Decimal::from(1_000_000u64);
                
            // Calculate unrealized PnL
            let unrealized_pnl = self.pnl_tracker.calculate_unrealized_pnl(
                position.side == "LONG",
                position.size.clone(),
                mark_price.clone(),
                position.entry_price.clone(),
            )
            .map_err(|e| crate::error::PositionError::Calculation(e.to_string()))?;
            
            // Calculate margin ratio
            let position_value = position.size.clone() * mark_price.clone();
            let margin_ratio = self.margin_calc.calculate_margin_ratio(
                position.margin.clone(),
                unrealized_pnl.clone(),
                position_value,
            )
            .map_err(|e| crate::error::PositionError::Calculation(e.to_string()))?;
            
            // Check liquidation risk
            let risk = self.check_liquidation_risk(&position, mark_price.clone(), margin_ratio.clone())
                .map_err(|e| crate::error::PositionError::Calculation(e.to_string()))?;
            
            // Update position cache
            let mut cache = self.position_cache.write().await;
            cache.insert(position.id.to_string(), position.clone());
            
            // Emit alerts if needed
            if risk.risk_level == RiskLevel::Critical {
                warn!("Critical liquidation risk for position {}: margin_ratio={}", 
                    position.id, margin_ratio);
            } else if risk.risk_level == RiskLevel::Warning {
                info!("Warning: Position {} approaching liquidation: margin_ratio={}", 
                    position.id, margin_ratio);
            }
            }
        }
        
        Ok(())
    }

    fn check_liquidation_risk(
        &self,
        position: &Position,
        mark_price: Decimal,
        margin_ratio: Decimal,
    ) -> Result<LiquidationRisk> {
        let risk_level = if margin_ratio < Decimal::from(5) / Decimal::from(1000) { // 0.5%
            RiskLevel::Critical
        } else if margin_ratio < Decimal::from(10) / Decimal::from(1000) { // 1.0%
            RiskLevel::Warning
        } else {
            RiskLevel::Safe
        };
        
        Ok(LiquidationRisk {
            position_id: position.id,
            margin_ratio,
            liquidation_price: position.liquidation_price.clone(),
            mark_price,
            risk_level,
        })
    }

    pub async fn publish_position_update(&self, position: &Position) -> Result<()> {
        // Update cache
        let mut cache = self.position_cache.write().await;
        cache.insert(position.id.to_string(), position.clone());
        
        // In production, publish to WebSocket clients
        // For now, just log
        info!("Published position update: {}", position.id);
        Ok(())
    }
}

