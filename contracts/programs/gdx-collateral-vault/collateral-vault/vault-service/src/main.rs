mod api;
mod balance_tracker;
mod cpi_manager;
mod database;
mod error;
mod transaction_builder;
mod vault_manager;
mod vault_monitor;
mod websocket;

use anchor_client::{Client, Program};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{error, info};

use crate::api::create_router;
use crate::balance_tracker::BalanceTracker;
use crate::database::Database;
use crate::vault_manager::VaultManager;
use crate::vault_monitor::VaultMonitor;
use crate::websocket::WebSocketManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    info!("Starting Collateral Vault Management Service");

    // Initialize components
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string());

    let rpc_client = Arc::new(RpcClient::new(rpc_url.clone()));

    // TODO: Initialize Anchor program client
    let program_id = Pubkey::from_str("CollVault111111111111111111111111111111111")
        .map_err(|e| anyhow::anyhow!("Invalid program ID: {}", e))?;

    // TODO: Initialize Anchor program client properly
    // For now, this is a placeholder - actual implementation would require:
    // let wallet = read_keypair_file(...)?;
    // let client = Client::new_with_options(...);
    // let program = client.program(program_id);
    // This is a compilation placeholder - needs proper implementation
    // For now, we'll use a dummy program that will need to be properly initialized
    // let program: Arc<Program> = Arc::new(...);

    let database = Database::new().await?;

    // TODO: Properly initialize vault_manager with actual program
    // For now, using placeholder - this will need proper Anchor client setup
    // let vault_manager = Arc::new(VaultManager::new(
    //     database.clone(),
    //     rpc_client.clone(),
    //     program.clone(),
    // ));

    // Placeholder vault_manager - needs proper initialization
    let vault_manager = Arc::new(VaultManager::new(
        database.clone(),
        rpc_client.clone(),
        // TODO: Add program initialization
    ));
    let balance_tracker = Arc::new(BalanceTracker::new(database.clone(), rpc_client.clone()));
    let vault_monitor = Arc::new(VaultMonitor::new(database.clone()));
    let websocket_manager = Arc::new(WebSocketManager::new());

    // Start balance tracking loop
    let balance_tracker_clone = balance_tracker.clone();
    tokio::spawn(async move {
        loop {
            // TODO: Track balances for all vaults
            sleep(Duration::from_secs(10)).await;
        }
    });

    // Start vault monitoring loop
    let vault_monitor_clone = vault_monitor.clone();
    tokio::spawn(async move {
        loop {
            if let Err(e) = vault_monitor_clone.monitor_all_vaults().await {
                error!("Vault monitoring error: {:?}", e);
            }
            sleep(Duration::from_secs(60)).await;
        }
    });

    // Start API server
    let app = create_router(
        vault_manager.clone(),
        balance_tracker.clone(),
        vault_monitor.clone(),
        database.clone(),
    );
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    info!("API server listening on http://0.0.0.0:3000");

    axum::serve(listener, app).await?;

    Ok(())
}

use std::str::FromStr;
