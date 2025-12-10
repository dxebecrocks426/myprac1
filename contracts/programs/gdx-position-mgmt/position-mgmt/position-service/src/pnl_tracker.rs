use rust_decimal::Decimal;
use crate::error::{Result, PositionError};

pub struct PnLTracker;

impl PnLTracker {
    pub fn new() -> Self {
        Self
    }

    /// Calculate unrealized PnL for a position
    /// Long: PnL = Size × (Mark Price - Entry Price)
    /// Short: PnL = Size × (Entry Price - Mark Price)
    pub fn calculate_unrealized_pnl(
        &self,
        is_long: bool,
        size: Decimal,
        mark_price: Decimal,
        entry_price: Decimal,
    ) -> Result<Decimal> {
        let price_diff = if is_long {
            mark_price
                .checked_sub(entry_price)
                .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?
        } else {
            entry_price
                .checked_sub(mark_price)
                .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?
        };
        
        size.checked_mul(price_diff)
            .ok_or_else(|| PositionError::Calculation("Overflow in PnL calculation".to_string()))
    }

    /// Calculate realized PnL when closing a position
    /// Same formula as unrealized, but for exit price
    pub fn calculate_realized_pnl(
        &self,
        is_long: bool,
        size: Decimal,
        exit_price: Decimal,
        entry_price: Decimal,
    ) -> Result<Decimal> {
        self.calculate_unrealized_pnl(is_long, size, exit_price, entry_price)
    }

    /// Apply funding rate payment to position
    /// Funding Payment = Position Size × Funding Rate
    /// Positive funding rate: longs pay shorts
    /// Negative funding rate: shorts pay longs
    pub fn apply_funding_rate(
        &self,
        is_long: bool,
        size: Decimal,
        funding_rate: Decimal,
    ) -> Result<Decimal> {
        let payment = size
            .checked_mul(funding_rate)
            .ok_or_else(|| PositionError::Calculation("Overflow in funding payment".to_string()))?;
        
        // Longs pay when funding rate is positive, receive when negative
        // Shorts receive when funding rate is positive, pay when negative
        if is_long {
            Ok(-payment) // Long pays (negative payment)
        } else {
            Ok(payment)  // Short receives (positive payment)
        }
    }

    /// Update entry price using weighted average
    /// New Entry Price = (Old Size × Old Price + New Size × New Price) / (Old Size + New Size)
    pub fn update_entry_price_average(
        &self,
        old_size: Decimal,
        old_price: Decimal,
        new_size: Decimal,
        new_price: Decimal,
    ) -> Result<Decimal> {
        let old_value = old_size
            .checked_mul(old_price)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?;
        
        let new_value = new_size
            .checked_mul(new_price)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?;
        
        let total_value = old_value
            .checked_add(new_value)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?;
        
        let total_size = old_size
            .checked_add(new_size)
            .ok_or_else(|| PositionError::Calculation("Overflow".to_string()))?;
        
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
    fn test_unrealized_pnl_long() {
        let tracker = PnLTracker::new();
        let pnl = tracker.calculate_unrealized_pnl(
            true,
            dec!(10),
            dec!(51000),
            dec!(50000)
        ).unwrap();
        assert_eq!(pnl, dec!(100000)); // 10 * (51000 - 50000) = 100000
    }

    #[test]
    fn test_unrealized_pnl_short() {
        let tracker = PnLTracker::new();
        let pnl = tracker.calculate_unrealized_pnl(
            false,
            dec!(10),
            dec!(49000),
            dec!(50000)
        ).unwrap();
        assert_eq!(pnl, dec!(100000)); // 10 * (50000 - 49000) = 100000
    }

    #[test]
    fn test_funding_rate_long() {
        let tracker = PnLTracker::new();
        let payment = tracker.apply_funding_rate(
            true,
            dec!(10),
            dec!(0.0001) // 0.01% funding rate
        ).unwrap();
        assert_eq!(payment, dec!(-0.001)); // Long pays, so negative
    }

    #[test]
    fn test_entry_price_average() {
        let tracker = PnLTracker::new();
        let avg = tracker.update_entry_price_average(
            dec!(10),
            dec!(50000),
            dec!(5),
            dec!(51000)
        ).unwrap();
        // (10*50000 + 5*51000) / (10+5) = 50333.33...
        assert!(avg > dec!(50300) && avg < dec!(50400));
    }
}

