mod session_manager;
mod key_manager;
mod delegation_manager;
mod auto_deposit;
mod vault_monitor;
mod transaction_signer;
mod database;
mod api;
mod websocket;
mod error;

use std::sync::Arc;
use tracing::{info, error};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("vault_service=debug,info")
        .init();

    info!("Starting Ephemeral Vault Service");

    // Initialize database
    let db = database::Database::new().await?;
    info!("Database initialized");

    // Initialize key manager
    let key_manager = Arc::new(key_manager::KeyManager::new());

    // Initialize session manager
    let session_manager = Arc::new(session_manager::SessionManager::new(
        db.clone(),
        key_manager.clone(),
    ));

    // Initialize Solana client
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8899".to_string());
    let rpc_client = Arc::new(RpcClient::new(rpc_url));

    let program_id: Pubkey = "EphVlt111111111111111111111111111111111"
        .parse()
        .unwrap();

    // Initialize delegation manager
    let delegation_manager = Arc::new(delegation_manager::DelegationManager::new(
        rpc_client.clone(),
        program_id,
    ));

    // Initialize auto-deposit calculator
    let auto_deposit = Arc::new(auto_deposit::AutoDepositCalculator::new(
        rpc_client.clone(),
    ));

    // Initialize vault monitor
    let vault_monitor = Arc::new(vault_monitor::VaultMonitor::new(db.clone()));

    // Initialize transaction signer
    let transaction_signer = Arc::new(transaction_signer::TransactionSigner::new(
        rpc_client.clone(),
    ));

    // Start session manager cleanup loop
    let session_manager_clone = session_manager.clone();
    tokio::spawn(async move {
        session_manager_clone.start().await;
    });

    // Start vault monitor
    let vault_monitor_clone = vault_monitor.clone();
    tokio::spawn(async move {
        vault_monitor_clone.start().await;
    });

    // Start API server
    let api_handle = tokio::spawn(async move {
        api::start_server(
            db.clone(),
            session_manager.clone(),
            delegation_manager.clone(),
            auto_deposit.clone(),
        ).await;
    });

    info!("Ephemeral Vault Service started");

    // Wait for shutdown signal
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
    }

    info!("Shutting down Ephemeral Vault Service");
    Ok(())
}

