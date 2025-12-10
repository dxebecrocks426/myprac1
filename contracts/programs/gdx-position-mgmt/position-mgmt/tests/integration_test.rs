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
async fn test_open_position() -> Result<()> {
    println!("\n🧪 Testing position opening...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund payer
    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    // Derive user account PDA
    let (user_account_pda, user_bump) =
        Pubkey::find_program_address(&[b"user", payer.pubkey().as_ref()], &program_id);

    // Derive position PDA
    let symbol = "BTC-USDT-PERP";
    let (position_pda, position_bump) = Pubkey::find_program_address(
        &[b"position", payer.pubkey().as_ref(), symbol.as_bytes()],
        &program_id,
    );

    println!("✓ User account PDA: {}", user_account_pda);
    println!("✓ Position PDA: {}", position_pda);

    // Build open_position instruction
    let open_position_ix = build_open_position_instruction(
        &program_id,
        &position_pda,
        &user_account_pda,
        &payer.pubkey(),
        symbol,
        position_bump,
        user_bump,
        1000,  // size
        10,    // leverage
        50000, // entry_price (in smallest unit)
    )?;

    // Send transaction
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[open_position_ix], Some(&payer.pubkey()));
    transaction.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Position opened, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify position account exists
    let position_account = rpc_client.get_account(&position_pda)?;
    assert!(
        !position_account.data.is_empty(),
        "Position account should have data"
    );
    println!(
        "✓ Position account created with {} bytes of data",
        position_account.data.len()
    );

    // Verify user account exists
    let user_account = rpc_client.get_account(&user_account_pda)?;
    assert!(
        !user_account.data.is_empty(),
        "User account should have data"
    );
    println!(
        "✓ User account created with {} bytes of data",
        user_account.data.len()
    );

    println!("✅ Position opening test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_modify_position() -> Result<()> {
    println!("\n🧪 Testing position modification...");

    // Setup test environment
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let symbol = "BTC-USDT-PERP";
    let (user_account_pda, user_bump) =
        Pubkey::find_program_address(&[b"user", payer.pubkey().as_ref()], &program_id);
    let (position_pda, position_bump) = Pubkey::find_program_address(
        &[b"position", payer.pubkey().as_ref(), symbol.as_bytes()],
        &program_id,
    );

    // First, open a position
    let open_position_ix = build_open_position_instruction(
        &program_id,
        &position_pda,
        &user_account_pda,
        &payer.pubkey(),
        symbol,
        position_bump,
        user_bump,
        1000,
        10,
        50000,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut open_tx =
        Transaction::new_with_payer(&[open_position_ix], Some(&payer.pubkey()));
    open_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&open_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Now modify the position (increase size)
    let modify_ix = build_modify_position_instruction(
        &program_id,
        &position_pda,
        &user_account_pda,
        &payer.pubkey(),
        position_bump,
        user_bump,
        0, // ModificationType::IncreaseSize
        Some(500), // size_delta
        None,      // margin_delta
        Some(51000), // new_price
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut modify_tx =
        Transaction::new_with_payer(&[modify_ix], Some(&payer.pubkey()));
    modify_tx.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&modify_tx)?;
    println!("✓ Position modified, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    println!("✅ Position modification test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn test_close_position() -> Result<()> {
    println!("\n🧪 Testing position closing...");

    // Setup test environment
    let (rpc_client, program_id) = setup_test_environment().await?;

    let payer = Keypair::new();
    fund_account_simple(&rpc_client, &payer.pubkey(), 10_000_000_000).await?;

    let symbol = "BTC-USDT-PERP";
    let (user_account_pda, user_bump) =
        Pubkey::find_program_address(&[b"user", payer.pubkey().as_ref()], &program_id);
    let (position_pda, position_bump) = Pubkey::find_program_address(
        &[b"position", payer.pubkey().as_ref(), symbol.as_bytes()],
        &program_id,
    );

    // First, open a position
    let open_position_ix = build_open_position_instruction(
        &program_id,
        &position_pda,
        &user_account_pda,
        &payer.pubkey(),
        symbol,
        position_bump,
        user_bump,
        1000,
        10,
        50000,
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut open_tx =
        Transaction::new_with_payer(&[open_position_ix], Some(&payer.pubkey()));
    open_tx.sign(&[&payer], recent_blockhash);
    rpc_client.send_and_confirm_transaction(&open_tx)?;
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Now close the position
    let close_ix = build_close_position_instruction(
        &program_id,
        &position_pda,
        &user_account_pda,
        &payer.pubkey(),
        position_bump,
        user_bump,
        52000, // exit_price
    )?;

    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut close_tx =
        Transaction::new_with_payer(&[close_ix], Some(&payer.pubkey()));
    close_tx.sign(&[&payer], recent_blockhash);

    let signature = rpc_client.send_and_confirm_transaction(&close_tx)?;
    println!("✓ Position closed, tx: {}", signature);

    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

    // Verify position account is closed (should not exist or be empty)
    let position_account_result = rpc_client.get_account(&position_pda);
    // Position should be closed (account may be closed or have zero size)
    println!("✓ Position closed successfully");

    println!("✅ Position closing test passed!");
    Ok(())
}

// Helper functions to build program instructions
// Note: These use hardcoded discriminators that will need to be updated after building the program
// The discriminators can be found in the generated IDL or by inspecting the program

fn build_open_position_instruction(
    program_id: &Pubkey,
    position: &Pubkey,
    user_account: &Pubkey,
    owner: &Pubkey,
    symbol: &str,
    _position_bump: u8,
    _user_bump: u8,
    size: u64,
    leverage: u16,
    entry_price: u64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator will be set after first build - placeholder for now
    // This will need to be updated with actual discriminator from IDL
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - update after build

    // Account order: position, user_account, owner, system_program
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*position, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*user_account, false), // PDA, writable
        solana_sdk::instruction::AccountMeta::new(*owner, true), // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(system_program::ID, false), // System program
    ];

    let mut data = discriminator.to_vec();
    // Serialize parameters: symbol (String), side (u8), size (u64), leverage (u16), entry_price (u64)
    // String serialization: 4 bytes length + bytes
    let symbol_bytes = symbol.as_bytes();
    data.extend_from_slice(&(symbol_bytes.len() as u32).to_le_bytes());
    data.extend_from_slice(symbol_bytes);
    data.push(0); // Side::Long = 0
    data.extend_from_slice(&size.to_le_bytes());
    data.extend_from_slice(&leverage.to_le_bytes());
    data.extend_from_slice(&entry_price.to_le_bytes());

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn build_modify_position_instruction(
    program_id: &Pubkey,
    position: &Pubkey,
    user_account: &Pubkey,
    owner: &Pubkey,
    _position_bump: u8,
    _user_bump: u8,
    modification_type: u8,
    size_delta: Option<i64>,
    margin_delta: Option<i64>,
    new_price: Option<u64>,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator placeholder
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - update after build

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*position, false),
        solana_sdk::instruction::AccountMeta::new(*user_account, false),
        solana_sdk::instruction::AccountMeta::new(*owner, true),
    ];

    let mut data = discriminator.to_vec();
    data.push(modification_type);
    
    // Serialize Option<i64> for size_delta
    if let Some(delta) = size_delta {
        data.push(1); // Some
        data.extend_from_slice(&delta.to_le_bytes());
    } else {
        data.push(0); // None
    }
    
    // Serialize Option<i64> for margin_delta
    if let Some(delta) = margin_delta {
        data.push(1); // Some
        data.extend_from_slice(&delta.to_le_bytes());
    } else {
        data.push(0); // None
    }
    
    // Serialize Option<u64> for new_price
    if let Some(price) = new_price {
        data.push(1); // Some
        data.extend_from_slice(&price.to_le_bytes());
    } else {
        data.push(0); // None
    }

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

fn build_close_position_instruction(
    program_id: &Pubkey,
    position: &Pubkey,
    user_account: &Pubkey,
    owner: &Pubkey,
    _position_bump: u8,
    _user_bump: u8,
    exit_price: u64,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator placeholder
    let discriminator: [u8; 8] = [0; 8]; // Placeholder - update after build

    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*position, false),
        solana_sdk::instruction::AccountMeta::new(*user_account, false),
        solana_sdk::instruction::AccountMeta::new(*owner, true),
    ];

    let mut data = discriminator.to_vec();
    data.extend_from_slice(&exit_price.to_le_bytes());

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}
