use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
    system_program,
    sysvar,
};
use solana_client::rpc_client::RpcClient;
use crate::error::{Result, SettlementError};
use crate::database::Trade;
use tracing::{info, error, warn};
use std::str::FromStr;

pub struct TransactionBuilder {
    rpc_client: RpcClient,
    program_id: Pubkey,
    relayer_keypair: Keypair,
    position_mgmt_program_id: Pubkey,
}

impl TransactionBuilder {
    pub async fn new() -> Result<Self> {
        let rpc_url = std::env::var("SOLANA_RPC_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8899".to_string());
        
        let rpc_client = RpcClient::new(rpc_url);
        
        // Load relayer keypair from environment or generate new one for testing
        let relayer_keypair = Self::load_keypair()?;
        
        // Settlement relayer program ID (will be set after deployment)
        let program_id = Pubkey::default(); // TODO: Set actual program ID
        
        // Position management program ID
        let position_mgmt_program_id = std::env::var("POSITION_MGMT_PROGRAM_ID")
            .ok()
            .and_then(|s| Pubkey::from_str(&s).ok())
            .unwrap_or_else(|| {
                // Default to known position management program ID for localnet
                Pubkey::from_str("Gdu24TgaP7HAuuBqBx4RKcBgGN29kKUodZFTKVmJNZYn")
                    .expect("Invalid default position management program ID")
            });
        
        Ok(Self {
            rpc_client,
            program_id,
            relayer_keypair,
            position_mgmt_program_id,
        })
    }

    pub async fn build_settlement_transaction(
        &self,
        merkle_root: [u8; 32],
        trade_count: u16,
        nonce: u64,
    ) -> Result<Transaction> {
        // Build instruction to call process_settlement_batch
        let instruction = Instruction {
            program_id: self.program_id,
            accounts: vec![], // TODO: Add required accounts
            data: vec![], // TODO: Serialize instruction data
        };
        
        // Get recent blockhash
        let recent_blockhash = self.rpc_client
            .get_latest_blockhash()
            .map_err(|e| SettlementError::SolanaRpc(e.to_string()))?;
        
        // Create transaction
        let mut transaction = Transaction::new_with_payer(
            &[instruction],
            Some(&self.relayer_keypair.pubkey()),
        );
        
        transaction.sign(&[&self.relayer_keypair], recent_blockhash);
        
        Ok(transaction)
    }

    pub async fn send_and_confirm(&self, transaction: Transaction) -> Result<String> {
        info!("Sending settlement transaction");
        
        // Send transaction
        let signature = self.rpc_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                error!("Transaction failed: {}", e);
                SettlementError::TransactionFailed(e.to_string())
            })?;
        
        info!("Transaction confirmed: {}", signature);
        Ok(signature.to_string())
    }

    pub async fn send_with_retry(
        &self,
        transaction: Transaction,
        max_retries: u32,
    ) -> Result<String> {
        let mut last_error = None;
        
        for attempt in 1..=max_retries {
            match self.send_and_confirm(transaction.clone()).await {
                Ok(signature) => return Ok(signature),
                Err(e) => {
                    warn!("Attempt {} failed: {}", attempt, e);
                    last_error = Some(e);
                    
                    if attempt < max_retries {
                        // Exponential backoff
                        let delay_ms = 1000 * (2_u64.pow(attempt - 1));
                        tokio::time::sleep(tokio::time::Duration::from_millis(delay_ms)).await;
                    }
                }
            }
        }
        
        Err(last_error.unwrap_or_else(|| {
            SettlementError::TransactionFailed("Max retries exceeded".to_string())
        }))
    }

    fn load_keypair() -> Result<Keypair> {
        // Try to load from environment variable (base58 encoded)
        if let Ok(keypair_str) = std::env::var("RELAYER_KEYPAIR") {
            // Parse base58 keypair
            // TODO: Implement keypair parsing
            return Err(SettlementError::SolanaRpc("Keypair parsing not implemented".to_string()));
        }
        
        // Generate new keypair for testing (should not be used in production)
        warn!("No RELAYER_KEYPAIR found, generating new keypair (testing only)");
        Ok(Keypair::new())
    }

    /// Derive position PDA for a user and symbol
    pub fn derive_position_pda(&self, owner: &Pubkey, symbol: &str) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[
                b"position",
                owner.as_ref(),
                symbol.as_bytes(),
            ],
            &self.position_mgmt_program_id,
        )
    }

    /// Derive user account PDA
    pub fn derive_user_account_pda(&self, owner: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[b"user", owner.as_ref()],
            &self.position_mgmt_program_id,
        )
    }

    /// Build CPI instruction to call position management contract's open_position
    /// Note: This requires the user to sign the transaction. In production, this might
    /// require pre-signed transactions or a relayer authority pattern.
    pub fn build_open_position_instruction(
        &self,
        owner: &Pubkey,
        symbol: &str,
        side: &str, // "LONG" | "SHORT"
        size: u64,
        leverage: u16,
        entry_price: u64,
    ) -> Result<Instruction> {
        let (position_pda, position_bump) = self.derive_position_pda(owner, symbol);
        let (user_account_pda, user_bump) = self.derive_user_account_pda(owner);

        // Map side string to Anchor enum (0 = Long, 1 = Short)
        let side_byte = match side {
            "LONG" => 0u8,
            "SHORT" => 1u8,
            _ => return Err(SettlementError::InvalidTrade(format!("Invalid side: {}", side))),
        };

        // Build instruction data manually
        // Anchor instruction discriminator (first 8 bytes) + parameters
        // For open_position: discriminator + symbol + side + size + leverage + entry_price
        let mut data = Vec::new();
        
        // Instruction discriminator (first 8 bytes of sha256("global:open_position"))
        // This is a placeholder - in production, use the actual discriminator from IDL
        data.extend_from_slice(&[0u8; 8]); // TODO: Use actual discriminator
        
        // Serialize parameters
        // symbol: String (4-byte length prefix + bytes)
        let symbol_bytes = symbol.as_bytes();
        data.extend_from_slice(&(symbol_bytes.len() as u32).to_le_bytes());
        data.extend_from_slice(symbol_bytes);
        
        // side: Side enum (1 byte)
        data.push(side_byte);
        
        // size: u64 (8 bytes)
        data.extend_from_slice(&size.to_le_bytes());
        
        // leverage: u16 (2 bytes)
        data.extend_from_slice(&leverage.to_le_bytes());
        
        // entry_price: u64 (8 bytes)
        data.extend_from_slice(&entry_price.to_le_bytes());

        // Build accounts list
        let accounts = vec![
            AccountMeta::new(position_pda, false), // position (mut, init)
            AccountMeta::new(user_account_pda, false), // user_account (mut, init_if_needed)
            AccountMeta::new(*owner, true), // owner (mut, signer)
            AccountMeta::new_readonly(system_program::id(), false), // system_program
        ];

        Ok(Instruction {
            program_id: self.position_mgmt_program_id,
            accounts,
            data,
        })
    }

    /// Build CPI instruction to call position management contract's modify_position
    pub fn build_modify_position_instruction(
        &self,
        owner: &Pubkey,
        symbol: &str,
        size_delta: i64,
        new_price: u64,
    ) -> Result<Instruction> {
        let (position_pda, _position_bump) = self.derive_position_pda(owner, symbol);
        let (user_account_pda, _user_bump) = self.derive_user_account_pda(owner);

        // Build instruction data
        let mut data = Vec::new();
        
        // Instruction discriminator (placeholder)
        data.extend_from_slice(&[0u8; 8]); // TODO: Use actual discriminator
        
        // modification_type: ModificationType::IncreaseSize (0) or DecreaseSize (1)
        let mod_type = if size_delta > 0 { 0u8 } else { 1u8 };
        data.push(mod_type);
        
        // size_delta: Option<i64> (1 byte for Some + 8 bytes for value)
        data.push(1); // Some
        data.extend_from_slice(&size_delta.to_le_bytes());
        
        // margin_delta: Option<i64> (1 byte for None)
        data.push(0); // None
        
        // new_price: Option<u64> (1 byte for Some + 8 bytes for value)
        data.push(1); // Some
        data.extend_from_slice(&new_price.to_le_bytes());

        let accounts = vec![
            AccountMeta::new(position_pda, false), // position (mut)
            AccountMeta::new(user_account_pda, false), // user_account (mut)
            AccountMeta::new(*owner, true), // owner (signer)
        ];

        Ok(Instruction {
            program_id: self.position_mgmt_program_id,
            accounts,
            data,
        })
    }

    /// Build transaction with CPI instructions for position updates
    pub async fn build_position_update_transaction(
        &self,
        owner: &Pubkey,
        symbol: &str,
        side: &str,
        net_size: i64,
        avg_price: u64,
        leverage: u16,
    ) -> Result<Transaction> {
        let instructions = if net_size > 0 {
            // Opening new position or increasing size
            vec![self.build_open_position_instruction(
                owner,
                symbol,
                side,
                net_size as u64,
                leverage,
                avg_price,
            )?]
        } else if net_size < 0 {
            // Decreasing size (partial close)
            vec![self.build_modify_position_instruction(
                owner,
                symbol,
                net_size,
                avg_price,
            )?]
        } else {
            // No net change
            return Err(SettlementError::InvalidTrade("No net position change".to_string()));
        };

        // Get recent blockhash
        let recent_blockhash = self.rpc_client
            .get_latest_blockhash()
            .map_err(|e| SettlementError::SolanaRpc(e.to_string()))?;

        // Create transaction
        // Note: Owner must sign this transaction. In production, this might require
        // pre-signed transactions or a different authorization pattern.
        let mut transaction = Transaction::new_with_payer(
            &instructions,
            Some(owner),
        );

        // Note: Transaction needs to be signed by owner, not relayer
        // This is a limitation - the relayer cannot sign on behalf of users
        // In production, users would need to pre-sign transactions or use a relayer authority
        
        Ok(transaction)
    }
}

