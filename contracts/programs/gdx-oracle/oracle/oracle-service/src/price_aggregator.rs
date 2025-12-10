use std::sync::Arc;
use tracing::{info, warn};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use crate::error::{Result, OracleServiceError};
use crate::pyth_client::{PriceData, PriceSource};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusPrice {
    pub price: Decimal,
    pub confidence: Decimal,
    pub timestamp: i64,
    pub source_count: usize,
    pub sources: Vec<PriceSource>,
}

pub struct PriceAggregator {
    max_deviation_bps: u64, // Maximum deviation in basis points (e.g., 100 = 1%)
}

impl PriceAggregator {
    pub fn new(max_deviation_bps: u64) -> Self {
        Self {
            max_deviation_bps,
        }
    }

    /// Aggregate prices from multiple sources into consensus price
    pub fn aggregate_prices(&self, prices: Vec<PriceData>) -> Result<ConsensusPrice> {
        if prices.is_empty() {
            return Err(OracleServiceError::NoPricesAvailable);
        }

        if prices.len() == 1 {
            // Single source - return as-is
            let price_data = &prices[0];
            let normalized_price = self.normalize_price(price_data.price, price_data.expo);
            return Ok(ConsensusPrice {
                price: normalized_price,
                confidence: Decimal::from(price_data.confidence) * Decimal::from(10).powi(price_data.expo),
                timestamp: price_data.timestamp,
                source_count: 1,
                sources: vec![price_data.source.clone()],
            });
        }

        // Normalize all prices to same scale
        let normalized: Vec<(Decimal, PriceData)> = prices
            .iter()
            .map(|p| (self.normalize_price(p.price, p.expo), p.clone()))
            .collect();

        // Calculate median (manipulation resistant)
        let mut sorted_prices: Vec<Decimal> = normalized.iter().map(|(price, _)| *price).collect();
        sorted_prices.sort();
        
        let median = if sorted_prices.len() % 2 == 0 {
            let mid = sorted_prices.len() / 2;
            (sorted_prices[mid - 1] + sorted_prices[mid]) / dec!(2)
        } else {
            sorted_prices[sorted_prices.len() / 2]
        };

        // Detect outliers (> max_deviation threshold)
        let max_deviation = median * Decimal::from(self.max_deviation_bps) / dec!(10000);
        let mut valid_prices = Vec::new();
        let mut outliers = Vec::new();

        for (normalized_price, price_data) in &normalized {
            let deviation = if *normalized_price > median {
                *normalized_price - median
            } else {
                median - *normalized_price
            };

            if deviation > max_deviation {
                warn!("Outlier detected: source {:?}, price: {}, median: {}, deviation: {}", 
                    price_data.source, normalized_price, median, deviation);
                outliers.push(price_data.clone());
            } else {
                valid_prices.push((*normalized_price, price_data.clone()));
            }
        }

        // Need at least one valid price
        if valid_prices.is_empty() {
            return Err(OracleServiceError::OutlierDetected(
                format!("All prices are outliers. Median: {}, Outliers: {}", median, outliers.len())
            ));
        }

        // Calculate weighted average of valid prices (weighted by confidence)
        let total_weight = valid_prices.iter()
            .map(|(_, p)| Decimal::from(p.confidence) * Decimal::from(10).powi(p.expo))
            .sum::<Decimal>();

        if total_weight == Decimal::ZERO {
            // Fallback to simple average if no confidence data
            let avg_price: Decimal = valid_prices.iter()
                .map(|(price, _)| *price)
                .sum::<Decimal>() / Decimal::from(valid_prices.len());
            
            Ok(ConsensusPrice {
                price: avg_price,
                confidence: Decimal::ZERO,
                timestamp: valid_prices[0].1.timestamp,
                source_count: valid_prices.len(),
                sources: valid_prices.iter().map(|(_, p)| p.source.clone()).collect(),
            })
        } else {
            let weighted_sum: Decimal = valid_prices.iter()
                .map(|(price, p)| {
                    let weight = Decimal::from(p.confidence) * Decimal::from(10).powi(p.expo);
                    *price * weight
                })
                .sum();

            let avg_confidence = total_weight / Decimal::from(valid_prices.len());

            Ok(ConsensusPrice {
                price: weighted_sum / total_weight,
                confidence: avg_confidence,
                timestamp: valid_prices[0].1.timestamp,
                source_count: valid_prices.len(),
                sources: valid_prices.iter().map(|(_, p)| p.source.clone()).collect(),
            })
        }
    }

    /// Calculate median price
    pub fn calculate_median(&self, prices: &[Decimal]) -> Decimal {
        let mut sorted = prices.to_vec();
        sorted.sort();
        
        if sorted.len() % 2 == 0 {
            let mid = sorted.len() / 2;
            (sorted[mid - 1] + sorted[mid]) / dec!(2)
        } else {
            sorted[sorted.len() / 2]
        }
    }

    /// Detect outliers in price data
    pub fn detect_outliers(&self, prices: &[PriceData], threshold_bps: u64) -> Vec<PriceData> {
        if prices.len() < 2 {
            return Vec::new();
        }

        let normalized: Vec<Decimal> = prices.iter()
            .map(|p| self.normalize_price(p.price, p.expo))
            .collect();

        let median = self.calculate_median(&normalized);
        let threshold = median * Decimal::from(threshold_bps) / dec!(10000);

        prices.iter()
            .enumerate()
            .filter_map(|(i, price_data)| {
                let normalized_price = normalized[i];
                let deviation = if normalized_price > median {
                    normalized_price - median
                } else {
                    median - normalized_price
                };

                if deviation > threshold {
                    Some(price_data.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Calculate weighted average
    pub fn weighted_average(&self, prices: &[(Decimal, Decimal)]) -> Decimal {
        // prices: (price, weight) pairs
        let total_weight: Decimal = prices.iter().map(|(_, weight)| *weight).sum();
        if total_weight == Decimal::ZERO {
            return Decimal::ZERO;
        }

        let weighted_sum: Decimal = prices.iter()
            .map(|(price, weight)| *price * *weight)
            .sum();

        weighted_sum / total_weight
    }

    /// Normalize price to standard scale (exponent -8)
    fn normalize_price(&self, price: i64, expo: i32) -> Decimal {
        let base_expo = -8;
        let price_decimal = Decimal::from(price);
        
        if expo < base_expo {
            // Multiply by 10^(expo - base_expo)
            price_decimal * Decimal::from(10).powi(expo - base_expo)
        } else if expo > base_expo {
            // Divide by 10^(base_expo - expo)
            price_decimal / Decimal::from(10).powi(base_expo - expo)
        } else {
            price_decimal
        }
    }
}

