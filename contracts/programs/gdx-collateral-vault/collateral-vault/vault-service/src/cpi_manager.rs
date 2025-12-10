use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
// TODO: Properly import and use Anchor Program
// use anchor_client::Program;
use crate::error::{Result, VaultServiceError};
use tracing::{info, warn};

pub struct CPIManager {
    // TODO: Properly initialize Anchor Program
    // program: Arc<Program>,
    authorized_programs: Vec<Pubkey>,
}

impl CPIManager {
    pub fn new(
        // program: Arc<Program>,
        authorized_programs: Vec<Pubkey>,
    ) -> Self {
        Self {
            // program,
            authorized_programs,
        }
    }

    pub async fn lock_collateral(&self, vault_pubkey: &Pubkey, amount: u64) -> Result<()> {
        // TODO: Invoke lock_collateral CPI
        // 1. Verify caller is authorized program
        // 2. Build CPI instruction
        // 3. Execute CPI
        // 4. Handle errors

        info!("Locking {} collateral in vault {}", amount, vault_pubkey);
        Ok(())
    }

    pub async fn unlock_collateral(&self, vault_pubkey: &Pubkey, amount: u64) -> Result<()> {
        // TODO: Invoke unlock_collateral CPI
        // 1. Verify caller is authorized program
        // 2. Build CPI instruction
        // 3. Execute CPI
        // 4. Handle errors

        info!(
            "Unlocking {} collateral from vault {}",
            amount, vault_pubkey
        );
        Ok(())
    }

    pub async fn transfer_collateral(
        &self,
        from_vault: &Pubkey,
        to_vault: &Pubkey,
        amount: u64,
    ) -> Result<()> {
        // TODO: Invoke transfer_collateral CPI
        // 1. Verify caller is authorized program
        // 2. Build CPI instruction
        // 3. Execute CPI
        // 4. Handle errors

        info!(
            "Transferring {} collateral from {} to {}",
            amount, from_vault, to_vault
        );
        Ok(())
    }

    pub fn verify_authorized_program(&self, program_id: &Pubkey) -> Result<bool> {
        let is_authorized = self.authorized_programs.contains(program_id);
        if !is_authorized {
            warn!("Unauthorized program attempt: {}", program_id);
        }
        Ok(is_authorized)
    }
}
