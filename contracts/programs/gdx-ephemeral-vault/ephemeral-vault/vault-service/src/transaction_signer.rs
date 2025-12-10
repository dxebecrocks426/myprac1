use std::sync::Arc;
use solana_sdk::{
    signature::{Keypair, Signature},
    transaction::Transaction,
};
use solana_client::rpc_client::RpcClient;
use tracing::{info, warn, error};
use crate::error::{Result, VaultServiceError};

pub struct TransactionSigner {
    rpc_client: Arc<RpcClient>,
}

impl TransactionSigner {
    pub fn new(rpc_client: Arc<RpcClient>) -> Self {
        Self {
            rpc_client,
        }
    }

    /// Sign transaction using ephemeral wallet
    pub fn sign_transaction(
        &self,
        mut tx: Transaction,
        ephemeral_keypair: &Keypair,
    ) -> Result<Transaction> {
        tx.sign(&[ephemeral_keypair], tx.message.recent_blockhash);
        Ok(tx)
    }

    /// Add priority fee to transaction
    pub fn add_priority_fee(
        &self,
        mut tx: Transaction,
        priority_level: u8,
    ) -> Transaction {
        // TODO: Add compute budget instruction for priority fee
        // For now, return transaction as-is
        tx
    }

    /// Submit transaction
    pub async fn submit_transaction(&self, signed_tx: &Transaction) -> Result<Signature> {
        let signature = self.rpc_client.send_transaction(signed_tx)
            .map_err(|e| VaultServiceError::TransactionFailed(e.to_string()))?;
        
        info!("Submitted transaction: {}", signature);
        Ok(signature)
    }

    /// Wait for transaction confirmation
    pub async fn wait_for_confirmation(&self, signature: Signature) -> Result<()> {
        let mut retries = 0;
        let max_retries = 30; // 30 seconds timeout

        loop {
            match self.rpc_client.get_signature_status(&signature) {
                Ok(Some(status)) => {
                    if status.err.is_some() {
                        return Err(VaultServiceError::TransactionFailed(
                            format!("Transaction failed: {:?}", status.err)
                        ));
                    }
                    if status.confirmation_status.is_some() {
                        info!("Transaction confirmed: {}", signature);
                        return Ok(());
                    }
                }
                Ok(None) => {
                    // Still processing
                }
                Err(e) => {
                    error!("Error checking transaction status: {}", e);
                }
            }

            retries += 1;
            if retries >= max_retries {
                return Err(VaultServiceError::TransactionFailed("Transaction timeout".to_string()));
            }

            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }

    /// Retry failed transaction
    pub async fn retry_failed_transaction(
        &self,
        mut tx: Transaction,
        ephemeral_keypair: &Keypair,
        max_retries: u8,
    ) -> Result<Signature> {
        for attempt in 1..=max_retries {
            // Get new recent blockhash
            let recent_blockhash = self.rpc_client.get_latest_blockhash()
                .map_err(|e| VaultServiceError::SolanaRpc(e.to_string()))?;
            tx.message.recent_blockhash = recent_blockhash;

            // Sign and submit
            let signed_tx = self.sign_transaction(tx.clone(), ephemeral_keypair)?;
            
            match self.submit_transaction(&signed_tx).await {
                Ok(sig) => {
                    if let Ok(()) = self.wait_for_confirmation(sig).await {
                        return Ok(sig);
                    }
                }
                Err(e) => {
                    warn!("Transaction attempt {} failed: {:?}", attempt, e);
                }
            }

            // Exponential backoff
            tokio::time::sleep(tokio::time::Duration::from_millis(100 * attempt as u64)).await;
        }

        Err(VaultServiceError::TransactionFailed("Max retries exceeded".to_string()))
    }
}

