use sqlx::{PgPool, Pool, Postgres};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use std::sync::Arc;
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct EphemeralSession {
    pub id: Uuid,
    pub parent_wallet: String,
    pub ephemeral_wallet: String,
    pub vault_pda: String,
    pub session_start: DateTime<Utc>,
    pub session_expiry: DateTime<Utc>,
    pub is_active: bool,
    pub total_deposited_sol: Decimal,
    pub total_spent_sol: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct VaultDelegation {
    pub id: Uuid,
    pub session_id: Uuid,
    pub vault_pda: String,
    pub delegate_wallet: String,
    pub approved_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub max_amount: Decimal,
    pub used_amount: Decimal,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct VaultTransaction {
    pub id: Uuid,
    pub session_id: Uuid,
    pub transaction_type: String,
    pub amount: Decimal,
    pub solana_tx_signature: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

pub struct Database {
    pool: Arc<Pool<Postgres>>,
}

impl Database {
    pub async fn new() -> anyhow::Result<Arc<Self>> {
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/godark_vaults".to_string());
        
        let pool = PgPool::connect(&database_url).await?;
        
        Ok(Arc::new(Self {
            pool: Arc::new(pool),
        }))
    }

    pub async fn create_session(&self, session: &EphemeralSession) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO ephemeral_sessions (id, parent_wallet, ephemeral_wallet, vault_pda,
                session_start, session_expiry, is_active, total_deposited_sol, total_spent_sol, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            session.id,
            session.parent_wallet,
            session.ephemeral_wallet,
            session.vault_pda,
            session.session_start,
            session.session_expiry,
            session.is_active,
            session.total_deposited_sol,
            session.total_spent_sol,
            session.created_at,
            session.updated_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_session(&self, session_id: Uuid) -> sqlx::Result<Option<EphemeralSession>> {
        let row = sqlx::query(
            r#"
            SELECT id, parent_wallet, ephemeral_wallet, vault_pda, session_start, session_expiry,
                is_active, total_deposited_sol, total_spent_sol, created_at, updated_at
            FROM ephemeral_sessions
            WHERE id = $1
            "#
        )
        .bind(session_id)
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(EphemeralSession {
                id: row.get(0),
                parent_wallet: row.get(1),
                ephemeral_wallet: row.get(2),
                vault_pda: row.get(3),
                session_start: row.get(4),
                session_expiry: row.get(5),
                is_active: row.get(6),
                total_deposited_sol: row.get(7),
                total_spent_sol: row.get(8),
                created_at: row.get(9),
                updated_at: row.get(10),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_active_session(&self, parent_wallet: &str) -> sqlx::Result<Option<EphemeralSession>> {
        let row = sqlx::query(
            r#"
            SELECT id, parent_wallet, ephemeral_wallet, vault_pda, session_start, session_expiry,
                is_active, total_deposited_sol, total_spent_sol, created_at, updated_at
            FROM ephemeral_sessions
            WHERE parent_wallet = $1 AND is_active = true AND session_expiry > NOW()
            ORDER BY created_at DESC
            LIMIT 1
            "#
        )
        .bind(parent_wallet)
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(EphemeralSession {
                id: row.get(0),
                parent_wallet: row.get(1),
                ephemeral_wallet: row.get(2),
                vault_pda: row.get(3),
                session_start: row.get(4),
                session_expiry: row.get(5),
                is_active: row.get(6),
                total_deposited_sol: row.get(7),
                total_spent_sol: row.get(8),
                created_at: row.get(9),
                updated_at: row.get(10),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn get_expired_sessions(&self) -> sqlx::Result<Vec<EphemeralSession>> {
        let rows = sqlx::query(
            r#"
            SELECT id, parent_wallet, ephemeral_wallet, vault_pda, session_start, session_expiry,
                is_active, total_deposited_sol, total_spent_sol, created_at, updated_at
            FROM ephemeral_sessions
            WHERE is_active = true AND session_expiry <= NOW()
            "#
        )
        .fetch_all(&*self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|row| EphemeralSession {
            id: row.get(0),
            parent_wallet: row.get(1),
            ephemeral_wallet: row.get(2),
            vault_pda: row.get(3),
            session_start: row.get(4),
            session_expiry: row.get(5),
            is_active: row.get(6),
            total_deposited_sol: row.get(7),
            total_spent_sol: row.get(8),
            created_at: row.get(9),
            updated_at: row.get(10),
        }).collect())
    }

    pub async fn update_session(&self, session_id: Uuid, is_active: Option<bool>, total_deposited_sol: Option<Decimal>, total_spent_sol: Option<Decimal>) -> sqlx::Result<()> {
        let mut query = String::from("UPDATE ephemeral_sessions SET updated_at = NOW()");
        if is_active.is_some() {
            query.push_str(&format!(", is_active = {}", is_active.unwrap()));
        }
        if total_deposited_sol.is_some() {
            query.push_str(&format!(", total_deposited_sol = {}", total_deposited_sol.unwrap()));
        }
        if total_spent_sol.is_some() {
            query.push_str(&format!(", total_spent_sol = {}", total_spent_sol.unwrap()));
        }
        query.push_str(" WHERE id = $1");
        
        sqlx::query(&query)
            .bind(session_id)
            .execute(&*self.pool)
            .await?;
        
        Ok(())
    }

    pub async fn save_delegation(&self, delegation: &VaultDelegation) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO vault_delegations (id, session_id, vault_pda, delegate_wallet, approved_at,
                revoked_at, max_amount, used_amount, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            delegation.id,
            delegation.session_id,
            delegation.vault_pda,
            delegation.delegate_wallet,
            delegation.approved_at,
            delegation.revoked_at,
            delegation.max_amount,
            delegation.used_amount,
            delegation.status,
            delegation.created_at,
            delegation.updated_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }

    pub async fn get_delegation(&self, session_id: Uuid) -> sqlx::Result<Option<VaultDelegation>> {
        let row = sqlx::query(
            r#"
            SELECT id, session_id, vault_pda, delegate_wallet, approved_at, revoked_at,
                max_amount, used_amount, status, created_at, updated_at
            FROM vault_delegations
            WHERE session_id = $1 AND status = 'ACTIVE'
            ORDER BY approved_at DESC
            LIMIT 1
            "#
        )
        .bind(session_id)
        .fetch_optional(&*self.pool)
        .await?;
        
        if let Some(row) = row {
            Ok(Some(VaultDelegation {
                id: row.get(0),
                session_id: row.get(1),
                vault_pda: row.get(2),
                delegate_wallet: row.get(3),
                approved_at: row.get(4),
                revoked_at: row.get(5),
                max_amount: row.get(6),
                used_amount: row.get(7),
                status: row.get(8),
                created_at: row.get(9),
                updated_at: row.get(10),
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn save_transaction(&self, transaction: &VaultTransaction) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO vault_transactions (id, session_id, transaction_type, amount, solana_tx_signature, status, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            transaction.id,
            transaction.session_id,
            transaction.transaction_type,
            transaction.amount,
            transaction.solana_tx_signature,
            transaction.status,
            transaction.created_at
        )
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }
}

