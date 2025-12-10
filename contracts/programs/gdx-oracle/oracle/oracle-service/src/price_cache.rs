use std::sync::Arc;
use redis::AsyncCommands;
use tracing::{info, warn};
use crate::error::{Result, OracleServiceError};
use crate::price_aggregator::ConsensusPrice;

pub struct PriceCache {
    client: Arc<redis::Client>,
}

impl PriceCache {
    pub async fn new() -> Result<Arc<Self>> {
        let redis_url = std::env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
        
        let client = redis::Client::open(redis_url)
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        Ok(Arc::new(Self {
            client: Arc::new(client),
        }))
    }

    /// Cache consensus price
    pub async fn cache_price(&self, symbol: &str, price: &ConsensusPrice) -> Result<()> {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        let key = format!("oracle:price:{}", symbol);
        let value = serde_json::to_string(price)
            .map_err(|e| OracleServiceError::InvalidPrice(format!("Serialization error: {}", e)))?;
        
        // Set with 60 second TTL
        conn.set_ex::<_, _, ()>(key, value, 60).await
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        Ok(())
    }

    /// Get cached price
    pub async fn get_cached_price(&self, symbol: &str) -> Result<Option<ConsensusPrice>> {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        let key = format!("oracle:price:{}", symbol);
        let value: Option<String> = conn.get(key).await
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        if let Some(val) = value {
            let price: ConsensusPrice = serde_json::from_str(&val)
                .map_err(|e| OracleServiceError::InvalidPrice(format!("Deserialization error: {}", e)))?;
            Ok(Some(price))
        } else {
            Ok(None)
        }
    }

    /// Publish price update to subscribers
    pub async fn publish_update(&self, symbol: &str, price: &ConsensusPrice) -> Result<() {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        let channel = format!("oracle:updates:{}", symbol);
        let message = serde_json::to_string(price)
            .map_err(|e| OracleServiceError::InvalidPrice(format!("Serialization error: {}", e)))?;
        
        conn.publish::<_, _, ()>(channel, message).await
            .map_err(|e| OracleServiceError::Redis(e))?;
        
        info!("Published price update for {} to channel {}", symbol, channel);
        Ok(())
    }
}

