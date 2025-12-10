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
    pub side: String, // "LONG" | "SHORT"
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
pub struct PositionModification {
    pub id: Uuid,
    pub position_id: Uuid,
    pub modification_type: String,
    pub size_delta: Option<Decimal>,
    pub margin_delta: Option<Decimal>,
    pub price: Option<Decimal>,
    pub tx_signature: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct PnLSnapshot {
    pub id: Uuid,
    pub position_id: Uuid,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
    pub mark_price: Decimal,
    pub margin_ratio: Decimal,
    pub snapshot_time: DateTime<Utc>,
    pub interval_type: String,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/godark_positions".to_string());
        
        let pool = PgPool::connect(&database_url).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn save_position(&self, position: &Position) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO positions (id, owner, symbol, side, size, entry_price, margin, leverage,
                unrealized_pnl, realized_pnl, funding_accrued, liquidation_price, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            ON CONFLICT (id) DO UPDATE SET
                size = EXCLUDED.size,
                margin = EXCLUDED.margin,
                unrealized_pnl = EXCLUDED.unrealized_pnl,
                realized_pnl = EXCLUDED.realized_pnl,
                funding_accrued = EXCLUDED.funding_accrued,
                liquidation_price = EXCLUDED.liquidation_price,
                status = EXCLUDED.status,
                updated_at = EXCLUDED.updated_at
            "#,
            position.id,
            position.owner,
            position.symbol,
            position.side,
            position.size,
            position.entry_price,
            position.margin,
            position.leverage,
            position.unrealized_pnl,
            position.realized_pnl,
            position.funding_accrued,
            position.liquidation_price,
            position.status,
            position.created_at,
            position.updated_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_position(&self, position_id: Uuid) -> sqlx::Result<Option<Position>> {
        let row = sqlx::query(
            r#"
            SELECT id, owner, symbol, side, size, entry_price, margin, leverage,
                unrealized_pnl, realized_pnl, funding_accrued, liquidation_price, status,
                created_at, updated_at
            FROM positions
            WHERE id = $1
            "#,
        )
        .bind(position_id)
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(Position {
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
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_user_positions(&self, user_id: &str, status: Option<&str>) -> sqlx::Result<Vec<Position>> {
        let rows = if let Some(status_filter) = status {
            sqlx::query(
                r#"
                SELECT id, owner, symbol, side, size, entry_price, margin, leverage,
                    unrealized_pnl, realized_pnl, funding_accrued, liquidation_price, status,
                    created_at, updated_at
                FROM positions
                WHERE owner = $1 AND status = $2
                ORDER BY created_at DESC
                "#,
            )
            .bind(user_id)
            .bind(status_filter)
            .fetch_all(&*self.pool)
            .await?
        } else {
            sqlx::query(
                r#"
                SELECT id, owner, symbol, side, size, entry_price, margin, leverage,
                    unrealized_pnl, realized_pnl, funding_accrued, liquidation_price, status,
                    created_at, updated_at
                FROM positions
                WHERE owner = $1
                ORDER BY created_at DESC
                "#,
            )
            .bind(user_id)
            .fetch_all(&*self.pool)
            .await?
        };
        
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

    pub async fn save_modification(&self, modification: &PositionModification) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO position_modifications (id, position_id, modification_type, size_delta, margin_delta, price, tx_signature, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            modification.id,
            modification.position_id,
            modification.modification_type,
            modification.size_delta,
            modification.margin_delta,
            modification.price,
            modification.tx_signature,
            modification.created_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn save_pnl_snapshot(&self, snapshot: &PnLSnapshot) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO pnl_snapshots (id, position_id, unrealized_pnl, realized_pnl, mark_price, margin_ratio, snapshot_time, interval_type)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            snapshot.id,
            snapshot.position_id,
            snapshot.unrealized_pnl,
            snapshot.realized_pnl,
            snapshot.mark_price,
            snapshot.margin_ratio,
            snapshot.snapshot_time,
            snapshot.interval_type
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_pnl_history(&self, position_id: Uuid, interval_type: Option<&str>) -> sqlx::Result<Vec<PnLSnapshot>> {
        let rows = if let Some(interval) = interval_type {
            sqlx::query(
                r#"
                SELECT id, position_id, unrealized_pnl, realized_pnl, mark_price, margin_ratio, snapshot_time, interval_type
                FROM pnl_snapshots
                WHERE position_id = $1 AND interval_type = $2
                ORDER BY snapshot_time DESC
                "#,
            )
            .bind(position_id)
            .bind(interval)
            .fetch_all(&*self.pool)
            .await?
        } else {
            sqlx::query(
                r#"
                SELECT id, position_id, unrealized_pnl, realized_pnl, mark_price, margin_ratio, snapshot_time, interval_type
                FROM pnl_snapshots
                WHERE position_id = $1
                ORDER BY snapshot_time DESC
                "#,
            )
            .bind(position_id)
            .fetch_all(&*self.pool)
            .await?
        };
        
        Ok(rows.into_iter().map(|row| PnLSnapshot {
            id: row.get(0),
            position_id: row.get(1),
            unrealized_pnl: row.get(2),
            realized_pnl: row.get(3),
            mark_price: row.get(4),
            margin_ratio: row.get(5),
            snapshot_time: row.get(6),
            interval_type: row.get(7),
        }).collect())
    }

    pub async fn get_all_open_positions(&self) -> sqlx::Result<Vec<Position>> {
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
}

