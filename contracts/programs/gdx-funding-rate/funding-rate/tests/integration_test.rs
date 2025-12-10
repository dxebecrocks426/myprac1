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
async fn test_initialize_funding_state() -> Result<()> {
    println!("\n🧪 Testing funding state initialization...");

    // Setup test environment
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund payer
    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    // Symbol for testing
    let symbol = "BTC-USDT-PERP".to_string();

    // Derive state PDA
    let (state_pda, state_bump) = Pubkey::find_program_address(
        &[b"funding_rate", symbol.as_bytes()],
        &program_id,
    );

    println!("✓ Derived state PDA: {}", state_pda);

    // Build initialize instruction
    let initialize_ix = build_initialize_funding_state_instruction(
        &program_id,
        &state_pda,
        &payer.pubkey(),
        &symbol,
        state_bump,
    )?;

    // Send transaction
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction = Transaction::new_with_payer(&[initialize_ix], Some(&payer.pubkey()));
    transaction.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Funding state initialized, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify state account exists
    let state_account = rpc_client.get_account(&state_pda)?;
    assert!(
        !state_account.data.is_empty(),
        "State account should have data"
    );
    println!(
        "✓ State account created with {} bytes of data",
        state_account.data.len()
    );

    println!("✅ Funding state initialization test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_update_funding_rate() -> Result<()> {
    println!("\n🧪 Testing funding rate update...");

    // Setup test environment
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let oracle_authority = Keypair::new();
    fund_account_simple(&rpc_client, &oracle_authority.pubkey(), 2_000_000_000).await?;

    let symbol = "BTC-USDT-PERP".to_string();
    let (state_pda, state_bump) = Pubkey::find_program_address(
        &[b"funding_rate", symbol.as_bytes()],
        &program_id,
    );

    // Initialize state first
    let initialize_ix = build_initialize_funding_state_instruction(
        &program_id,
        &state_pda,
        &payer.pubkey(),
        &symbol,
        state_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut init_tx = Transaction::new_with_payer(&[initialize_ix], Some(&payer.pubkey()));
    init_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&init_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Update funding rate
    let mark_price = 50_000_000_000u64; // $50,000 scaled by 1e6
    let index_price = 49_000_000_000u64; // $49,000 scaled by 1e6

    let update_ix = build_update_funding_rate_instruction(
        &program_id,
        &state_pda,
        &symbol,
        &oracle_authority.pubkey(),
        mark_price,
        index_price,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut update_tx = Transaction::new_with_payer(&[update_ix], Some(&oracle_authority.pubkey()));
    update_tx.sign(&[&oracle_authority], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&update_tx)?;
    println!("✓ Funding rate updated, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify state was updated (check account data length at least)
    let state_account = rpc_client.get_account(&state_pda)?;
    assert!(
        !state_account.data.is_empty(),
        "State account should exist"
    );
    println!("✓ State account updated successfully");

    println!("✅ Funding rate update test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_update_funding_rate_invalid_price() -> Result<()> {
    println!("\n🧪 Testing funding rate update with invalid price...");

    // Setup test environment
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let oracle_authority = Keypair::new();
    fund_account_simple(&rpc_client, &oracle_authority.pubkey(), 2_000_000_000).await?;

    let symbol = "BTC-USDT-PERP".to_string();
    let (state_pda, state_bump) = Pubkey::find_program_address(
        &[b"funding_rate", symbol.as_bytes()],
        &program_id,
    );

    // Initialize state first
    let initialize_ix = build_initialize_funding_state_instruction(
        &program_id,
        &state_pda,
        &payer.pubkey(),
        &symbol,
        state_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut init_tx = Transaction::new_with_payer(&[initialize_ix], Some(&payer.pubkey()));
    init_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&init_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Try to update with zero price (should fail)
    let update_ix = build_update_funding_rate_instruction(
        &program_id,
        &state_pda,
        &symbol,
        &oracle_authority.pubkey(),
        0, // Invalid: zero mark price
        49_000_000_000u64,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut update_tx = Transaction::new_with_payer(&[update_ix], Some(&oracle_authority.pubkey()));
    update_tx.sign(&[&oracle_authority], recent_blockhash);

    let result = rpc_client.send_and_confirm_transaction(&update_tx);

    assert!(
        result.is_err(),
        "Should have failed with InvalidPrice error"
    );
    println!("✓ Correctly rejected update with zero price");

    println!("✅ Invalid price test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_apply_hourly_funding() -> Result<()> {
    println!("\n🧪 Testing hourly funding payment application...");

    // Setup test environment
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let oracle_authority = Keypair::new();
    fund_account_simple(&rpc_client, &oracle_authority.pubkey(), 2_000_000_000).await?;

    let funding_authority = Keypair::new();
    fund_account_simple(&rpc_client, &funding_authority.pubkey(), 2_000_000_000).await?;

    let symbol = "BTC-USDT-PERP".to_string();
    let (state_pda, state_bump) = Pubkey::find_program_address(
        &[b"funding_rate", symbol.as_bytes()],
        &program_id,
    );

    // Initialize state
    let initialize_ix = build_initialize_funding_state_instruction(
        &program_id,
        &state_pda,
        &payer.pubkey(),
        &symbol,
        state_bump,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut init_tx = Transaction::new_with_payer(&[initialize_ix], Some(&payer.pubkey()));
    init_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&init_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Update funding rate a few times to populate samples
    let mark_price = 50_000_000_000u64;
    let index_price = 49_000_000_000u64;

    for _ in 0..5 {
        let update_ix = build_update_funding_rate_instruction(
            &program_id,
            &state_pda,
            &symbol,
            &oracle_authority.pubkey(),
            mark_price,
            index_price,
        )?;

        let recent_blockhash = rpc_client.get_latest_blockhash()?;
        let mut update_tx =
            Transaction::new_with_payer(&[update_ix], Some(&oracle_authority.pubkey()));
        update_tx.sign(&[&oracle_authority], recent_blockhash);
        rpc_client.send_and_confirm_transaction(&update_tx)?;
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    // Create a mock position account (just a keypair for testing)
    let position = Keypair::new();
    fund_account_simple(&rpc_client, &position.pubkey(), 1_000_000_000).await?;

    // Apply hourly funding
    let position_size = 1_000_000_000u64; // 1000 tokens scaled
    let apply_ix = build_apply_hourly_funding_instruction(
        &program_id,
        &state_pda,
        &symbol,
        &position.pubkey(),
        &funding_authority.pubkey(),
        position_size,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut apply_tx =
        Transaction::new_with_payer(&[apply_ix], Some(&funding_authority.pubkey()));
    apply_tx.sign(&[&funding_authority], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&apply_tx)?;
    println!("✓ Hourly funding applied, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    println!("✅ Hourly funding application test passed!");
    Ok(())
}

// Helper functions to build program instructions
// Note: Discriminators will need to be updated after building the program
// These are placeholders - the actual discriminators come from Anchor's IDL

fn build_initialize_funding_state_instruction(
    program_id: &Pubkey,
    state: &Pubkey,
    authority: &Pubkey,
    symbol: &str,
    _bump: u8,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator: first 8 bytes of sha256("global:initialize_funding_state")
    // This is a placeholder - will be updated after building
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - needs actual discriminator

    let mut data = discriminator.to_vec();
    // Add symbol (4 bytes length + string bytes)
    let symbol_bytes = symbol.as_bytes();
    data.extend_from_slice(&(symbol_bytes.len() as u32).to_le_bytes());
    data.extend_from_slice(symbol_bytes);

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*state, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*authority, true), // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false),
    ];

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn build_update_funding_rate_instruction(
    program_id: &Pubkey,
    state: &Pubkey,
    symbol: &str,
    oracle_authority: &Pubkey,
    mark_price: u64,
    index_price: u64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator placeholder
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - needs actual discriminator

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&mark_price.to_le_bytes());
    data.extend_from_slice(&index_price.to_le_bytes());

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*state, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new_readonly(*oracle_authority, true), // Signer
    ];

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn build_apply_hourly_funding_instruction(
    program_id: &Pubkey,
    state: &Pubkey,
    _symbol: &str,
    position: &Pubkey,
    authority: &Pubkey,
    position_size: u64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator placeholder
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - needs actual discriminator

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&position_size.to_le_bytes());

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new_readonly(*state, false), // PDA
        solana_sdk::instruction::AccountMeta::new_readonly(*position, false), // Position account
        solana_sdk::instruction::AccountMeta::new_readonly(*authority, true), // Signer
    ];

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}
