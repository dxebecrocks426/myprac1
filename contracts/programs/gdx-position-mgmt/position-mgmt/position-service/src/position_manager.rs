use std::sync::Arc;
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::database::{Database, Position};
use crate::margin_calculator::MarginCalculator;
use crate::pnl_tracker::PnLTracker;
use crate::error::{Result, PositionError};

pub struct PositionManager {
    db: Arc<Database>,
    margin_calc: Arc<MarginCalculator>,
    pnl_tracker: Arc<PnLTracker>,
}

impl PositionManager {
    pub fn new(
        db: Arc<Database>,
        margin_calc: Arc<MarginCalculator>,
        pnl_tracker: Arc<PnLTracker>,
    ) -> Arc<Self> {
        Arc::new(Self {
            db,
            margin_calc,
            pnl_tracker,
        })
    }

    /// Open a new position
    pub async fn open_position(
        &self,
        user_id: &str,
        symbol: &str,
        side: &str,
        size: Decimal,
        leverage: u16,
        entry_price: Decimal,
    ) -> Result<Position> {
        // Validate leverage tier
        let size_u64 = size.to_string().parse::<u64>().unwrap_or(0);
        let tier = self.margin_calc.get_leverage_tier(leverage, size_u64)?;
        
        // Calculate required margin
        let initial_margin = self.margin_calc.calculate_initial_margin(size.clone(), entry_price.clone(), leverage)?;
        
        // Calculate liquidation price
        let liquidation_price = if side == "LONG" {
            self.margin_calc.calculate_liquidation_price_long(
                entry_price.clone(),
                leverage,
                tier.maintenance_margin_rate,
            )?
        } else {
            self.margin_calc.calculate_liquidation_price_short(
                entry_price.clone(),
                leverage,
                tier.maintenance_margin_rate,
            )?
        };

        let position = Position {
            id: Uuid::new_v4(),
            owner: user_id.to_string(),
            symbol: symbol.to_string(),
            side: side.to_string(),
            size,
            entry_price,
            margin: initial_margin,
            leverage: leverage as i32,
            unrealized_pnl: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
            funding_accrued: Decimal::ZERO,
            liquidation_price,
            status: "OPEN".to_string(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        // Save to database
        self.db.save_position(&position).await
            .map_err(|e| PositionError::Database(e))?;

        Ok(position)
    }

    /// Modify an existing position
    pub async fn modify_position(
        &self,
        position_id: Uuid,
        modification_type: &str,
        size_delta: Option<Decimal>,
        margin_delta: Option<Decimal>,
        new_price: Option<Decimal>,
    ) -> Result<Position> {
        let mut position = self.db.get_position(position_id).await
            .map_err(|e| PositionError::Database(e))?
            .ok_or_else(|| PositionError::InvalidPosition("Position not found".to_string()))?;

        match modification_type {
            "INCREASE" => {
                let delta = size_delta.ok_or_else(|| PositionError::InvalidPosition("Size delta required".to_string()))?;
                let price = new_price.ok_or_else(|| PositionError::InvalidPosition("Price required".to_string()))?;
                
                // Update entry price (weighted average)
                position.entry_price = self.pnl_tracker.update_entry_price_average(
                    position.size.clone(),
                    position.entry_price.clone(),
                    delta.clone(),
                    price.clone(),
                )?;
                
                // Calculate additional margin
                let additional_margin = self.margin_calc.calculate_initial_margin(
                    delta.clone(),
                    price.clone(),
                    position.leverage as u16,
                )?;
                
                position.size += delta;
                position.margin += additional_margin;
            }
            "DECREASE" => {
                let delta = size_delta.ok_or_else(|| PositionError::InvalidPosition("Size delta required".to_string()))?;
                let price = new_price.ok_or_else(|| PositionError::InvalidPosition("Price required".to_string()))?;
                
                if delta > position.size {
                    return Err(PositionError::InvalidPosition("Size delta exceeds position size".to_string()));
                }
                
                // Calculate realized PnL
                let pnl = self.pnl_tracker.calculate_realized_pnl(
                    position.side == "LONG",
                    delta.clone(),
                    price.clone(),
                    position.entry_price.clone(),
                )?;
                
                // Return margin proportionally
                let margin_returned = position.margin.clone() * (delta.clone() / position.size.clone());
                
                position.size -= delta;
                position.margin -= margin_returned;
                position.realized_pnl += pnl;
            }
            "ADD_MARGIN" => {
                let delta = margin_delta.ok_or_else(|| PositionError::InvalidPosition("Margin delta required".to_string()))?;
                position.margin += delta;
            }
            "REMOVE_MARGIN" => {
                let delta = margin_delta.ok_or_else(|| PositionError::InvalidPosition("Margin delta required".to_string()))?;
                if delta > position.margin {
                    return Err(PositionError::InvalidPosition("Margin delta exceeds position margin".to_string()));
                }
                position.margin -= delta;
            }
            _ => return Err(PositionError::InvalidPosition("Invalid modification type".to_string())),
        }

        // Recalculate liquidation price
        let size_u64 = position.size.to_string().parse::<u64>().unwrap_or(0);
        let tier = self.margin_calc.get_leverage_tier(position.leverage as u16, size_u64)?;
        position.liquidation_price = if position.side == "LONG" {
            self.margin_calc.calculate_liquidation_price_long(
                position.entry_price.clone(),
                position.leverage as u16,
                tier.maintenance_margin_rate,
            )?
        } else {
            self.margin_calc.calculate_liquidation_price_short(
                position.entry_price.clone(),
                position.leverage as u16,
                tier.maintenance_margin_rate,
            )?
        };

        position.updated_at = chrono::Utc::now();
        
        // Save to database
        self.db.save_position(&position).await
            .map_err(|e| PositionError::Database(e))?;

        Ok(position)
    }

    /// Close a position
    pub async fn close_position(
        &self,
        position_id: Uuid,
        exit_price: Decimal,
    ) -> Result<Decimal> {
        let mut position = self.db.get_position(position_id).await
            .map_err(|e| PositionError::Database(e))?
            .ok_or_else(|| PositionError::InvalidPosition("Position not found".to_string()))?;

        // Calculate final realized PnL
        let realized_pnl = self.pnl_tracker.calculate_realized_pnl(
            position.side == "LONG",
            position.size.clone(),
            exit_price.clone(),
            position.entry_price.clone(),
        )?;

        // Apply funding accrued
        let final_pnl = realized_pnl + position.funding_accrued.clone();

        // Update position
        position.realized_pnl = final_pnl.clone();
        position.size = Decimal::ZERO;
        position.status = "CLOSED".to_string();
        position.updated_at = chrono::Utc::now();

        // Save to database
        self.db.save_position(&position).await
            .map_err(|e| PositionError::Database(e))?;

        Ok(final_pnl)
    }

    /// Get position by ID
    pub async fn get_position(&self, position_id: Uuid) -> Result<Position> {
        self.db.get_position(position_id).await
            .map_err(|e| PositionError::Database(e))?
            .ok_or_else(|| PositionError::InvalidPosition("Position not found".to_string()))
    }

    /// Get all positions for a user
    pub async fn get_user_positions(&self, user_id: &str, status: Option<&str>) -> Result<Vec<Position>> {
        self.db.get_user_positions(user_id, status).await
            .map_err(|e| PositionError::Database(e))
    }
}

