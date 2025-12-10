mod error;
mod pyth_client;
mod switchboard_client;
mod price_aggregator;
mod oracle_manager;
mod price_cache;
mod health_monitor;
mod database;
mod api;
mod websocket;

use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{info, error};
use rust_decimal_macros::dec;
use crate::oracle_manager::OracleManager;
use crate::pyth_client::PythClient;
use crate::switchboard_client::SwitchboardClient;
use crate::price_aggregator::PriceAggregator;
use crate::price_cache::PriceCache;
use crate::health_monitor::HealthMonitor;
use crate::database::Database;
use crate::api::create_router;
use crate::websocket::WebSocketManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("Starting Oracle Integration Service");
    
    // Initialize components
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    
    let pyth_client = Arc::new(PythClient::new(&rpc_url, 30));
    let switchboard_client = Arc::new(SwitchboardClient::new(&rpc_url, 30));
    let price_aggregator = Arc::new(PriceAggregator::new(100)); // 1% max deviation
    let oracle_manager = Arc::new(OracleManager::new(
        pyth_client.clone(),
        switchboard_client.clone(),
        price_aggregator.clone(),
    ));
    
    oracle_manager.initialize().await?;
    
    let database = Database::new().await?;
    let price_cache = PriceCache::new().await?;
    let health_monitor = Arc::new(HealthMonitor::new(30, dec!(5))); // 5% max jump
    
    // Start price update loop
    let oracle_manager_clone = oracle_manager.clone();
    let price_cache_clone = price_cache.clone();
    let health_monitor_clone = health_monitor.clone();
    tokio::spawn(async move {
        loop {
            // TODO: Fetch prices for all configured symbols
            // For now, this is a placeholder
            sleep(Duration::from_secs(1)).await;
        }
    });
    
    // Start API server
    let app = create_router(oracle_manager.clone(), database.clone(), price_cache.clone());
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    info!("API server listening on http://0.0.0.0:3000");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

