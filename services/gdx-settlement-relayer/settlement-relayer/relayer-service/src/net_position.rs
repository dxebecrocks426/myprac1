use crate::database::Trade;
use std::collections::HashMap;
use tracing::debug;

#[derive(Clone)]
pub struct NetPositionCalculator;

impl NetPositionCalculator {
    pub fn new() -> Self {
        Self
    }

    /// Calculate net position changes per user per symbol
    /// Returns HashMap<(user_id, symbol), net_size_delta>
    /// Example: User trades +10, -3, +5 = net +12 position change
    pub fn calculate_net_positions(
        &self,
        trades: &[Trade],
    ) -> HashMap<(String, String), i64> {
        let mut net_positions: HashMap<(String, String), i64> = HashMap::new();
        
        for trade in trades {
            let key = (trade.user_id.clone(), trade.symbol.clone());
            let size_delta = match trade.side.as_str() {
                "LONG" => trade.quantity as i64,
                "SHORT" => -(trade.quantity as i64),
                _ => {
                    debug!("Unknown trade side: {}, skipping", trade.side);
                    continue;
                }
            };
            
            *net_positions.entry(key).or_insert(0) += size_delta;
        }
        
        debug!("Calculated net positions for {} unique user/symbol pairs", net_positions.len());
        net_positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_net_position_calculation() {
        let calc = NetPositionCalculator::new();
        
        let trades = vec![
            Trade {
                id: "1".to_string(),
                user_id: "user1".to_string(),
                symbol: "BTC-USDT-PERP".to_string(),
                side: "LONG".to_string(),
                quantity: 10.0,
                price: 50000.0,
                timestamp: 1000,
                status: "PENDING".to_string(),
                created_at: chrono::Utc::now(),
            },
            Trade {
                id: "2".to_string(),
                user_id: "user1".to_string(),
                symbol: "BTC-USDT-PERP".to_string(),
                side: "SHORT".to_string(),
                quantity: 3.0,
                price: 51000.0,
                timestamp: 1001,
                status: "PENDING".to_string(),
                created_at: chrono::Utc::now(),
            },
            Trade {
                id: "3".to_string(),
                user_id: "user1".to_string(),
                symbol: "BTC-USDT-PERP".to_string(),
                side: "LONG".to_string(),
                quantity: 5.0,
                price: 52000.0,
                timestamp: 1002,
                status: "PENDING".to_string(),
                created_at: chrono::Utc::now(),
            },
        ];
        
        let net_positions = calc.calculate_net_positions(&trades);
        
        assert_eq!(
            net_positions.get(&("user1".to_string(), "BTC-USDT-PERP".to_string())),
            Some(&12i64) // +10 -3 +5 = +12
        );
    }
}

