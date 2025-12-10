use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use std::fs;
use std::process::Command;
use std::time::Duration;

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
            "position_management",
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


