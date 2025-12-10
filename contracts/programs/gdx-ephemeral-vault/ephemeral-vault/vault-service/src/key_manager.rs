use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use solana_sdk::signature::Keypair;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};
use crate::error::{Result, VaultServiceError};

pub struct KeyManager {
    encryption_key: Arc<RwLock<Vec<u8>>>,
}

impl KeyManager {
    pub fn new() -> Self {
        // In production, derive encryption key from secure source
        // For now, generate a random key (should be from environment/HSM)
        let mut key = [0u8; 32];
        use rand::RngCore;
        rand::thread_rng().fill_bytes(&mut key);
        
        Self {
            encryption_key: Arc::new(RwLock::new(key.to_vec())),
        }
    }

    /// Generate ephemeral keypair securely
    pub fn generate_ephemeral_keypair(&self) -> Keypair {
        Keypair::new()
    }

    /// Encrypt keypair using AES-256-GCM
    pub fn encrypt_keypair(&self, keypair: &Keypair, _parent_signature: &[u8]) -> Result<Vec<u8>> {
        let key_bytes = keypair.to_bytes();
        let encryption_key = self.encryption_key.read().await;
        
        let cipher = Aes256Gcm::new_from_slice(&encryption_key)
            .map_err(|e| VaultServiceError::Encryption(format!("Failed to create cipher: {}", e)))?;
        
        // Generate random nonce
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        
        // Encrypt
        let ciphertext = cipher.encrypt(&nonce, key_bytes.as_ref())
            .map_err(|e| VaultServiceError::Encryption(format!("Encryption failed: {}", e)))?;
        
        // Prepend nonce to ciphertext
        let mut encrypted = nonce.to_vec();
        encrypted.extend_from_slice(&ciphertext);
        
        Ok(encrypted)
    }

    /// Decrypt keypair
    pub fn decrypt_keypair(&self, encrypted: &[u8], _parent_signature: &[u8]) -> Result<Keypair> {
        if encrypted.len() < 12 {
            return Err(VaultServiceError::Encryption("Invalid encrypted data length".to_string()));
        }
        
        let encryption_key = self.encryption_key.read().await;
        let cipher = Aes256Gcm::new_from_slice(&encryption_key)
            .map_err(|e| VaultServiceError::Encryption(format!("Failed to create cipher: {}", e)))?;
        
        // Extract nonce (first 12 bytes)
        let nonce = Nonce::from_slice(&encrypted[..12]);
        let ciphertext = &encrypted[12..];
        
        // Decrypt
        let plaintext = cipher.decrypt(nonce, ciphertext)
            .map_err(|e| VaultServiceError::Encryption(format!("Decryption failed: {}", e)))?;
        
        // Reconstruct keypair
        let keypair_bytes: [u8; 64] = plaintext.try_into()
            .map_err(|_| VaultServiceError::Encryption("Invalid keypair length".to_string()))?;
        
        Keypair::from_bytes(&keypair_bytes)
            .map_err(|e| VaultServiceError::KeyManagement(format!("Failed to create keypair: {}", e)))
    }

    /// Store encrypted keypair in database
    pub async fn store_keypair(&self, session_id: uuid::Uuid, encrypted_keypair: Vec<u8>, db: &crate::database::Database) -> Result<()> {
        // In production, this would save to database
        // For now, just log
        info!("Storing encrypted keypair for session: {}", session_id);
        Ok(())
    }

    /// Retrieve and decrypt keypair from database
    pub async fn retrieve_keypair(&self, session_id: uuid::Uuid, parent_signature: &[u8], db: &crate::database::Database) -> Result<Keypair> {
        // In production, retrieve from database
        // For now, return error (would need to implement database retrieval)
        Err(VaultServiceError::KeyManagement("Keypair retrieval not implemented".to_string()))
    }

    /// Delete keypair securely
    pub async fn delete_keypair(&self, session_id: uuid::Uuid, db: &crate::database::Database) -> Result<()> {
        // In production, securely delete from database
        info!("Deleting keypair for session: {}", session_id);
        Ok(())
    }
}

