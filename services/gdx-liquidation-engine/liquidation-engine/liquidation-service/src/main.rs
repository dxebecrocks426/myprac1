mod liquidation_engine;
mod liquidation_queue;
mod liquidation_executor;
mod insurance_fund;
mod liquidator_rewards;
mod position_scanner;
mod database;
mod api;
mod websocket;
mod error;

use std::sync::Arc;
use tracing::{info, error};
use solana_client::rpc_client::RpcClient;
use solana_sdk::signature::Keypair;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("liquidation_service=debug,info")
        .init();

    info!("Starting Liquidation Engine Service");

    // Initialize database
    let db = database::Database::new().await?;
    info!("Database initialized");

    // Initialize components
    let liquidation_queue = Arc::new(liquidation_queue::LiquidationQueue::new(db.clone()));
    let position_scanner = Arc::new(position_scanner::PositionScanner::new(
        db.clone(),
        liquidation_queue.clone(),
    ));
    let insurance_fund = Arc::new(insurance_fund::InsuranceFund::new(db.clone()));

    // Initialize Solana client
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8899".to_string());
    let rpc_client = Arc::new(RpcClient::new(rpc_url));

    // Load liquidator keypair
    let liquidator_keypair_path = std::env::var("LIQUIDATOR_KEYPAIR_PATH")
        .unwrap_or_else(|_| "liquidator-keypair.json".to_string());
    let keypair_bytes = std::fs::read(&liquidator_keypair_path)
        .unwrap_or_else(|_| vec![]); // Create empty keypair if file doesn't exist
    let liquidator_keypair = if keypair_bytes.is_empty() {
        Arc::new(Keypair::new()) // Generate new keypair for testing
    } else {
        Arc::new(Keypair::from_bytes(&keypair_bytes)?)
    };

    let program_id: solana_sdk::pubkey::Pubkey = "LiqEng111111111111111111111111111111111"
        .parse()
        .unwrap();

    let liquidation_executor = Arc::new(liquidation_executor::LiquidationExecutor::new(
        rpc_client,
        liquidator_keypair,
        program_id,
    ));

    // Initialize liquidation engine
    let engine = liquidation_engine::LiquidationEngine::new(
        position_scanner,
        liquidation_queue,
        liquidation_executor,
        insurance_fund,
    );

    // Start API server
    let api_handle = {
        let db_clone = db.clone();
        tokio::spawn(async move {
            api::start_server(db_clone).await;
        })
    };

    // Start liquidation engine
    let engine_handle = tokio::spawn(async move {
        engine.monitor_loop().await
    });

    info!("Liquidation Engine Service started");

    // Wait for shutdown signal
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
        _ = engine_handle => {
            error!("Liquidation engine stopped unexpectedly");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
    }

    info!("Shutting down Liquidation Engine Service");
    Ok(())
}

