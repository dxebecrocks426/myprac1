use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::error::{Result, PositionError};

#[derive(Debug, Clone, Copy)]
pub struct LeverageTier {
    pub max_leverage: u16,
    pub initial_margin_rate: Decimal,      // e.g., 0.05 for 5%
    pub maintenance_margin_rate: Decimal, // e.g., 0.025 for 2.5%
    pub max_position_size: u64,
}

pub const LEVERAGE_TIERS: [LeverageTier; 5] = [
    LeverageTier {
        max_leverage: 20,
        initial_margin_rate: dec!(0.05),
        maintenance_margin_rate: dec!(0.025),
        max_position_size: u64::MAX,
    },
    LeverageTier {
        max_leverage: 50,
        initial_margin_rate: dec!(0.02),
        maintenance_margin_rate: dec!(0.01),
        max_position_size: 100_000,
    },
    LeverageTier {
        max_leverage: 100,
        initial_margin_rate: dec!(0.01),
        maintenance_margin_rate: dec!(0.005),
        max_position_size: 50_000,
    },
    LeverageTier {
        max_leverage: 500,
        initial_margin_rate: dec!(0.005),
        maintenance_margin_rate: dec!(0.0025),
        max_position_size: 20_000,
    },
    LeverageTier {
        max_leverage: 1000,
        initial_margin_rate: dec!(0.002),
        maintenance_margin_rate: dec!(0.001),
        max_position_size: 5_000,
    },
];

pub struct MarginCalculator;

impl MarginCalculator {
    pub fn new() -> Self {
        Self
    }

    /// Get leverage tier for given leverage and position size
    pub fn get_leverage_tier(&self, leverage: u16, position_size: u64) -> Result<LeverageTier> {
        for tier in &LEVERAGE_TIERS {
            if leverage <= tier.max_leverage && position_size <= tier.max_position_size {
                return Ok(*tier);
            }
        }
        Err(PositionError::LeverageExceeded(
            format!("Leverage {} with size {} exceeds all tiers", leverage, position_size)
        ))
    }

    /// Calculate initial margin required
    /// Initial Margin = (Position Size × Entry Price) / Leverage
    pub fn calculate_initial_margin(
        &self,
        size: Decimal,
        price: Decimal,
        leverage: u16,
    ) -> Result<Decimal> {
        let position_value = size
            .checked_mul(price)
            .ok_or_else(|| PositionError::Calculation("Position value overflow".to_string()))?;
        
        let leverage_decimal = Decimal::from(leverage);
        position_value
            .checked_div(leverage_decimal)
            .ok_or_else(|| PositionError::Calculation("Division by zero".to_string()))
    }

    /// Calculate maintenance margin
    /// Maintenance Margin = Initial Margin × Maintenance Margin Ratio
    pub fn calculate_maintenance_margin(
        &self,
        initial_margin: Decimal,
        tier: LeverageTier,
    ) -> Decimal {
        initial_margin * tier.maintenance_margin_rate
    }

    /// Calculate margin ratio
    /// Margin Ratio = (Margin + Unrealized PnL) / Position Value
    pub fn calculate_margin_ratio(
        &self,
        collateral: Decimal,
        unrealized_pnl: Decimal,
        position_value: Decimal,
    ) -> Result<Decimal> {
        if position_value.is_zero() {
            return Err(PositionError::Calculation("Position value is zero".to_string()));
        }
        
        let numerator = collateral
            .checked_add(unrealized_pnl)
            .ok_or_else(|| PositionError::Calculation("Overflow in margin ratio".to_string()))?;
        
        numerator
            .checked_div(position_value)
            .ok_or_else(|| PositionError::Calculation("Division error".to_string()))
    }

    /// Calculate liquidation price for long position
    /// Liquidation Price = Entry Price × (1 - 1/Leverage + Maintenance Margin Ratio)
    pub fn calculate_liquidation_price_long(
        &self,
        entry_price: Decimal,
        leverage: u16,
        maintenance_margin_rate: Decimal,
    ) -> Result<Decimal> {
        let leverage_decimal = Decimal::from(leverage);
        let one = dec!(1.0);
        let factor = one
            .checked_sub(one.checked_div(leverage_decimal)
                .ok_or_else(|| PositionError::Calculation("Invalid leverage".to_string()))?)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?
            .checked_add(maintenance_margin_rate)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?;
        
        entry_price
            .checked_mul(factor)
            .ok_or_else(|| PositionError::Calculation("Overflow in liquidation price".to_string()))
    }

    /// Calculate liquidation price for short position
    /// Liquidation Price = Entry Price × (1 + 1/Leverage - Maintenance Margin Ratio)
    pub fn calculate_liquidation_price_short(
        &self,
        entry_price: Decimal,
        leverage: u16,
        maintenance_margin_rate: Decimal,
    ) -> Result<Decimal> {
        let leverage_decimal = Decimal::from(leverage);
        let one = dec!(1.0);
        let factor = one
            .checked_add(one.checked_div(leverage_decimal)
                .ok_or_else(|| PositionError::Calculation("Invalid leverage".to_string()))?)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?
            .checked_sub(maintenance_margin_rate)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?;
        
        entry_price
            .checked_mul(factor)
            .ok_or_else(|| PositionError::Calculation("Overflow in liquidation price".to_string()))
    }

    /// Calculate average entry price for multiple entries
    /// Average Entry Price = Σ(Price × Size) / Σ(Size)
    pub fn calculate_average_entry_price(
        &self,
        trades: &[(Decimal, Decimal)], // (price, size)
    ) -> Result<Decimal> {
        let (total_value, total_size) = trades.iter()
            .fold((dec!(0), dec!(0)), |(val, size), (price, qty)| {
                (
                    val + (price * qty),
                    size + qty
                )
            });
        
        if total_size.is_zero() {
            return Err(PositionError::Calculation("Total size is zero".to_string()));
        }
        
        total_value
            .checked_div(total_size)
            .ok_or_else(|| PositionError::Calculation("Division error".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_initial_margin_calculation() {
        let calc = MarginCalculator::new();
        let margin = calc.calculate_initial_margin(
            dec!(10),
            dec!(50000),
            100
        ).unwrap();
        assert_eq!(margin, dec!(5000)); // 10 * 50000 / 100 = 5000
    }

    #[test]
    fn test_liquidation_price_long() {
        let calc = MarginCalculator::new();
        let liquidation_price = calc.calculate_liquidation_price_long(
            dec!(50000),
            100,
            dec!(0.005)
        ).unwrap();
        // Should be less than entry price for long
        assert!(liquidation_price < dec!(50000));
    }

    #[test]
    fn test_liquidation_price_short() {
        let calc = MarginCalculator::new();
        let liquidation_price = calc.calculate_liquidation_price_short(
            dec!(50000),
            100,
            dec!(0.005)
        ).unwrap();
        // Should be greater than entry price for short
        assert!(liquidation_price > dec!(50000));
    }

    #[test]
    fn test_average_entry_price() {
        let calc = MarginCalculator::new();
        let trades = vec![
            (dec!(50000), dec!(10)),
            (dec!(51000), dec!(5)),
        ];
        let avg = calc.calculate_average_entry_price(&trades).unwrap();
        // (50000*10 + 51000*5) / (10+5) = 50333.33...
        assert!(avg > dec!(50300) && avg < dec!(50400));
    }
}

