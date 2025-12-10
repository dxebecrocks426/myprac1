use std::sync::Arc;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use tracing::{warn, error};
use crate::database::Database;
use crate::error::{Result, LiquidationError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FundHealth {
    Healthy,
    Warning,
    Critical,
    Depleted,
}

pub struct InsuranceFund {
    db: Arc<Database>,
    balance: Arc<tokio::sync::RwLock<u64>>,
    total_contributions: Arc<tokio::sync::RwLock<u64>>,
    total_bad_debt_covered: Arc<tokio::sync::RwLock<u64>>,
}

impl InsuranceFund {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            balance: Arc::new(tokio::sync::RwLock::new(0)),
            total_contributions: Arc::new(tokio::sync::RwLock::new(0)),
            total_bad_debt_covered: Arc::new(tokio::sync::RwLock::new(0)),
        }
    }

    /// Get current fund balance
    pub async fn get_fund_balance(&self) -> Result<u64> {
        let balance = self.balance.read().await;
        Ok(*balance)
    }

    /// Cover bad debt from liquidation
    pub async fn cover_bad_debt(&self, amount: u64) -> Result<()> {
        let mut balance = self.balance.write().await;
        
        if *balance < amount {
            return Err(LiquidationError::InsufficientInsuranceFund(
                format!("Fund balance {} insufficient for bad debt {}", balance, amount)
            ));
        }

        let balance_before = *balance;
        *balance = balance
            .checked_sub(amount)
            .ok_or_else(|| LiquidationError::Calculation("Underflow".to_string()))?;
        
        let mut total_bad_debt = self.total_bad_debt_covered.write().await;
        *total_bad_debt = total_bad_debt
            .checked_add(amount)
            .ok_or_else(|| LiquidationError::Calculation("Overflow".to_string()))?;

        // Save transaction to database
        // TODO: Implement database save

        warn!("Covered bad debt: {} (balance: {} -> {})", amount, balance_before, balance);
        Ok(())
    }

    /// Check fund health status
    pub async fn check_fund_health(&self) -> FundHealth {
        let balance = self.balance.read().await;
        let total_contributions = self.total_contributions.read().await;
        
        if *total_contributions == 0 {
            return FundHealth::Healthy;
        }

        let utilization_ratio = Decimal::from(*self.total_bad_debt_covered.read().await)
            / Decimal::from(*total_contributions);

        if *balance < 1000 { // Minimum threshold
            FundHealth::Depleted
        } else if utilization_ratio > dec!(0.8) {
            FundHealth::Critical
        } else if utilization_ratio > dec!(0.5) {
            FundHealth::Warning
        } else {
            FundHealth::Healthy
        }
    }

    /// Calculate utilization ratio
    pub async fn calculate_utilization_ratio(&self) -> Decimal {
        let total_contributions = self.total_contributions.read().await;
        let total_bad_debt = self.total_bad_debt_covered.read().await;
        
        if *total_contributions == 0 {
            return Decimal::ZERO;
        }

        Decimal::from(*total_bad_debt) / Decimal::from(*total_contributions)
    }

    /// Deposit to insurance fund
    pub async fn deposit_to_fund(&self, amount: u64) -> Result<()> {
        let mut balance = self.balance.write().await;
        let mut contributions = self.total_contributions.write().await;
        
        *balance = balance
            .checked_add(amount)
            .ok_or_else(|| LiquidationError::Calculation("Overflow".to_string()))?;
        
        *contributions = contributions
            .checked_add(amount)
            .ok_or_else(|| LiquidationError::Calculation("Overflow".to_string()))?;

        // Save transaction to database
        // TODO: Implement database save

        Ok(())
    }

    /// Update balance from on-chain state
    pub async fn sync_balance(&self, on_chain_balance: u64) {
        let mut balance = self.balance.write().await;
        *balance = on_chain_balance;
    }
}

