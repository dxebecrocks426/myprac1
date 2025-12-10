mod batch_accumulator;
mod net_position;
mod merkle_tree;
mod transaction_builder;
mod settlement_monitor;
mod database;
mod api;
mod error;

use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};
use crate::database::Trade;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if present
    dotenv::dotenv().ok();
    
    // Set default environment variables if not provided
    if std::env::var("SOLANA_RPC_URL").is_err() {
        std::env::set_var("SOLANA_RPC_URL", "http://127.0.0.1:8899");
    }
    if std::env::var("DATABASE_URL").is_err() {
        std::env::set_var("DATABASE_URL", "sqlite:./relayer.db");
    }
    
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("relayer_service=debug,info")
        .init();

    info!("Starting Settlement Relayer Service");

    // Initialize database
    let db = database::Database::new().await?;
    info!("Database initialized");

    // Initialize components
    let pending_trades: Arc<Mutex<Vec<Trade>>> = Arc::new(Mutex::new(Vec::new()));
    let tx_builder = Arc::new(transaction_builder::TransactionBuilder::new().await?);
    let batch_accumulator = batch_accumulator::BatchAccumulator::new(
        pending_trades.clone(),
        db.clone(),
        tx_builder.clone(),
    ).await;

    // Note: net_position_calc and merkle_builder are created inside BatchAccumulator
    // These are kept for potential future use
    let monitor = Arc::new(settlement_monitor::SettlementMonitor::new(db.clone()));

    // Start batch accumulator
    let accumulator_handle = {
        let accumulator = batch_accumulator.clone();
        tokio::spawn(async move {
            accumulator.start().await;
        })
    };

    // Start API server
    let api_handle = {
        let db_for_api = db.clone();
        let pending_trades_for_api = pending_trades.clone();
        let monitor_for_api = monitor.clone();
        tokio::spawn(async move {
            api::start_server(pending_trades_for_api, db_for_api, monitor_for_api).await;
        })
    };

    info!("Settlement Relayer Service started");

    // Wait for shutdown signal
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
        _ = accumulator_handle => {
            error!("Batch accumulator stopped unexpectedly");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
    }

    info!("Shutting down Settlement Relayer Service");
    Ok(())
}

