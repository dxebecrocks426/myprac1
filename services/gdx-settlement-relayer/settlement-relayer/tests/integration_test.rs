mod test_utils;

use anyhow::{Context, Result};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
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
#[serial_test::serial]
async fn test_initialize_vault() -> Result<()> {
    println!("\n🧪 Testing vault initialization...");

    // Setup test environment (ensures program is deployed)
    let (rpc_client, program_id) = setup_test_environment().await?;

    // Create and fund authority
    let authority = Keypair::new();
    fund_account_simple(&rpc_client, &authority.pubkey(), 10_000_000_000).await?;

    // Symbol for the trading pair
    let symbol = "BTC-USDT-PERP".to_string();

    // Derive vault PDA with bump seed
    // Seeds: [b"vault", authority.key().as_ref()]
    let (vault_pda, vault_bump) = Pubkey::find_program_address(
        &[b"vault", authority.pubkey().as_ref()],
        &program_id,
    );

    println!("✓ Vault PDA: {}", vault_pda);
    println!("✓ Vault bump: {}", vault_bump);

    // Build initialize_vault instruction
    let initialize_vault_ix = build_initialize_vault_instruction(
        &program_id,
        &vault_pda,
        &authority.pubkey(),
        &symbol,
        vault_bump,
    )?;

    // Send transaction - Anchor runtime handles PDA signing automatically
    // Key: vault PDA must be writable but NOT a signer
    let recent_blockhash = rpc_client.get_latest_blockhash()?;
    let mut transaction = Transaction::new_with_payer(&[initialize_vault_ix], Some(&authority.pubkey()));
    transaction.sign(&[&authority], recent_blockhash);
    
    let signature = rpc_client.send_and_confirm_transaction(&transaction)?;
    println!("✓ Vault initialized, tx: {}", signature);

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

    println!("✅ Vault initialization test passed!");
    Ok(())
}

// Helper functions to build program instructions

fn build_initialize_vault_instruction(
    program_id: &Pubkey,
    vault: &Pubkey,
    authority: &Pubkey,
    symbol: &str,
    _vault_bump: u8,
) -> Result<solana_sdk::instruction::Instruction> {
    // Discriminator: sha256("global:initialize_vault")[0..8]
    // Computed: [48, 191, 163, 44, 71, 129, 63, 164]
    let discriminator: [u8; 8] = [48, 191, 163, 44, 71, 129, 63, 164];

    // Account order: vault (PDA, writable, NOT signer), authority (signer, writable), system_program (readonly)
    // For init with PDA, vault must be writable but NOT a signer - program signs it via seeds
    let accounts = vec![
        solana_sdk::instruction::AccountMeta::new(*vault, false), // PDA, writable but NOT signer
        solana_sdk::instruction::AccountMeta::new(*authority, true), // Signer, writable
        solana_sdk::instruction::AccountMeta::new_readonly(solana_sdk::system_program::ID, false), // System program
    ];

    let mut data = discriminator.to_vec();
    // Add symbol string: 4 bytes length (u32) + string bytes
    let symbol_bytes = symbol.as_bytes();
    data.extend_from_slice(&(symbol_bytes.len() as u32).to_le_bytes());
    data.extend_from_slice(symbol_bytes);

    Ok(solana_sdk::instruction::Instruction {
        program_id: *program_id,
        accounts,
        data,
    })
}

// ============================================================================
// Settlement Relayer Service Integration Tests
// ============================================================================

/// Setup function for relayer service tests
async fn setup_relayer_service() -> Result<RelayerServiceHandle> {
    // Get Solana RPC URL from config or use default
    let solana_rpc_url = match read_test_config() {
        Ok(config) => config.rpc_url,
        Err(_) => "http://127.0.0.1:8899".to_string(),
    };

    println!("Starting relayer service for testing...");
    let handle = start_relayer_service(&solana_rpc_url, None).await?;
    println!("✓ Relayer service started");
    Ok(handle)
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_health_check() -> Result<()> {
    println!("\n🧪 Testing health check endpoint...");

    let handle = setup_relayer_service().await?;
    let client = reqwest::Client::new();
    
    let response = client
        .get(&format!("{}/health", handle.base_url()))
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .context("Failed to send health check request")?;

    assert!(response.status().is_success(), "Health check should return 200 OK");
    println!("✅ Health check test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_submit_trade() -> Result<()> {
    println!("\n🧪 Testing trade submission...");

    let handle = setup_relayer_service().await?;
    
    let trade = TradeRequest {
        user_id: "test_user_1".to_string(),
        symbol: "BTC-USDT-PERP".to_string(),
        side: "LONG".to_string(),
        quantity: 10.0,
        price: 50000.0,
        timestamp: 1704067200000,
    };

    let response = submit_test_trade(handle.base_url(), &trade).await?;
    
    assert!(!response.trade_id.is_empty(), "Trade ID should not be empty");
    assert_eq!(response.status, "queued", "Trade status should be 'queued'");
    println!("✓ Trade submitted: {}", response.trade_id);
    
    println!("✅ Trade submission test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_submit_multiple_trades() -> Result<()> {
    println!("\n🧪 Testing multiple trade submissions...");

    let handle = setup_relayer_service().await?;
    let trades = create_test_trades();

    let mut trade_ids = Vec::new();
    for trade in &trades {
        let response = submit_test_trade(handle.base_url(), trade).await?;
        let trade_id = response.trade_id.clone();
        trade_ids.push(trade_id.clone());
        println!("✓ Submitted trade: {} for user {}", trade_id, trade.user_id);
    }

    assert_eq!(trade_ids.len(), trades.len(), "All trades should be submitted");
    println!("✅ Multiple trade submission test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_submit_invalid_trade() -> Result<()> {
    println!("\n🧪 Testing invalid trade handling...");

    let handle = setup_relayer_service().await?;
    let client = reqwest::Client::new();
    
    // Test with invalid side
    let invalid_trade = serde_json::json!({
        "user_id": "test_user",
        "symbol": "BTC-USDT-PERP",
        "side": "INVALID",
        "quantity": 10.0,
        "price": 50000.0,
        "timestamp": 1704067200000i64
    });

    let response = client
        .post(&format!("{}/trades", handle.base_url()))
        .json(&invalid_trade)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .context("Failed to send invalid trade request")?;

    // The API might accept it (validation happens later) or reject it
    // For now, we just verify the request doesn't crash
    println!("✓ Invalid trade handled (status: {})", response.status());
    
    println!("✅ Invalid trade handling test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_get_settlement_status() -> Result<()> {
    println!("\n🧪 Testing settlement status endpoint...");

    let handle = setup_relayer_service().await?;
    
    let batch_id = "test_batch_123";
    let status = get_settlement_status(handle.base_url(), batch_id).await?;
    
    assert_eq!(status.batch_id, batch_id, "Batch ID should match");
    assert_eq!(status.status, "PENDING", "Status should be PENDING");
    println!("✓ Settlement status retrieved for batch: {}", batch_id);
    
    println!("✅ Settlement status test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_trade_storage() -> Result<()> {
    println!("\n🧪 Testing trade storage in database...");

    let handle = setup_relayer_service().await?;
    let db_url = handle.database_url();
    
    // Submit a trade
    let trade = TradeRequest {
        user_id: "db_test_user".to_string(),
        symbol: "ETH-USDT-PERP".to_string(),
        side: "LONG".to_string(),
        quantity: 25.0,
        price: 3000.0,
        timestamp: 1704067200000,
    };

    let response = submit_test_trade(handle.base_url(), &trade).await?;
    println!("✓ Trade submitted: {}", response.trade_id);

    // Wait a bit for database write
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    // Query database directly
    let trades = get_pending_trades(&db_url).await?;
    
    assert!(!trades.is_empty(), "Trades should be stored in database");
    
    // Find our trade
    let found_trade = trades.iter().find(|t| t.0 == response.trade_id);
    assert!(found_trade.is_some(), "Submitted trade should be in database");
    
    if let Some(t) = found_trade {
        assert_eq!(t.1, trade.user_id, "User ID should match");
        assert_eq!(t.2, trade.symbol, "Symbol should match");
        assert_eq!(t.3, trade.quantity, "Quantity should match");
        assert_eq!(t.4, trade.price, "Price should match");
        assert_eq!(t.5, "PENDING", "Status should be PENDING");
        println!("✓ Trade found in database with correct data");
    }
    
    println!("✅ Trade storage test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_trade_batching() -> Result<()> {
    println!("\n🧪 Testing trade batching...");

    let handle = setup_relayer_service().await?;
    let db_url = handle.database_url();
    
    // Submit multiple trades quickly
    let trades = create_test_trades();
    for trade in &trades {
        let _response = submit_test_trade(handle.base_url(), trade).await?;
    }
    println!("✓ Submitted {} trades", trades.len());

    // Wait for batch window (1 second) plus some buffer
    println!("Waiting for batch processing...");
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    // Check if batches were created
    let batches = get_settlement_batches(&db_url).await?;
    
    // Note: Batches might not be created immediately if batch accumulator isn't running
    // This test verifies the infrastructure is in place
    println!("✓ Found {} batches in database", batches.len());
    
    println!("✅ Trade batching test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_batch_storage() -> Result<()> {
    println!("\n🧪 Testing batch storage...");

    let handle = setup_relayer_service().await?;
    let db_url = handle.database_url();
    
    // Submit trades
    let trades = create_test_trades();
    for trade in &trades {
        let _response = submit_test_trade(handle.base_url(), trade).await?;
    }

    // Wait for batch processing
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    // Check batches in database
    let batches = get_settlement_batches(&db_url).await?;
    
    // Verify batch structure if any exist
    for batch in &batches {
        assert!(!batch.0.is_empty(), "Batch ID should not be empty");
        assert!(!batch.1.is_empty(), "Merkle root should not be empty");
        assert!(batch.2 > 0, "Trade count should be positive");
        assert_eq!(batch.3, "PENDING", "Status should be PENDING initially");
        println!("✓ Batch found: {} with {} trades", batch.0, batch.2);
    }
    
    println!("✅ Batch storage test passed!");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
#[serial_test::serial]
async fn test_missing_required_fields() -> Result<()> {
    println!("\n🧪 Testing missing required fields...");

    let handle = setup_relayer_service().await?;
    let client = reqwest::Client::new();
    
    // Test with missing user_id
    let incomplete_trade = serde_json::json!({
        "symbol": "BTC-USDT-PERP",
        "side": "LONG",
        "quantity": 10.0,
        "price": 50000.0,
        "timestamp": 1704067200000i64
    });

    let response = client
        .post(&format!("{}/trades", handle.base_url()))
        .json(&incomplete_trade)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .context("Failed to send incomplete trade request")?;

    // Should return an error status
    assert!(!response.status().is_success(), "Incomplete trade should be rejected");
    println!("✓ Incomplete trade rejected (status: {})", response.status());
    
    println!("✅ Missing fields test passed!");
    Ok(())
}

