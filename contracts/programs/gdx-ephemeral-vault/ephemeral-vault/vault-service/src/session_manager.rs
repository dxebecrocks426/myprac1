use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{info, warn};
use uuid::Uuid;
use chrono::{Utc, TimeDelta};
use solana_sdk::signature::Keypair;
use solana_sdk::pubkey::Pubkey;
use crate::database::Database;
use crate::key_manager::KeyManager;
use crate::error::{Result, VaultServiceError};

#[derive(Debug, Clone)]
pub struct Session {
    pub id: Uuid,
    pub parent_wallet: String,
    pub ephemeral_wallet: String,
    pub vault_pda: String,
    pub session_start: chrono::DateTime<Utc>,
    pub session_expiry: chrono::DateTime<Utc>,
    pub is_active: bool,
}

pub struct SessionManager {
    db: Arc<Database>,
    key_manager: Arc<KeyManager>,
    check_interval_ms: u64,
}

impl SessionManager {
    pub fn new(db: Arc<Database>, key_manager: Arc<KeyManager>) -> Self {
        Self {
            db,
            key_manager,
            check_interval_ms: 10000, // 10 seconds
        }
    }

    /// Create new ephemeral session
    pub async fn create_session(
        &self,
        parent_wallet: &str,
        session_duration_seconds: i64,
    ) -> Result<Session> {
        // Generate ephemeral keypair
        let ephemeral_keypair = self.key_manager.generate_ephemeral_keypair();
        let ephemeral_wallet = ephemeral_keypair.pubkey().to_string();

        // Derive vault PDA (would be done on-chain)
        let vault_pda = format!("vault_{}", parent_wallet); // Simplified

        let session_start = Utc::now();
        let session_expiry = session_start + TimeDelta::try_seconds(session_duration_seconds)
            .ok_or_else(|| VaultServiceError::Session("Invalid session duration".to_string()))?;

        let session = Session {
            id: Uuid::new_v4(),
            parent_wallet: parent_wallet.to_string(),
            ephemeral_wallet,
            vault_pda,
            session_start,
            session_expiry,
            is_active: true,
        };

        // Encrypt and store keypair
        let encrypted_keypair = self.key_manager.encrypt_keypair(&ephemeral_keypair, b"parent_sig")?;
        self.key_manager.store_keypair(session.id, encrypted_keypair, &self.db).await?;

        // Save session to database
        let db_session = crate::database::EphemeralSession {
            id: session.id,
            parent_wallet: session.parent_wallet.clone(),
            ephemeral_wallet: session.ephemeral_wallet.clone(),
            vault_pda: session.vault_pda.clone(),
            session_start: session.session_start,
            session_expiry: session.session_expiry,
            is_active: session.is_active,
            total_deposited_sol: rust_decimal::Decimal::ZERO,
            total_spent_sol: rust_decimal::Decimal::ZERO,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        self.db.create_session(&db_session).await
            .map_err(|e| VaultServiceError::Database(e))?;

        info!("Created ephemeral session: {} for parent: {}", session.id, parent_wallet);
        Ok(session)
    }

    /// Get active session for parent wallet
    pub async fn get_active_session(&self, parent_wallet: &str) -> Result<Option<Session>> {
        let db_session = self.db.get_active_session(parent_wallet).await
            .map_err(|e| VaultServiceError::Database(e))?;

        if let Some(db_sess) = db_session {
            Ok(Some(Session {
                id: db_sess.id,
                parent_wallet: db_sess.parent_wallet,
                ephemeral_wallet: db_sess.ephemeral_wallet,
                vault_pda: db_sess.vault_pda,
                session_start: db_sess.session_start,
                session_expiry: db_sess.session_expiry,
                is_active: db_sess.is_active,
            }))
        } else {
            Ok(None)
        }
    }

    /// Extend session duration
    pub async fn extend_session(&self, session_id: Uuid, additional_duration_seconds: i64) -> Result<()> {
        let session = self.db.get_session(session_id).await
            .map_err(|e| VaultServiceError::Database(e))?
            .ok_or_else(|| VaultServiceError::VaultNotFound)?;

        let new_expiry = session.session_expiry + TimeDelta::try_seconds(additional_duration_seconds)
            .ok_or_else(|| VaultServiceError::Session("Invalid duration".to_string()))?;

        // Update session expiry in database
        // TODO: Implement update_expiry method in database
        info!("Extended session {} by {} seconds", session_id, additional_duration_seconds);
        Ok(())
    }

    /// Terminate session
    pub async fn terminate_session(&self, session_id: Uuid) -> Result<()> {
        self.db.update_session(session_id, Some(false), None, None).await
            .map_err(|e| VaultServiceError::Database(e))?;

        // Delete keypair
        self.key_manager.delete_keypair(session_id, &self.db).await?;

        info!("Terminated session: {}", session_id);
        Ok(())
    }

    /// Cleanup expired sessions
    pub async fn cleanup_expired_sessions(&self) -> Result<Vec<Uuid>> {
        let expired = self.db.get_expired_sessions().await
            .map_err(|e| VaultServiceError::Database(e))?;

        let mut cleaned = Vec::new();
        for session in expired {
            // Mark as inactive
            self.db.update_session(session.id, Some(false), None, None).await
                .map_err(|e| VaultServiceError::Database(e))?;

            // Delete keypair
            self.key_manager.delete_keypair(session.id, &self.db).await?;

            cleaned.push(session.id);
            info!("Cleaned up expired session: {}", session.id);
        }

        Ok(cleaned)
    }

    /// Start cleanup monitoring loop
    pub async fn start(&self) {
        let mut timer = interval(Duration::from_millis(self.check_interval_ms));
        
        loop {
            timer.tick().await;
            
            match self.cleanup_expired_sessions().await {
                Ok(cleaned) => {
                    if !cleaned.is_empty() {
                        info!("Cleaned up {} expired sessions", cleaned.len());
                    }
                }
                Err(e) => {
                    warn!("Error cleaning up expired sessions: {:?}", e);
                }
            }
        }
    }
}

