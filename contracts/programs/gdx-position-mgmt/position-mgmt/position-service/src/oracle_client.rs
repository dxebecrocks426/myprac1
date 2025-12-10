use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{info, warn, error};
use crate::error::{Result, PositionError};

pub struct OracleClient {
    prices: Arc<RwLock<HashMap<String, u64>>>,
    pyth_rpc_url: String,
}

impl OracleClient {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let pyth_rpc_url = std::env::var("PYTH_RPC_URL")
            .unwrap_or_else(|_| "https://hermes.pyth.network".to_string());
        
        let client = Arc::new(Self {
            prices: Arc::new(RwLock::new(HashMap::new())),
            pyth_rpc_url,
        });
        
        // Start price update task
        let client_clone = client.clone();
        tokio::spawn(async move {
            client_clone.start_price_updates().await;
        });
        
        Ok(client)
    }

    /// Get mark price for a symbol
    pub async fn get_mark_price(&self, symbol: &str) -> Result<u64> {
        let prices = self.prices.read().await;
        prices.get(symbol)
            .copied()
            .ok_or_else(|| PositionError::Oracle(format!("Price not found for symbol: {}", symbol)))
    }

    /// Get prices for multiple symbols
    pub async fn get_prices_batch(&self, symbols: &[String]) -> Result<HashMap<String, u64>> {
        let prices = self.prices.read().await;
        let mut result = HashMap::new();
        
        for symbol in symbols {
            if let Some(&price) = prices.get(symbol) {
                result.insert(symbol.clone(), price);
            } else {
                warn!("Price not found for symbol: {}", symbol);
            }
        }
        
        Ok(result)
    }

    /// Start background task to update prices
    async fn start_price_updates(&self) {
        let mut interval = interval(Duration::from_secs(1));
        
        loop {
            interval.tick().await;
            
            if let Err(e) = self.update_prices().await {
                error!("Error updating prices: {}", e);
            }
        }
    }

    /// Update prices from oracle
    async fn update_prices(&self) -> Result<()> {
        // Mock implementation - in production, integrate with Pyth Network
        // For now, simulate price updates
        
        let mut prices = self.prices.write().await;
        
        // Mock prices for common symbols
        prices.insert("BTC-USDT-PERP".to_string(), 50000_000000); // Scaled by 1e6
        prices.insert("ETH-USDT-PERP".to_string(), 3000_000000);
        prices.insert("SOL-USDT-PERP".to_string(), 100_000000);
        
        info!("Updated prices for {} symbols", prices.len());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_mark_price() {
        let client = OracleClient::new().await.unwrap();
        // Wait a bit for prices to be populated
        tokio::time::sleep(Duration::from_millis(1100)).await;
        
        let price = client.get_mark_price("BTC-USDT-PERP").await;
        assert!(price.is_ok());
    }
}

