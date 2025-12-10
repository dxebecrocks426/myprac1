use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tracing::{info, warn, error};
use solana_sdk::pubkey::Pubkey;
use crate::error::{Result, OracleServiceError};
use crate::pyth_client::{PythClient, PriceData, PriceSource};
use crate::switchboard_client::SwitchboardClient;
use crate::price_aggregator::{PriceAggregator, ConsensusPrice};

#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Down,
}

pub struct OracleManager {
    pyth_client: Arc<PythClient>,
    switchboard_client: Arc<SwitchboardClient>,
    price_aggregator: Arc<PriceAggregator>,
    source_health: Arc<RwLock<HashMap<String, HealthStatus>>>,
    symbol_configs: Arc<RwLock<HashMap<String, SymbolConfig>>>,
}

#[derive(Debug, Clone)]
pub struct SymbolConfig {
    pub symbol: String,
    pub pyth_feed: Pubkey,
    pub switchboard_aggregator: Pubkey,
}

impl OracleManager {
    pub fn new(
        pyth_client: Arc<PythClient>,
        switchboard_client: Arc<SwitchboardClient>,
        price_aggregator: Arc<PriceAggregator>,
    ) -> Self {
        Self {
            pyth_client,
            switchboard_client,
            price_aggregator,
            source_health: Arc::new(RwLock::new(HashMap::new())),
            symbol_configs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Initialize oracle manager
    pub async fn initialize(&self) -> Result<()> {
        info!("Initializing Oracle Manager");
        
        // Initialize source health status
        {
            let mut health = self.source_health.write().await;
            health.insert("PYTH".to_string(), HealthStatus::Healthy);
            health.insert("SWITCHBOARD".to_string(), HealthStatus::Healthy);
        }

        info!("Oracle Manager initialized");
        Ok(())
    }

    /// Get consensus price for a symbol
    pub async fn get_price(&self, symbol: &str) -> Result<ConsensusPrice> {
        let config = {
            let configs = self.symbol_configs.read().await;
            configs.get(symbol).cloned()
        };

        let config = config.ok_or_else(|| {
            OracleServiceError::SourceUnavailable(format!("No config for symbol: {}", symbol))
        })?;

        // Fetch prices from all sources in parallel
        let mut prices = Vec::new();

        // Try Pyth
        match self.pyth_client.get_price(&config.pyth_feed).await {
            Ok(price_data) => {
                if self.pyth_client.validate_price_freshness(&price_data).is_ok() {
                    prices.push(price_data);
                } else {
                    warn!("Pyth price stale for {}", symbol);
                }
            }
            Err(e) => {
                warn!("Failed to fetch Pyth price for {}: {:?}", symbol, e);
                self.update_source_health("PYTH", HealthStatus::Degraded).await;
            }
        }

        // Try Switchboard
        match self.switchboard_client.get_price(&config.switchboard_aggregator).await {
            Ok(price_data) => {
                if self.switchboard_client.validate_update_freshness(
                    &crate::switchboard_client::AggregatorResult {
                        value: price_data.price,
                        timestamp: price_data.timestamp,
                        oracle_count: 0,
                    }
                ).is_ok() {
                    prices.push(price_data);
                } else {
                    warn!("Switchboard price stale for {}", symbol);
                }
            }
            Err(e) => {
                warn!("Failed to fetch Switchboard price for {}: {:?}", symbol, e);
                self.update_source_health("SWITCHBOARD", HealthStatus::Degraded).await;
            }
        }

        if prices.is_empty() {
            return Err(OracleServiceError::NoPricesAvailable);
        }

        // Aggregate prices into consensus
        self.price_aggregator.aggregate_prices(prices)
    }

    /// Subscribe to price feeds (placeholder for WebSocket subscriptions)
    pub async fn subscribe_to_feeds(&self, symbols: &[String]) -> Result<()> {
        info!("Subscribing to {} symbols", symbols.len());
        
        // TODO: Implement WebSocket subscriptions to Pyth and Switchboard
        // This would maintain persistent connections and receive real-time updates
        
        Ok(())
    }

    /// Check source health status
    pub async fn check_source_health(&self, source: &str) -> HealthStatus {
        let health = self.source_health.read().await;
        health.get(source)
            .cloned()
            .unwrap_or(HealthStatus::Down)
    }

    /// Update source health status
    async fn update_source_health(&self, source: &str, status: HealthStatus) {
        let mut health_map = self.source_health.write().await;
        health_map.insert(source.to_string(), status);
    }

    /// Add symbol configuration
    pub async fn add_symbol_config(&self, config: SymbolConfig) {
        let mut configs = self.symbol_configs.write().await;
        configs.insert(config.symbol.clone(), config);
    }

    /// Get all configured symbols
    pub async fn get_symbols(&self) -> Vec<String> {
        let configs = self.symbol_configs.read().await;
        configs.keys().cloned().collect()
    }
}

