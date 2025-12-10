use std::sync::Arc;
use solana_sdk::{
    transaction::Transaction,
    pubkey::Pubkey,
    signature::Signature,
};
use solana_client::rpc_client::RpcClient;
use uuid::Uuid;
use rust_decimal::Decimal;
use tracing::{info, warn};
use crate::database::Database;
use crate::error::{Result, VaultServiceError};

#[derive(Debug, Clone)]
pub struct DelegationStatus {
    pub is_approved: bool,
    pub max_amount: Decimal,
    pub used_amount: Decimal,
    pub revoked: bool,
}

pub struct DelegationManager {
    rpc_client: Arc<RpcClient>,
    program_id: Pubkey,
}

impl DelegationManager {
    pub fn new(rpc_client: Arc<RpcClient>, program_id: Pubkey) -> Self {
        Self {
            rpc_client,
            program_id,
        }
    }

    /// Build delegation approval transaction
    pub fn build_delegation_tx(
        &self,
        vault: Pubkey,
        delegate: Pubkey,
        max_amount: u64,
    ) -> Result<Transaction> {
        // TODO: Build actual Anchor instruction
        // For now, return placeholder
        Err(VaultServiceError::Delegation("Not implemented".to_string()))
    }

    /// Approve delegation
    pub async fn approve_delegation(
        &self,
        session_id: Uuid,
        max_amount: Decimal,
        db: &Database,
    ) -> Result<Transaction> {
        let session = db.get_session(session_id).await
            .map_err(|e| VaultServiceError::Database(e))?
            .ok_or_else(|| VaultServiceError::VaultNotFound)?;

        let vault_pda: Pubkey = session.vault_pda.parse()
            .map_err(|_| VaultServiceError::Delegation("Invalid vault PDA".to_string()))?;
        let delegate: Pubkey = session.ephemeral_wallet.parse()
            .map_err(|_| VaultServiceError::Delegation("Invalid delegate".to_string()))?;

        let max_amount_u64 = max_amount.to_string().parse::<u64>()
            .map_err(|_| VaultServiceError::Delegation("Invalid max amount".to_string()))?;

        let tx = self.build_delegation_tx(vault_pda, delegate, max_amount_u64)?;

        info!("Built delegation transaction for session: {}", session_id);
        Ok(tx)
    }

    /// Verify delegation status on-chain
    pub async fn verify_delegation(
        &self,
        vault: Pubkey,
        delegate: Pubkey,
    ) -> Result<bool> {
        // TODO: Query on-chain delegation account
        // For now, return placeholder
        Ok(false)
    }

    /// Revoke delegation
    pub async fn revoke_delegation(
        &self,
        session_id: Uuid,
        db: &Database,
    ) -> Result<Transaction> {
        // TODO: Build revocation transaction
        Err(VaultServiceError::Delegation("Not implemented".to_string()))
    }

    /// Check delegation status
    pub async fn check_delegation_status(
        &self,
        session_id: Uuid,
        db: &Database,
    ) -> Result<DelegationStatus> {
        let delegation = db.get_delegation(session_id).await
            .map_err(|e| VaultServiceError::Database(e))?;

        if let Some(deleg) = delegation {
            Ok(DelegationStatus {
                is_approved: true,
                max_amount: deleg.max_amount,
                used_amount: deleg.used_amount,
                revoked: deleg.revoked_at.is_some(),
            })
        } else {
            Ok(DelegationStatus {
                is_approved: false,
                max_amount: Decimal::ZERO,
                used_amount: Decimal::ZERO,
                revoked: false,
            })
        }
    }
}

