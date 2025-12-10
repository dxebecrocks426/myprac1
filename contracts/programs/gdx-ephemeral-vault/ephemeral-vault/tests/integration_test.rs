mod test_utils;

use anyhow::{Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
};
use test_utils::*;

/// Setup function to ensure program is deployed before tests run
/// This is called at the start of each test to ensure the program is available
async fn setup_test_environment() -> Result<(RpcClient, Pubkey)> {
    // Read config to get RPC URL and program ID
    let config = read_test_config()?;
    let program_id = config
        .program_id
        .parse()
        .context("Failed to parse program_id from config.json")?;

    // Create RPC client
    let rpc_client =
        RpcClient::new_with_commitment(config.rpc_url.clone(), CommitmentConfig::confirmed());

    // Ensure program is deployed
    ensure_program_deployed(&rpc_client, &program_id).await?;

    Ok((rpc_client, program_id))
}

#[tokio::test(flavor = "multi_thread")]
async fn test_create_vault() -> Result<()> {
    println!("\n🧪 Testing vault creation...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund payer (parent wallet)
    let parent_wallet = Keypair::new();
    fund_account_simple(&rpc_client, &parent_wallet.pubkey(), 10_000_000_000).await?;

    // Create ephemeral wallet (created off-chain, but we'll create it for testing)
    let ephemeral_wallet = Keypair::new();
    fund_account_simple(&rpc_client, &ephemeral_wallet.pubkey(), 1_000_000_000).await?;

    // Derive vault PDA with bump seed
    let (vault_pda, vault_bump) = Pubkey::find_program_address(
        &[b"ephemeral_vault", parent_wallet.pubkey().as_ref()],
        &program_id,
    );

    println!("✓ Vault PDA: {}", vault_pda);
    println!("✓ Vault bump: {}", vault_bump);

    // Build create_vault instruction
    // Note: Discriminator will be updated after first build
    // For Anchor 0.32.1, discriminator is first 8 bytes of sha256("global:create_vault")
    // We'll use a placeholder that needs to be updated after build
    let create_vault_ix = build_create_vault_instruction(
        &program_id,
        &vault_pda,
        &parent_wallet.pubkey(),
        &ephemeral_wallet.pubkey(),
        vault_bump,
        3600, // 1 hour session duration
    )?;

    // Send transaction
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[create_vault_ix], Some(&parent_wallet.pubkey()));
    transaction.sign(&[&parent_wallet], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Vault created, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify vault account exists and has correct data
    let vault_account = rpc_client.get_account(&vault_pda)?;
    assert!(
        !vault_account.data.is_empty(),
        "Vault account should have data"
    );
    println!(
        "✓ Vault account created with {} bytes of data",
        vault_account.data.len()
    );

    println!("✅ Vault creation test passed!");
    Ok(())
}

// Helper functions to build program instructions
// Note: Discriminators need to be updated after building the program
// They can be extracted from the IDL or computed from the instruction name

fn build_create_vault_instruction(
    program_id: &Pubkey,
    vault: &Pubkey,
    parent_wallet: &Pubkey,
    ephemeral_wallet: &Pubkey,
    _vault_bump: u8,
    session_duration: i64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator from IDL: [29, 237, 247, 208, 193, 82, 54, 135]
    let discriminator: [u8; 8] = [29, 237, 247, 208, 193, 82, 54, 135];

    // Account order matches IDL: vault, parent_wallet, ephemeral_wallet, system_program
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*vault, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*parent_wallet, true), // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(*ephemeral_wallet, false), // UncheckedAccount
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false), // System program
    ];

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&session_duration.to_le_bytes());

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}



