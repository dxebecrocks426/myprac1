use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::fs;
use std::process::{Command, Child};
use std::time::Duration;
use std::path::PathBuf;
use tempfile::TempDir;
use std::env;

/// Test configuration loaded from config.json
#[derive(Debug, Deserialize, Serialize)]
pub struct TestConfig {
    pub program_id: String,
    pub rpc_url: String,
}

/// Read test configuration from config.json
pub fn read_test_config() -> Result<TestConfig> {
    let config_path = "config.json";
    let config_str = fs::read_to_string(config_path).with_context(|| {
        format!(
            "Failed to read config file: {}. Make sure config.json exists in the tests directory.",
            config_path
        )
    })?;

    let config: TestConfig = serde_json::from_str(&config_str)
        .context("Failed to parse config.json. Ensure it has 'program_id' and 'rpc_url' fields.")?;

    Ok(config)
}

/// Check if program is deployed on the validator
pub fn is_program_deployed(client: &RpcClient, program_id: &Pubkey) -> bool {
    client.get_account(program_id).is_ok()
}

/// Deploy the program using anchor deploy
pub fn deploy_program() -> Result<()> {
    // Try to read config to get RPC URL
    let rpc_url = match read_test_config() {
        Ok(config) => config.rpc_url,
        Err(_) => "http://127.0.0.1:8899".to_string(),
    };

    println!("Deploying program to: {}", rpc_url);

    let output = Command::new("anchor")
        .args([
            "deploy",
            "--program-name",
            "settlement_relayer",
            "--provider.cluster",
            &rpc_url,
        ])
        .output()
        .context(
            "Failed to execute 'anchor deploy'. Make sure Anchor CLI is installed and in PATH.",
        )?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        // Ignore IDL creation errors as they're non-critical
        if !stderr.contains("Error creating IDL") && !stderr.contains("Program confirmed") {
            anyhow::bail!("Failed to deploy program: {}", stderr);
        }
    }

    Ok(())
}

/// Ensure program is deployed, deploying if necessary
pub async fn ensure_program_deployed(client: &RpcClient, program_id: &Pubkey) -> Result<()> {
    if !is_program_deployed(client, program_id) {
        println!("Program not deployed, deploying...");
        deploy_program()?;

        // Wait a bit for deployment to complete
        tokio::time::sleep(Duration::from_secs(2)).await;

        // Verify deployment
        if !is_program_deployed(client, program_id) {
            anyhow::bail!("Program deployment failed or program ID mismatch");
        }
        println!("✓ Program deployed successfully");
    } else {
        println!("✓ Program already deployed");
    }

    Ok(())
}

/// Fund an account with SOL using retry logic
pub async fn fund_account_simple(client: &RpcClient, pubkey: &Pubkey, amount: u64) -> Result<()> {
    // Get balance before airdrop
    let balance_before = client.get_balance(pubkey).unwrap_or(0);

    // Request airdrop
    let airdrop_signature = client
        .request_airdrop(pubkey, amount)
        .context("Failed to request airdrop. Make sure localnet is running.")?;

    // Wait for confirmation
    client.confirm_transaction(&airdrop_signature)?;
    tokio::time::sleep(Duration::from_millis(1500)).await;

    // Retry getting balance until it increases
    for attempt in 0..20 {
        let balance = client.get_balance(pubkey)?;
        if balance >= balance_before + amount {
            return Ok(());
        }
        if attempt < 19 {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    let final_balance = client.get_balance(pubkey)?;
    if final_balance < balance_before + amount {
        anyhow::bail!(
            "Failed to fund account. Balance: {}, Expected: {}",
            final_balance,
            balance_before + amount
        );
    }

    Ok(())
}

// ============================================================================
// Settlement Relayer Service Test Utilities
// ============================================================================

/// Trade request structure matching the API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeRequest {
    pub user_id: String,
    pub symbol: String,
    pub side: String, // "LONG" | "SHORT"
    pub quantity: f64,
    pub price: f64,
    pub timestamp: i64,
}

/// Trade response structure matching the API
#[derive(Debug, Deserialize)]
pub struct TradeResponse {
    pub trade_id: String,
    pub status: String,
}

/// Settlement status response structure
#[derive(Debug, Deserialize)]
pub struct SettlementStatusResponse {
    pub batch_id: String,
    pub status: String,
    pub tx_signature: Option<String>,
    pub trade_count: u32,
    pub created_at: String,
}

/// Relayer service handle for test lifecycle management
pub struct RelayerServiceHandle {
    process: Child,
    pub base_url: String,
    pub db_path: PathBuf,
    _temp_dir: TempDir, // Keep temp dir alive
}

impl RelayerServiceHandle {
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
    
    pub fn database_url(&self) -> String {
        format!("sqlite:{}", self.db_path.to_str().unwrap())
    }
}

impl Drop for RelayerServiceHandle {
    fn drop(&mut self) {
        // Try to kill the process gracefully
        if let Err(e) = self.process.kill() {
            eprintln!("Warning: Failed to kill relayer process: {}", e);
        }
        // Wait for process to exit
        let _ = self.process.wait();
    }
}

/// Start the relayer service for testing
pub async fn start_relayer_service(
    solana_rpc_url: &str,
    database_url: Option<&str>,
) -> Result<RelayerServiceHandle> {
    // Create temporary directory for test database
    let temp_dir = tempfile::tempdir().context("Failed to create temp directory")?;
    let db_path = temp_dir.path().join("test_relayer.db");
    
    // Ensure parent directory exists and create empty database file
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).context("Failed to create database parent directory")?;
    }
    // Touch the file to ensure it exists
    std::fs::File::create(&db_path).context("Failed to create database file")?;
    
    // Use absolute path for SQLite (clone before canonicalize since it consumes)
    let db_path_for_canonical = db_path.clone();
    let db_path_backup = db_path.clone();
    let db_path_str = match db_path_for_canonical.canonicalize() {
        Ok(canonical) => canonical,
        Err(_) => db_path_backup,
    }
    .to_str()
    .unwrap()
    .to_string();
    
    let db_url = database_url.map(|s| s.to_string()).unwrap_or_else(|| {
        format!("sqlite:{}", db_path_str)
    });

    // Find relayer-service directory (from tests/ directory, go up to settlement-relayer, then to relayer-service)
    let relayer_service_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("relayer-service");

    if !relayer_service_dir.exists() {
        anyhow::bail!("Relayer service directory not found: {:?}", relayer_service_dir);
    }

    // Build the service first (if not already built)
    println!("Building relayer service...");
    let build_output = Command::new("cargo")
        .args(["build", "--quiet", "--release"])
        .current_dir(&relayer_service_dir)
        .output()
        .context("Failed to build relayer service")?;
    
    if !build_output.status.success() {
        let stderr = String::from_utf8_lossy(&build_output.stderr);
        anyhow::bail!("Failed to build relayer service: {}", stderr);
    }
    
    // Find the binary path
    let binary_path = relayer_service_dir
        .join("target")
        .join("release")
        .join("relayer-service");
    
    if !binary_path.exists() {
        anyhow::bail!("Binary not found at {:?}", binary_path);
    }
    
    // Start the service process using the built binary
    println!("Starting relayer service binary...");
    let mut process = Command::new(&binary_path)
        .current_dir(&relayer_service_dir)
        .env("SOLANA_RPC_URL", solana_rpc_url)
        .env("DATABASE_URL", &db_url)
        .env("RUST_LOG", "error") // Reduce noise in test output
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .context("Failed to start relayer service")?;
    
    // Give it a moment to start and check if it crashed immediately
    tokio::time::sleep(Duration::from_millis(500)).await;
    if let Ok(Some(status)) = process.try_wait() {
        // Process exited, read stderr to see why
        let mut stderr = String::new();
        if let Some(mut stderr_handle) = process.stderr.take() {
            use std::io::Read;
            let _ = std::io::BufReader::new(stderr_handle).read_to_string(&mut stderr);
        }
        anyhow::bail!("Relayer service exited immediately with status {:?}. Stderr: {}", status, stderr);
    }

    let base_url = "http://localhost:8080".to_string();

    // Wait for service to be ready
    wait_for_service_ready(&base_url).await?;

    Ok(RelayerServiceHandle {
        process,
        base_url,
        db_path: db_path.clone(),
        _temp_dir: temp_dir,
    })
}

/// Wait for relayer service to be ready by polling health endpoint
pub async fn wait_for_service_ready(base_url: &str) -> Result<()> {
    let client = reqwest::Client::new();
    let health_url = format!("{}/health", base_url);

    // Wait up to 60 seconds (cargo run can take time to compile)
    for attempt in 0..120 {
        match client.get(&health_url).timeout(Duration::from_secs(2)).send().await {
            Ok(response) if response.status().is_success() => {
                println!("✓ Relayer service is ready");
                return Ok(());
            }
            Err(_e) if attempt % 10 == 0 => {
                // Print progress every 2 seconds
                println!("Waiting for service... (attempt {}/120)", attempt + 1);
            }
            _ => {}
        }
        if attempt < 119 {
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    anyhow::bail!("Relayer service failed to start within 60 second timeout");
}

/// Submit a trade to the relayer service
pub async fn submit_test_trade(
    base_url: &str,
    trade: &TradeRequest,
) -> Result<TradeResponse> {
    let client = reqwest::Client::new();
    let url = format!("{}/trades", base_url);

    let response = client
        .post(&url)
        .json(trade)
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .context("Failed to send trade request")?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        anyhow::bail!("Trade submission failed with status {}: {}", status, text);
    }

    let trade_response: TradeResponse = response
        .json()
        .await
        .context("Failed to parse trade response")?;

    Ok(trade_response)
}

/// Get settlement status for a batch
pub async fn get_settlement_status(
    base_url: &str,
    batch_id: &str,
) -> Result<SettlementStatusResponse> {
    let client = reqwest::Client::new();
    let url = format!("{}/settlement/status/{}", base_url, batch_id);

    let response = client
        .get(&url)
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .context("Failed to get settlement status")?;

    if !response.status().is_success() {
        anyhow::bail!("Failed to get settlement status: {}", response.status());
    }

    let status: SettlementStatusResponse = response
        .json()
        .await
        .context("Failed to parse settlement status")?;

    Ok(status)
}

/// Create sample test trades
pub fn create_test_trades() -> Vec<TradeRequest> {
    let base_timestamp = 1704067200000i64; // Base timestamp
    
    vec![
        TradeRequest {
            user_id: "user1".to_string(),
            symbol: "BTC-USDT-PERP".to_string(),
            side: "LONG".to_string(),
            quantity: 10.0,
            price: 50000.0,
            timestamp: base_timestamp,
        },
        TradeRequest {
            user_id: "user1".to_string(),
            symbol: "BTC-USDT-PERP".to_string(),
            side: "SHORT".to_string(),
            quantity: 5.0,
            price: 50100.0,
            timestamp: base_timestamp + 100,
        },
        TradeRequest {
            user_id: "user2".to_string(),
            symbol: "BTC-USDT-PERP".to_string(),
            side: "LONG".to_string(),
            quantity: 20.0,
            price: 50050.0,
            timestamp: base_timestamp + 200,
        },
        TradeRequest {
            user_id: "user1".to_string(),
            symbol: "ETH-USDT-PERP".to_string(),
            side: "LONG".to_string(),
            quantity: 100.0,
            price: 3000.0,
            timestamp: base_timestamp + 300,
        },
        TradeRequest {
            user_id: "user2".to_string(),
            symbol: "ETH-USDT-PERP".to_string(),
            side: "SHORT".to_string(),
            quantity: 50.0,
            price: 3010.0,
            timestamp: base_timestamp + 400,
        },
    ]
}

/// Get all pending trades from database
pub async fn get_pending_trades(database_url: &str) -> Result<Vec<(String, String, String, f64, f64, String)>> {
    let pool = sqlx::SqlitePool::connect(database_url)
        .await
        .context("Failed to connect to database")?;

    let rows = sqlx::query_as::<_, (String, String, String, f64, f64, String)>(
        "SELECT id, user_id, symbol, quantity, price, status FROM pending_trades ORDER BY created_at"
    )
    .fetch_all(&pool)
    .await
    .context("Failed to query pending trades")?;

    Ok(rows)
}

/// Get all settlement batches from database
pub async fn get_settlement_batches(database_url: &str) -> Result<Vec<(String, String, i32, String)>> {
    let pool = sqlx::SqlitePool::connect(database_url)
        .await
        .context("Failed to connect to database")?;

    let rows = sqlx::query_as::<_, (String, String, i32, String)>(
        "SELECT batch_id, merkle_root, trade_count, status FROM settlement_batches ORDER BY created_at"
    )
    .fetch_all(&pool)
    .await
        .context("Failed to query settlement batches")?;

    Ok(rows)
}

