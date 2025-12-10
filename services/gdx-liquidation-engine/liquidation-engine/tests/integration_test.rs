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
async fn test_initialize_insurance_fund() -> Result<()> {
    println!("\n🧪 Testing insurance fund initialization...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund authority
    let authority = Keypair::new();
    fund_account_simple(&rpc_client, &authority.pubkey(), 10_000_000_000).await?;

    // Derive insurance fund PDA with bump seed
    let (insurance_fund_pda, insurance_fund_bump) =
        Pubkey::find_program_address(&[b"insurance_fund"], &program_id);

    // Build initialize insurance fund instruction
    // Note: Discriminator will need to be updated after building the program
    // For now, using a placeholder that will need to be replaced with actual discriminator from IDL
    let initialize_ix = build_initialize_insurance_fund_instruction(
        &program_id,
        &insurance_fund_pda,
        &authority.pubkey(),
        insurance_fund_bump,
    )?;

    // Send transaction
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[initialize_ix], Some(&authority.pubkey()));
    transaction.sign(&[&authority], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Insurance fund initialized, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify insurance fund account exists and has correct data
    let insurance_fund_account = rpc_client.get_account(&insurance_fund_pda)?;
    assert!(
        !insurance_fund_account.data.is_empty(),
        "Insurance fund account should have data"
    );
    println!(
        "✓ Insurance fund account created with {} bytes of data",
        insurance_fund_account.data.len()
    );

    println!("✅ Insurance fund initialization test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_deposit_to_insurance_fund() -> Result<()> {
    println!("\n🧪 Testing deposit to insurance fund...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund authority
    let authority = Keypair::new();
    fund_account_simple(&rpc_client, &authority.pubkey(), 10_000_000_000).await?;

    // Derive insurance fund PDA
    let (insurance_fund_pda, insurance_fund_bump) =
        Pubkey::find_program_address(&[b"insurance_fund"], &program_id);

    // First initialize the insurance fund
    let initialize_ix = build_initialize_insurance_fund_instruction(
        &program_id,
        &insurance_fund_pda,
        &authority.pubkey(),
        insurance_fund_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[initialize_ix], Some(&authority.pubkey()));
    transaction.sign(&[&authority], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&transaction)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Now deposit to insurance fund
    let deposit_amount = 1_000_000_000; // 1 SOL worth
    let deposit_ix = build_deposit_to_insurance_fund_instruction(
        &program_id,
        &insurance_fund_pda,
        &authority.pubkey(),
        deposit_amount,
        insurance_fund_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[deposit_ix], Some(&authority.pubkey()));
    transaction.sign(&[&authority], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Deposited {} to insurance fund, tx: {}", deposit_amount, signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify insurance fund account exists
    let insurance_fund_account = rpc_client.get_account(&insurance_fund_pda)?;
    assert!(
        !insurance_fund_account.data.is_empty(),
        "Insurance fund account should exist"
    );

    println!("✅ Deposit to insurance fund test passed!");
    Ok(())
}

// Helper functions to build instructions
// Note: These discriminators need to be updated after building the program
// They should match the discriminators from the generated IDL

fn build_initialize_insurance_fund_instruction(
    program_id: &Pubkey,
    insurance_fund: &Pubkey,
    authority: &Pubkey,
    _bump: u8,
) -> Result<solana_sdk::instruction::Instruction> {
    // TODO: Update discriminator after building program
    // Discriminator should be from IDL: [discriminator bytes]
    // For now, using placeholder - this will need to be updated
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - update after build

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*insurance_fund, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*authority, true),        // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false), // System program
    ];

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data: discriminator.to_vec(),
    })
}

fn build_deposit_to_insurance_fund_instruction(
    program_id: &Pubkey,
    insurance_fund: &Pubkey,
    authority: &Pubkey,
    amount: u64,
    _bump: u8,
) -> Result<solana_sdk::instruction::Instruction> {
    // TODO: Update discriminator after building program
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - update after build

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*insurance_fund, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*authority, true),      // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false), // System program
    ];

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&amount.to_le_bytes());

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

// Placeholder tests for future implementation
#[tokio::test(flavor = "multi_thread")]
#[ignore = "Requires position management program integration"]
async fn test_liquidation_flow() {
    // TODO: Implement full liquidation flow test
    // 1. Create test position
    // 2. Simulate price movement making it liquidatable
    // 3. Verify position added to queue
    // 4. Execute liquidation
    // 5. Verify liquidation record created
    println!("⚠️  Liquidation flow test - requires position management program integration");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Requires position management program integration"]
async fn test_partial_liquidation() {
    // TODO: Test partial liquidation
    println!("⚠️  Partial liquidation test - requires position management program integration");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "Requires position management program integration"]
async fn test_full_liquidation_with_bad_debt() {
    // TODO: Test full liquidation with bad debt
    println!("⚠️  Full liquidation with bad debt test - requires position management program integration");
}

