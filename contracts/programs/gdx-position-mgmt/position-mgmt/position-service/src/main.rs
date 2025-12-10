mod position_manager;
mod margin_calculator;
mod pnl_tracker;
mod position_monitor;
mod oracle_client;
mod database;
mod api;
mod websocket;
mod error;

use std::sync::Arc;
use tracing::{info, error};
use tokio::sync::RwLock;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("position_service=debug,info")
        .init();

    info!("Starting Position Management Service");

    // Initialize database
    let db = database::Database::new().await?;
    info!("Database initialized");

    // Initialize components
    let margin_calc = margin_calculator::MarginCalculator::new();
    let pnl_tracker = pnl_tracker::PnLTracker::new();
    let oracle_client = oracle_client::OracleClient::new().await?;
    let position_manager = position_manager::PositionManager::new(
        db.clone(),
        margin_calc.clone(),
        pnl_tracker.clone(),
    );

    // Position cache for monitoring
    let position_cache: Arc<RwLock<dashmap::DashMap<String, database::Position>>> = 
        Arc::new(RwLock::new(dashmap::DashMap::new()));

    // Start position monitor
    let monitor_handle = {
        let monitor = position_monitor::PositionMonitor::new(
            db.clone(),
            oracle_client.clone(),
            position_cache.clone(),
            pnl_tracker.clone(),
        );
        tokio::spawn(async move {
            monitor.start().await;
        })
    };

    // Start API server
    let api_handle = {
        let manager = position_manager.clone();
        let cache = position_cache.clone();
        tokio::spawn(async move {
            api::start_server(manager, cache).await;
        })
    };

    info!("Position Management Service started");

    // Wait for shutdown signal
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
        _ = monitor_handle => {
            error!("Position monitor stopped unexpectedly");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
    }

    info!("Shutting down Position Management Service");
    Ok(())
}

