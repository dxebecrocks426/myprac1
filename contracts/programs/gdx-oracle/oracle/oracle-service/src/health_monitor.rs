use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use tracing::{info, warn, error};
use rust_decimal::Decimal;
use crate::error::{Result, OracleServiceError};
use crate::price_aggregator::ConsensusPrice;

#[derive(Debug, Clone)]
pub struct Alert {
    pub symbol: String,
    pub alert_type: String,
    pub message: String,
    pub severity: String,
    pub timestamp: DateTime<Utc>,
}

pub struct HealthMonitor {
    last_prices: Arc<RwLock<HashMap<String, ConsensusPrice>>>,
    last_update_times: Arc<RwLock<HashMap<String, DateTime<Utc>>>>,
    max_staleness_seconds: i64,
    max_price_jump_percentage: Decimal,
}

impl HealthMonitor {
    pub fn new(max_staleness_seconds: i64, max_price_jump_percentage: Decimal) -> Self {
        Self {
            last_prices: Arc::new(RwLock::new(HashMap::new())),
            last_update_times: Arc::new(RwLock::new(HashMap::new())),
            max_staleness_seconds,
            max_price_jump_percentage,
        }
    }

    /// Check price freshness
    pub async fn check_price_freshness(&self, symbol: &str) -> Result<bool> {
        let update_times = self.last_update_times.read().await;
        
        if let Some(last_update) = update_times.get(symbol) {
            let now = Utc::now();
            let age = (now - *last_update).num_seconds();
            
            if age > self.max_staleness_seconds {
                warn!("Price stale for {}: {} seconds old", symbol, age);
                return Ok(false);
            }
        }
        
        Ok(true)
    }

    /// Detect price anomaly
    pub async fn detect_price_anomaly(
        &self,
        symbol: &str,
        new_price: &ConsensusPrice,
    ) -> Result<Option<Alert>> {
        let last_prices = self.last_prices.read().await;
        
        if let Some(last_price) = last_prices.get(symbol) {
            let price_change = if new_price.price > last_price.price {
                (new_price.price - last_price.price) / last_price.price * Decimal::from(100)
            } else {
                (last_price.price - new_price.price) / last_price.price * Decimal::from(100)
            };
            
            if price_change > self.max_price_jump_percentage {
                warn!("Large price jump detected for {}: {:.2}%", symbol, price_change);
                
                return Ok(Some(Alert {
                    symbol: symbol.to_string(),
                    alert_type: "LARGE_DEVIATION".to_string(),
                    message: format!("Price jumped {:.2}% from {} to {}", 
                        price_change, last_price.price, new_price.price),
                    severity: if price_change > Decimal::from(10) {
                        "CRITICAL".to_string()
                    } else {
                        "WARNING".to_string()
                    },
                    timestamp: Utc::now(),
                }));
            }
        }
        
        // Update last price
        {
            let mut prices = self.last_prices.write().await;
            prices.insert(symbol.to_string(), new_price.clone());
        }
        
        {
            let mut update_times = self.last_update_times.write().await;
            update_times.insert(symbol.to_string(), Utc::now());
        }
        
        Ok(None)
    }

    /// Track source health
    pub async fn track_source_health(
        &self,
        source: &str,
        symbol: &str,
        is_healthy: bool,
    ) -> Result<()> {
        if !is_healthy {
            warn!("Source {} unhealthy for symbol {}", source, symbol);
        }
        
        Ok(())
    }
}

