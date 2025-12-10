use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::error::{Result, LiquidationError};

pub struct LiquidatorRewards;

impl LiquidatorRewards {
    pub fn new() -> Self {
        Self
    }

    /// Calculate liquidator reward (2.5% of liquidated value)
    pub fn calculate_reward(&self, liquidated_value: Decimal) -> Result<Decimal> {
        liquidated_value
            .checked_mul(dec!(0.025))
            .ok_or_else(|| LiquidationError::Calculation("Overflow in reward calculation".to_string()))
    }

    /// Calculate liquidated value
    pub fn calculate_liquidated_value(
        &self,
        liquidated_size: Decimal,
        liquidation_price: Decimal,
    ) -> Result<Decimal> {
        liquidated_size
            .checked_mul(liquidation_price)
            .ok_or_else(|| LiquidationError::Calculation("Overflow in value calculation".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_calculate_reward() {
        let rewards = LiquidatorRewards::new();
        let liquidated_value = dec!(10000);
        let reward = rewards.calculate_reward(liquidated_value).unwrap();
        assert_eq!(reward, dec!(250)); // 2.5% of 10000 = 250
    }

    #[test]
    fn test_calculate_liquidated_value() {
        let rewards = LiquidatorRewards::new();
        let value = rewards.calculate_liquidated_value(dec!(10), dec!(50000)).unwrap();
        assert_eq!(value, dec!(500000));
    }
}

