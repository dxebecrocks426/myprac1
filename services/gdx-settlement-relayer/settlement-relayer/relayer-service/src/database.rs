use sqlx::{SqlitePool, Pool, Sqlite};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Trade {
    pub id: String,
    pub user_id: String,
    pub symbol: String,
    pub side: String, // "LONG" | "SHORT"
    pub quantity: f64,
    pub price: f64,
    pub timestamp: i64,
    pub status: String, // "PENDING" | "SETTLED" | "FAILED"
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct SettlementBatch {
    pub id: Uuid,
    pub batch_id: String,
    pub merkle_root: String,
    pub trade_count: i32,
    pub status: String, // "PENDING" | "CONFIRMED" | "FAILED"
    pub tx_signature: Option<String>,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
}

pub struct Database {
    pool: Arc<Pool<Sqlite>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        // Load .env file if present
        dotenv::dotenv().ok();
        
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite:./relayer.db".to_string());
        
        // Create database file if it doesn't exist
        if database_url.starts_with("sqlite:") {
            let db_path = database_url.strip_prefix("sqlite:").unwrap();
            if !db_path.is_empty() && db_path != ":memory:" {
                // Ensure parent directory exists
                if let Some(parent) = std::path::Path::new(db_path).parent() {
                    std::fs::create_dir_all(parent).ok();
                }
                // Create empty database file if it doesn't exist (SQLite needs this)
                if !std::path::Path::new(db_path).exists() {
                    // Touch the file to ensure it exists
                    std::fs::File::create(db_path).ok();
                }
            }
        }
        
        let pool = SqlitePool::connect(&database_url).await?;
        
        // Create tables manually for SQLite (migrations can be run separately via sqlx CLI if needed)
        // This ensures the database is always initialized
        sqlx::query(
                    r#"
                    CREATE TABLE IF NOT EXISTS pending_trades (
                        id TEXT PRIMARY KEY,
                        user_id TEXT NOT NULL,
                        symbol TEXT NOT NULL,
                        side TEXT NOT NULL CHECK (side IN ('LONG', 'SHORT')),
                        quantity REAL NOT NULL,
                        price REAL NOT NULL,
                        timestamp INTEGER NOT NULL,
                        status TEXT NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'SETTLED', 'FAILED')),
                        created_at TEXT NOT NULL DEFAULT (datetime('now'))
                    )
                    "#,
                )
                .execute(&pool)
                .await?;
                
                sqlx::query(
                    r#"
                    CREATE TABLE IF NOT EXISTS settlement_batches (
                        id TEXT PRIMARY KEY,
                        batch_id TEXT UNIQUE NOT NULL,
                        merkle_root TEXT NOT NULL,
                        trade_count INTEGER NOT NULL,
                        status TEXT NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'CONFIRMED', 'FAILED')),
                        tx_signature TEXT,
                        created_at TEXT NOT NULL DEFAULT (datetime('now')),
                        confirmed_at TEXT
                    )
                    "#,
                )
                .execute(&pool)
                .await?;
                
                sqlx::query(
                    r#"
                    CREATE TABLE IF NOT EXISTS settlement_history (
                        id TEXT PRIMARY KEY,
                        batch_id TEXT NOT NULL,
                        tx_signature TEXT UNIQUE NOT NULL,
                        status TEXT NOT NULL,
                        confirmation_time_ms INTEGER,
                        created_at TEXT NOT NULL DEFAULT (datetime('now')),
                        FOREIGN KEY (batch_id) REFERENCES settlement_batches(batch_id)
                    )
                    "#,
                )
                .execute(&pool)
                .await?;
                
                sqlx::query(
                    r#"
                    CREATE TABLE IF NOT EXISTS failed_settlements (
                        id TEXT PRIMARY KEY,
                        batch_id TEXT NOT NULL,
                        error_message TEXT,
                        retry_count INTEGER NOT NULL DEFAULT 0,
                        last_retry_at TEXT,
                        created_at TEXT NOT NULL DEFAULT (datetime('now'))
                    )
                    "#,
                )
                .execute(&pool)
                .await?;
                
        // Create indexes
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_user_symbol ON pending_trades(user_id, symbol)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_status ON pending_trades(status)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_timestamp ON pending_trades(timestamp)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_batch_status ON settlement_batches(status)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_batch_created_at ON settlement_batches(created_at)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_history_batch_id ON settlement_history(batch_id)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_history_tx_signature ON settlement_history(tx_signature)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_failed_retry_count ON failed_settlements(retry_count)").execute(&pool).await?;
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_failed_last_retry ON failed_settlements(last_retry_at)").execute(&pool).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn save_pending_trade(&self, trade: &Trade) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT OR IGNORE INTO pending_trades (id, user_id, symbol, side, quantity, price, timestamp, status, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
        )
        .bind(&trade.id)
        .bind(&trade.user_id)
        .bind(&trade.symbol)
        .bind(&trade.side)
        .bind(trade.quantity)
        .bind(trade.price)
        .bind(trade.timestamp)
        .bind(&trade.status)
        .bind(trade.created_at.to_rfc3339())
        .execute(self.pool.as_ref())
        .await?;
        
        Ok(())
    }

    pub async fn mark_trade_settled(&self, trade_id: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE pending_trades SET status = 'SETTLED' WHERE id = ?1")
            .bind(trade_id)
            .execute(self.pool.as_ref())
            .await?;
        
        Ok(())
    }

    pub async fn save_settlement_batch(&self, batch: &SettlementBatch) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO settlement_batches (id, batch_id, merkle_root, trade_count, status, tx_signature, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
        )
        .bind(batch.id.to_string())
        .bind(&batch.batch_id)
        .bind(&batch.merkle_root)
        .bind(batch.trade_count)
        .bind(&batch.status)
        .bind(batch.tx_signature.as_ref())
        .bind(batch.created_at.to_rfc3339())
        .execute(self.pool.as_ref())
        .await?;
        
        Ok(())
    }

    pub async fn update_batch_status(
        &self,
        batch_id: &str,
        status: &str,
        tx_signature: Option<&str>,
    ) -> sqlx::Result<()> {
        // SQLite doesn't support CASE in UPDATE SET, so we need to handle it differently
        if status == "CONFIRMED" {
            sqlx::query(
                r#"
                UPDATE settlement_batches
                SET status = ?1, tx_signature = ?2, confirmed_at = datetime('now')
                WHERE batch_id = ?3
                "#,
            )
            .bind(status)
            .bind(tx_signature)
            .bind(batch_id)
            .execute(self.pool.as_ref())
            .await?;
        } else {
            sqlx::query(
                r#"
                UPDATE settlement_batches
                SET status = ?1, tx_signature = ?2
                WHERE batch_id = ?3
                "#,
            )
            .bind(status)
            .bind(tx_signature)
            .bind(batch_id)
            .execute(self.pool.as_ref())
            .await?;
        }
        
        Ok(())
    }

    pub async fn get_total_settled_trades(&self) -> sqlx::Result<u64> {
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM pending_trades WHERE status = 'SETTLED'"
        )
        .fetch_one(self.pool.as_ref())
        .await?;
        
        Ok(result.0 as u64)
    }

    pub async fn get_total_batches(&self) -> sqlx::Result<u64> {
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM settlement_batches"
        )
        .fetch_one(self.pool.as_ref())
        .await?;
        
        Ok(result.0 as u64)
    }

    pub async fn get_confirmed_batches(&self) -> sqlx::Result<u64> {
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM settlement_batches WHERE status = 'CONFIRMED'"
        )
        .fetch_one(self.pool.as_ref())
        .await?;
        
        Ok(result.0 as u64)
    }

    pub async fn get_failed_batches(&self) -> sqlx::Result<u32> {
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM settlement_batches WHERE status = 'FAILED'"
        )
        .fetch_one(self.pool.as_ref())
        .await?;
        
        Ok(result.0 as u32)
    }

    pub async fn get_pending_batches(&self) -> sqlx::Result<u32> {
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM settlement_batches WHERE status = 'PENDING'"
        )
        .fetch_one(self.pool.as_ref())
        .await?;
        
        Ok(result.0 as u32)
    }

    pub async fn get_avg_confirmation_time_ms(&self) -> sqlx::Result<Option<u64>> {
        let result: Option<(Option<f64>,)> = sqlx::query_as(
            "SELECT AVG(confirmation_time_ms) FROM settlement_history WHERE status = 'CONFIRMED' AND confirmation_time_ms IS NOT NULL"
        )
        .fetch_optional(self.pool.as_ref())
        .await?;
        
        match result {
            Some((Some(avg),)) => Ok(Some(avg as u64)),
            _ => Ok(None),
        }
    }

    pub async fn get_recent_trades_count(&self, seconds: i64) -> sqlx::Result<u64> {
        // SQLite datetime function with negative seconds
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM pending_trades WHERE created_at >= datetime('now', ?1 || ' seconds')"
        )
        .bind(format!("-{}", seconds))
        .fetch_one(self.pool.as_ref())
        .await?;
        
        Ok(result.0 as u64)
    }
}

