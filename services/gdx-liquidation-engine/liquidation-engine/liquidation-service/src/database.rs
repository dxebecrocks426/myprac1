use sqlx::{PgPool, Pool, Postgres};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::sync::Arc;
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct Position {
    pub id: Uuid,
    pub owner: String,
    pub symbol: String,
    pub side: String,
    pub size: Decimal,
    pub entry_price: Decimal,
    pub margin: Decimal,
    pub leverage: i32,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
    pub funding_accrued: Decimal,
    pub liquidation_price: Decimal,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Liquidation {
    pub id: Uuid,
    pub position_id: Uuid,
    pub position_owner: String,
    pub liquidator: String,
    pub symbol: String,
    pub liquidation_type: String,
    pub liquidated_size: Decimal,
    pub liquidation_price: Decimal,
    pub margin_before: Decimal,
    pub margin_after: Decimal,
    pub unrealized_pnl: Decimal,
    pub liquidator_reward: Decimal,
    pub bad_debt: Decimal,
    pub solana_tx_signature: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct QueuedLiquidation {
    pub id: Uuid,
    pub position_id: Uuid,
    pub margin_ratio: Decimal,
    pub priority_score: Decimal,
    pub last_attempt_at: Option<DateTime<Utc>>,
    pub attempt_count: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/godark_liquidations".to_string());
        
        let pool = PgPool::connect(&database_url).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn get_all_open_positions(&self) -> sqlx::Result<Vec<Position>> {
        // In production, this would query the position-management database
        // For now, query from positions table (shared with position-management)
        let rows = sqlx::query(
            r#"
            SELECT id, owner, symbol, side, size, entry_price, margin, leverage,
                unrealized_pnl, realized_pnl, funding_accrued, liquidation_price, status,
                created_at, updated_at
            FROM positions
            WHERE status = 'OPEN'
            ORDER BY updated_at DESC
            "#
        )
        .fetch_all(&*self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|row| Position {
            id: row.get(0),
            owner: row.get(1),
            symbol: row.get(2),
            side: row.get(3),
            size: row.get(4),
            entry_price: row.get(5),
            margin: row.get(6),
            leverage: row.get(7),
            unrealized_pnl: row.get(8),
            realized_pnl: row.get(9),
            funding_accrued: row.get(10),
            liquidation_price: row.get(11),
            status: row.get(12),
            created_at: row.get(13),
            updated_at: row.get(14),
        }).collect())
    }

    pub async fn save_liquidation(&self, liquidation: &Liquidation) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO liquidations (id, position_id, position_owner, liquidator, symbol, liquidation_type,
                liquidated_size, liquidation_price, margin_before, margin_after, unrealized_pnl,
                liquidator_reward, bad_debt, solana_tx_signature, status, created_at, confirmed_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            "#,
            liquidation.id,
            liquidation.position_id,
            liquidation.position_owner,
            liquidation.liquidator,
            liquidation.symbol,
            liquidation.liquidation_type,
            liquidation.liquidated_size,
            liquidation.liquidation_price,
            liquidation.margin_before,
            liquidation.margin_after,
            liquidation.unrealized_pnl,
            liquidation.liquidator_reward,
            liquidation.bad_debt,
            liquidation.solana_tx_signature,
            liquidation.status,
            liquidation.created_at,
            liquidation.confirmed_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_liquidation(&self, liquidation_id: Uuid) -> sqlx::Result<Option<Liquidation>> {
        let row = sqlx::query(
            r#"
            SELECT id, position_id, position_owner, liquidator, symbol, liquidation_type,
                liquidated_size, liquidation_price, margin_before, margin_after, unrealized_pnl,
                liquidator_reward, bad_debt, solana_tx_signature, status, created_at, confirmed_at
            FROM liquidations
            WHERE id = $1
            "#,
        )
        .bind(liquidation_id)
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(Liquidation {
                id: row.get(0),
                position_id: row.get(1),
                position_owner: row.get(2),
                liquidator: row.get(3),
                symbol: row.get(4),
                liquidation_type: row.get(5),
                liquidated_size: row.get(6),
                liquidation_price: row.get(7),
                margin_before: row.get(8),
                margin_after: row.get(9),
                unrealized_pnl: row.get(10),
                liquidator_reward: row.get(11),
                bad_debt: row.get(12),
                solana_tx_signature: row.get(13),
                status: row.get(14),
                created_at: row.get(15),
                confirmed_at: row.get(16),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_liquidations_history(
        &self,
        limit: Option<i64>,
        liquidator: Option<&str>,
        symbol: Option<&str>,
    ) -> sqlx::Result<Vec<Liquidation>> {
        let mut query = String::from(
            "SELECT id, position_id, position_owner, liquidator, symbol, liquidation_type,
                liquidated_size, liquidation_price, margin_before, margin_after, unrealized_pnl,
                liquidator_reward, bad_debt, solana_tx_signature, status, created_at, confirmed_at
            FROM liquidations WHERE 1=1"
        );
        
        let mut bindings = Vec::new();
        if let Some(liq) = liquidator {
            query.push_str(" AND liquidator = $1");
            bindings.push(liq);
        }
        if let Some(sym) = symbol {
            query.push_str(" AND symbol = $2");
            bindings.push(sym);
        }
        query.push_str(" ORDER BY created_at DESC");
        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }
        
        // Simplified - would use proper parameterized query in production
        let rows = sqlx::query(&query)
            .fetch_all(&*self.pool)
            .await?;
        
        Ok(rows.into_iter().map(|row| Liquidation {
            id: row.get(0),
            position_id: row.get(1),
            position_owner: row.get(2),
            liquidator: row.get(3),
            symbol: row.get(4),
            liquidation_type: row.get(5),
            liquidated_size: row.get(6),
            liquidation_price: row.get(7),
            margin_before: row.get(8),
            margin_after: row.get(9),
            unrealized_pnl: row.get(10),
            liquidator_reward: row.get(11),
            bad_debt: row.get(12),
            solana_tx_signature: row.get(13),
            status: row.get(14),
            created_at: row.get(15),
            confirmed_at: row.get(16),
        }).collect())
    }

    pub async fn save_queued_liquidation(
        &self,
        position_id: Uuid,
        margin_ratio: Decimal,
        priority_score: Decimal,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO liquidation_queue (position_id, margin_ratio, priority_score, status, created_at, updated_at)
            VALUES ($1, $2, $3, 'QUEUED', NOW(), NOW())
            ON CONFLICT (position_id) DO UPDATE SET
                margin_ratio = EXCLUDED.margin_ratio,
                priority_score = EXCLUDED.priority_score,
                updated_at = EXCLUDED.updated_at
            "#,
            position_id,
            margin_ratio,
            priority_score
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_next_queued_liquidation(&self) -> sqlx::Result<Option<QueuedLiquidation>> {
        let row = sqlx::query(
            r#"
            SELECT id, position_id, margin_ratio, priority_score, last_attempt_at, attempt_count, status, created_at, updated_at
            FROM liquidation_queue
            WHERE status = 'QUEUED'
            ORDER BY priority_score DESC
            LIMIT 1
            "#,
        )
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(QueuedLiquidation {
                id: row.get(0),
                position_id: row.get(1),
                margin_ratio: row.get(2),
                priority_score: row.get(3),
                last_attempt_at: row.get(4),
                attempt_count: row.get(5),
                status: row.get(6),
                created_at: row.get(7),
                updated_at: row.get(8),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn mark_liquidation_processing(&self, position_id: Uuid) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            UPDATE liquidation_queue
            SET status = 'PROCESSING', last_attempt_at = NOW(), attempt_count = attempt_count + 1, updated_at = NOW()
            WHERE position_id = $1
            "#,
            position_id
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn mark_liquidation_completed(&self, position_id: Uuid) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            UPDATE liquidation_queue
            SET status = 'COMPLETED', updated_at = NOW()
            WHERE position_id = $1
            "#,
            position_id
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn mark_liquidation_failed(&self, position_id: Uuid, error_message: &str) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            UPDATE liquidation_queue
            SET status = 'FAILED', updated_at = NOW()
            WHERE position_id = $1
            "#,
            position_id
        )
        .execute(&*self.pool)
        .await?;
        
        // Also save to failed_liquidations table
        sqlx::query!(
            r#"
            INSERT INTO failed_liquidations (position_id, error_message, error_type, retry_count, created_at)
            VALUES ($1, $2, 'EXECUTION_ERROR', 0, NOW())
            "#,
            position_id,
            error_message
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }
}

