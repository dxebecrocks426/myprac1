use chrono::{DateTime, Utc};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Pool, Postgres, Row};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Vault {
    pub id: Uuid,
    pub owner: String,
    pub vault_pubkey: String,
    pub token_account: String,
    pub total_balance: i64,
    pub locked_balance: i64,
    pub available_balance: i64,
    pub total_deposited: i64,
    pub total_withdrawn: i64,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct VaultTransaction {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub transaction_type: String,
    pub amount: i64,
    pub on_chain_signature: Option<String>,
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct BalanceSnapshot {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub total_balance: i64,
    pub locked_balance: i64,
    pub available_balance: i64,
    pub snapshot_time: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ReconciliationLog {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub on_chain_balance: i64,
    pub off_chain_balance: i64,
    pub discrepancy: i64,
    pub resolved: bool,
    pub timestamp: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AuditTrail {
    pub id: Uuid,
    pub vault_id: Option<Uuid>,
    pub action_type: String,
    pub actor: String,
    pub details: Option<JsonValue>,
    pub timestamp: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
            "postgresql://postgres:postgres@localhost/godark_vault".to_string()
        });

        let pool = PgPool::connect(&database_url).await?;

        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn create_vault(&self, vault: &Vault) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO vaults (id, owner, vault_pubkey, token_account, total_balance, locked_balance, 
                              available_balance, total_deposited, total_withdrawn, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(&vault.id)
        .bind(&vault.owner)
        .bind(&vault.vault_pubkey)
        .bind(&vault.token_account)
        .bind(&vault.total_balance)
        .bind(&vault.locked_balance)
        .bind(&vault.available_balance)
        .bind(&vault.total_deposited)
        .bind(&vault.total_withdrawn)
        .bind(&vault.status)
        .bind(&vault.created_at)
        .bind(&vault.updated_at)
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_vault_by_owner(&self, owner: &str) -> sqlx::Result<Option<Vault>> {
        let row = sqlx::query(
            r#"
            SELECT id, owner, vault_pubkey, token_account, total_balance, locked_balance,
                   available_balance, total_deposited, total_withdrawn, status, created_at, updated_at
            FROM vaults WHERE owner = $1
            "#,
        )
        .bind(owner)
        .fetch_optional(&*self.pool)
        .await?;

        if let Some(row) = row {
            Ok(Some(Vault {
                id: row.get("id"),
                owner: row.get("owner"),
                vault_pubkey: row.get("vault_pubkey"),
                token_account: row.get("token_account"),
                total_balance: row.get("total_balance"),
                locked_balance: row.get("locked_balance"),
                available_balance: row.get("available_balance"),
                total_deposited: row.get("total_deposited"),
                total_withdrawn: row.get("total_withdrawn"),
                status: row.get("status"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn update_vault_balance(
        &self,
        vault_id: Uuid,
        total_balance: i64,
        locked_balance: i64,
        available_balance: i64,
    ) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            UPDATE vaults
            SET total_balance = $1, locked_balance = $2, available_balance = $3, updated_at = NOW()
            WHERE id = $4
            "#,
        )
        .bind(total_balance)
        .bind(locked_balance)
        .bind(available_balance)
        .bind(vault_id)
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn save_transaction(&self, tx: &VaultTransaction) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO vault_transactions (id, vault_id, transaction_type, amount, on_chain_signature, status, timestamp, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(&tx.id)
        .bind(&tx.vault_id)
        .bind(&tx.transaction_type)
        .bind(&tx.amount)
        .bind(&tx.on_chain_signature)
        .bind(&tx.status)
        .bind(&tx.timestamp)
        .bind(&tx.created_at)
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_transactions(
        &self,
        vault_id: Uuid,
        limit: Option<i64>,
        offset: Option<i64>,
        tx_type: Option<&str>,
    ) -> sqlx::Result<Vec<VaultTransaction>> {
        let mut query = String::from(
            "SELECT id, vault_id, transaction_type, amount, on_chain_signature, status, timestamp, created_at
            FROM vault_transactions WHERE vault_id = $1"
        );

        let mut param_idx = 2;
        if tx_type.is_some() {
            query.push_str(&format!(" AND transaction_type = ${}", param_idx));
            param_idx += 1;
        }
        query.push_str(" ORDER BY timestamp DESC");
        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }
        if let Some(o) = offset {
            query.push_str(&format!(" OFFSET {}", o));
        }

        let mut q = sqlx::query(&query).bind(vault_id);
        if let Some(t) = tx_type {
            q = q.bind(t);
        }

        let rows = q.fetch_all(&*self.pool).await?;

        Ok(rows
            .into_iter()
            .map(|row| VaultTransaction {
                id: row.get("id"),
                vault_id: row.get("vault_id"),
                transaction_type: row.get("transaction_type"),
                amount: row.get("amount"),
                on_chain_signature: row.get("on_chain_signature"),
                status: row.get("status"),
                timestamp: row.get("timestamp"),
                created_at: row.get("created_at"),
            })
            .collect())
    }

    pub async fn save_balance_snapshot(&self, snapshot: &BalanceSnapshot) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO balance_snapshots (id, vault_id, total_balance, locked_balance, available_balance, snapshot_time, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(&snapshot.id)
        .bind(&snapshot.vault_id)
        .bind(&snapshot.total_balance)
        .bind(&snapshot.locked_balance)
        .bind(&snapshot.available_balance)
        .bind(&snapshot.snapshot_time)
        .bind(&snapshot.created_at)
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_balance_snapshots(
        &self,
        vault_id: Uuid,
        start_time: Option<DateTime<Utc>>,
        end_time: Option<DateTime<Utc>>,
    ) -> sqlx::Result<Vec<BalanceSnapshot>> {
        let mut query = String::from(
            "SELECT id, vault_id, total_balance, locked_balance, available_balance, snapshot_time, created_at
            FROM balance_snapshots WHERE vault_id = $1"
        );

        let mut param_idx = 2;
        if start_time.is_some() {
            query.push_str(&format!(" AND snapshot_time >= ${}", param_idx));
            param_idx += 1;
        }
        if end_time.is_some() {
            query.push_str(&format!(" AND snapshot_time <= ${}", param_idx));
            param_idx += 1;
        }
        query.push_str(" ORDER BY snapshot_time DESC");

        let mut q = sqlx::query(&query).bind(vault_id);
        if let Some(s) = start_time {
            q = q.bind(s);
        }
        if let Some(e) = end_time {
            q = q.bind(e);
        }

        let rows = q.fetch_all(&*self.pool).await?;

        Ok(rows
            .into_iter()
            .map(|row| BalanceSnapshot {
                id: row.get("id"),
                vault_id: row.get("vault_id"),
                total_balance: row.get("total_balance"),
                locked_balance: row.get("locked_balance"),
                available_balance: row.get("available_balance"),
                snapshot_time: row.get("snapshot_time"),
                created_at: row.get("created_at"),
            })
            .collect())
    }

    pub async fn save_reconciliation_log(&self, log: &ReconciliationLog) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO reconciliation_logs (id, vault_id, on_chain_balance, off_chain_balance, discrepancy, resolved, timestamp, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(&log.id)
        .bind(&log.vault_id)
        .bind(&log.on_chain_balance)
        .bind(&log.off_chain_balance)
        .bind(&log.discrepancy)
        .bind(&log.resolved)
        .bind(&log.timestamp)
        .bind(&log.created_at)
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn save_audit_trail(&self, audit: &AuditTrail) -> sqlx::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO audit_trail (id, vault_id, action_type, actor, details, timestamp, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(&audit.id)
        .bind(&audit.vault_id)
        .bind(&audit.action_type)
        .bind(&audit.actor)
        .bind(&audit.details)
        .bind(&audit.timestamp)
        .bind(&audit.created_at)
        .execute(&*self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_tvl(&self) -> sqlx::Result<i64> {
        let row = sqlx::query(
            "SELECT COALESCE(SUM(total_balance), 0) as tvl FROM vaults WHERE status = 'active'",
        )
        .fetch_one(&*self.pool)
        .await?;
        Ok(row.get("tvl"))
    }

    pub async fn get_vault_count(&self) -> sqlx::Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM vaults WHERE status = 'active'")
            .fetch_one(&*self.pool)
            .await?;
        Ok(row.get("count"))
    }
}
