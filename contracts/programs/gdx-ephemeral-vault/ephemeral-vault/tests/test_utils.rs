use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_program::program_pack::Pack;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use spl_token::state::{Account as TokenAccount, Mint};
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
            "ephemeral_vault",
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

/// Create a test token mint (USDT-like)
pub async fn create_test_mint_simple(
    client: &RpcClient,
    payer: &Keypair,
    mint_authority: &Pubkey,
    decimals: u8,
) -> Result<Pubkey> {
    let mint = Keypair::new();
    let mint_rent = client.get_minimum_balance_for_rent_exemption(Mint::LEN)?;

    // Create mint account instruction
    let create_mint_ix = spl_token::instruction::initialize_mint(
        &spl_token::id(),
        &mint.pubkey(),
        mint_authority,
        None, // No freeze authority
        decimals,
    )?;

    // Create account for mint
    let create_account_ix = system_instruction::create_account(
        &payer.pubkey(),
        &mint.pubkey(),
        mint_rent,
        Mint::LEN as u64,
        &spl_token::id(),
    );

    // Build and send transaction
    let recent_blockhash = client.get_latest_blockhash()?;
    let mut transaction =
        Transaction::new_with_payer(&[create_account_ix, create_mint_ix], Some(&payer.pubkey()));
    transaction.sign(&[payer, &mint], recent_blockhash);

    client.send_and_confirm_transaction(&transaction)?;
    tokio::time::sleep(Duration::from_millis(500)).await;

    Ok(mint.pubkey())
}

/// Create or get associated token account
pub async fn get_or_create_token_account_simple(
    client: &RpcClient,
    payer: &Keypair,
    mint: &Pubkey,
    owner: &Pubkey,
) -> Result<Pubkey> {
    let token_account = spl_associated_token_account::get_associated_token_address(owner, mint);

    // Try to get account
    match client.get_account(&token_account) {
        Ok(_) => Ok(token_account),
        Err(_) => {
            // Account doesn't exist, create it
            let create_ix =
                spl_associated_token_account::instruction::create_associated_token_account(
                    &payer.pubkey(),
                    owner,
                    mint,
                    &spl_token::id(),
                );

            let recent_blockhash = client.get_latest_blockhash()?;
            let mut transaction = Transaction::new_with_payer(&[create_ix], Some(&payer.pubkey()));
            transaction.sign(&[payer], recent_blockhash);

            client.send_and_confirm_transaction(&transaction)?;
            tokio::time::sleep(Duration::from_millis(500)).await;

            Ok(token_account)
        }
    }
}

/// Mint tokens to a token account
pub async fn mint_tokens_simple(
    client: &RpcClient,
    payer: &Keypair,
    mint: &Pubkey,
    destination: &Pubkey,
    mint_authority: &Keypair,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    let mint_amount = amount * 10u64.pow(decimals as u32);

    let mint_ix = spl_token::instruction::mint_to(
        &spl_token::id(),
        mint,
        destination,
        &mint_authority.pubkey(),
        &[],
        mint_amount,
    )?;

    let recent_blockhash = client.get_latest_blockhash()?;
    let mut transaction = Transaction::new_with_payer(&[mint_ix], Some(&payer.pubkey()));
    transaction.sign(&[payer, mint_authority], recent_blockhash);

    client.send_and_confirm_transaction(&transaction)?;
    tokio::time::sleep(Duration::from_millis(500)).await;

    // Verify balance with retry logic
    for attempt in 0..20 {
        if let Ok(account_data) = client.get_account_data(destination) {
            if let Ok(token_account) = TokenAccount::unpack(&account_data) {
                if token_account.amount >= mint_amount {
                    return Ok(());
                }
            }
        }
        if attempt < 19 {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    anyhow::bail!("Failed to mint tokens - balance not updated")
}

/// Get token account balance with retry logic
pub async fn get_token_balance_simple(client: &RpcClient, token_account: &Pubkey) -> Result<u64> {
    for attempt in 0..20 {
        if let Ok(account_data) = client.get_account_data(token_account) {
            if let Ok(token_account) = TokenAccount::unpack(&account_data) {
                return Ok(token_account.amount);
            }
        }
        if attempt < 19 {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    anyhow::bail!("Failed to get token balance")
}



