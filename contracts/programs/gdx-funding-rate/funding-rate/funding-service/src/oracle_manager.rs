use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{info, warn};
use crate::error::{Result, FundingServiceError};

pub struct OracleManager {
    pyth_client: Option<Arc<dyn PythOracle>>,
    switchboard_client: Option<Arc<dyn SwitchboardOracle>>,
    price_cache: Arc<RwLock<HashMap<String, (u64, chrono::DateTime<chrono::Utc>)>>>,
    cache_ttl_seconds: i64,
}

pub trait PythOracle: Send + Sync {
    async fn get_price(&self, symbol: &str) -> Result<u64>;
    async fn get_prices_batch(&self, symbols: &[String]) -> Result<HashMap<String, u64>>;
}

pub trait SwitchboardOracle: Send + Sync {
    async fn get_price(&self, symbol: &str) -> Result<u64>;
    async fn get_prices_batch(&self, symbols: &[String]) -> Result<HashMap<String, u64>>;
}

impl OracleManager {
    pub fn new() -> Self {
        Self {
            pyth_client: None,
            switchboard_client: None,
            price_cache: Arc::new(RwLock::new(HashMap::new())),
            cache_ttl_seconds: 5, // 5 second cache TTL
        }
    }

    /// Get mark price (from internal oracle/DEX)
    pub async fn get_mark_price(&self, symbol: &str) -> Result<u64> {
        // Check cache first
        {
            let cache = self.price_cache.read().await;
            if let Some((price, timestamp)) = cache.get(symbol) {
                let age = chrono::Utc::now().timestamp() - timestamp.timestamp();
                if age < self.cache_ttl_seconds {
                    return Ok(*price);
                }
            }
        }

        // TODO: Fetch from internal oracle
        // For now, return placeholder
        Ok(50000_000000) // 50000 scaled by 1e6
    }

    /// Get index price (from Pyth/Switchboard)
    pub async fn get_index_price(&self, symbol: &str) -> Result<u64> {
        // Try Pyth first
        if let Some(ref pyth) = self.pyth_client {
            match pyth.get_price(symbol).await {
                Ok(price) => {
                    // Cache the price
                    let mut cache = self.price_cache.write().await;
                    cache.insert(symbol.to_string(), (price, chrono::Utc::now()));
                    return Ok(price);
                }
                Err(e) => {
                    warn!("Pyth oracle failed for {}: {:?}, trying Switchboard", symbol, e);
                }
            }
        }

        // Fallback to Switchboard
        if let Some(ref switchboard) = self.switchboard_client {
            match switchboard.get_price(symbol).await {
                Ok(price) => {
                    // Cache the price
                    let mut cache = self.price_cache.write().await;
                    cache.insert(symbol.to_string(), (price, chrono::Utc::now()));
                    return Ok(price);
                }
                Err(e) => {
                    return Err(FundingServiceError::Oracle(format!("Both oracles failed: {:?}", e)));
                }
            }
        }

        Err(FundingServiceError::Oracle("No oracle clients configured".to_string()))
    }

    /// Get prices for multiple symbols in batch
    pub async fn get_prices_batch(&self, symbols: &[String]) -> Result<HashMap<String, u64>> {
        let mut prices = HashMap::new();

        // Try Pyth batch first
        if let Some(ref pyth) = self.pyth_client {
            match pyth.get_prices_batch(symbols).await {
                Ok(pyth_prices) => {
                    // Update cache
                    let mut cache = self.price_cache.write().await;
                    for (symbol, price) in &pyth_prices {
                        cache.insert(symbol.clone(), (*price, chrono::Utc::now()));
                    }
                    return Ok(pyth_prices);
                }
                Err(_) => {
                    // Fall through to Switchboard
                }
            }
        }

        // Fallback to Switchboard batch
        if let Some(ref switchboard) = self.switchboard_client {
            match switchboard.get_prices_batch(symbols).await {
                Ok(switchboard_prices) => {
                    // Update cache
                    let mut cache = self.price_cache.write().await;
                    for (symbol, price) in &switchboard_prices {
                        cache.insert(symbol.clone(), (*price, chrono::Utc::now()));
                    }
                    return Ok(switchboard_prices);
                }
                Err(e) => {
                    return Err(FundingServiceError::Oracle(format!("Batch fetch failed: {:?}", e)));
                }
            }
        }

        Err(FundingServiceError::Oracle("No oracle clients configured".to_string()))
    }

    /// Validate price freshness
    pub fn validate_price_freshness(&self, timestamp: chrono::DateTime<chrono::Utc>, max_age_seconds: i64) -> bool {
        let age = chrono::Utc::now().timestamp() - timestamp.timestamp();
        age <= max_age_seconds
    }
}

