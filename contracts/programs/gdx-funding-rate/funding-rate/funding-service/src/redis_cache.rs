use std::sync::Arc;
use redis::AsyncCommands;
use tracing::{info, warn};
use crate::error::{Result, FundingServiceError};
use crate::funding_calculator::FundingRate;

pub struct RedisCache {
    client: Arc<redis::Client>,
}

impl RedisCache {
    pub async fn new() -> Result<Arc<Self>> {
        let redis_url = std::env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
        
        let client = redis::Client::open(redis_url)
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        Ok(Arc::new(Self {
            client: Arc::new(client),
        }))
    }

    /// Cache funding rate
    pub async fn cache_funding_rate(&self, rate: &FundingRate) -> Result<()> {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        let key = format!("funding_rate:{}", rate.symbol);
        let value = serde_json::to_string(rate)
            .map_err(|e| FundingServiceError::Calculation(format!("Serialization error: {}", e)))?;
        
        // Set with 60 second TTL
        conn.set_ex::<_, _, ()>(key, value, 60).await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        Ok(())
    }

    /// Get cached funding rate
    pub async fn get_cached_rate(&self, symbol: &str) -> Result<Option<FundingRate>> {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        let key = format!("funding_rate:{}", symbol);
        let value: Option<String> = conn.get(key).await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        if let Some(val) = value {
            let rate: FundingRate = serde_json::from_str(&val)
                .map_err(|e| FundingServiceError::Calculation(format!("Deserialization error: {}", e)))?;
            Ok(Some(rate))
        } else {
            Ok(None)
        }
    }

    /// Cache hourly samples
    pub async fn cache_hourly_samples(&self, symbol: &str, samples: &[rust_decimal::Decimal]) -> Result<()> {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        let key = format!("funding_samples:{}", symbol);
        let value = serde_json::to_string(samples)
            .map_err(|e| FundingServiceError::Calculation(format!("Serialization error: {}", e)))?;
        
        // Set with 1 hour TTL
        conn.set_ex::<_, _, ()>(key, value, 3600).await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        Ok(())
    }

    /// Get cached hourly samples
    pub async fn get_cached_samples(&self, symbol: &str) -> Result<Option<Vec<rust_decimal::Decimal>>> {
        let mut conn = self.client.get_async_connection().await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        let key = format!("funding_samples:{}", symbol);
        let value: Option<String> = conn.get(key).await
            .map_err(|e| FundingServiceError::Redis(e))?;
        
        if let Some(val) = value {
            let samples: Vec<rust_decimal::Decimal> = serde_json::from_str(&val)
                .map_err(|e| FundingServiceError::Calculation(format!("Deserialization error: {}", e)))?;
            Ok(Some(samples))
        } else {
            Ok(None)
        }
    }
}

