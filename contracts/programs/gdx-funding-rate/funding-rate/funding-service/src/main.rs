mod funding_calculator;
mod oracle_manager;
mod rate_aggregator;
mod payment_distributor;
mod history_manager;
mod database;
mod redis_cache;
mod api;
mod websocket;
mod error;

use std::sync::Arc;
use tracing::{info, error};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("funding_service=debug,info")
        .init();

    info!("Starting Funding Rate Calculation Service");

    // Initialize database
    let db = database::Database::new().await?;
    info!("Database initialized");

    // Initialize Redis cache
    let redis_cache = redis_cache::RedisCache::new().await?;
    info!("Redis cache initialized");

    // Initialize oracle manager
    let oracle_manager = Arc::new(oracle_manager::OracleManager::new());

    // Initialize history manager
    let history_manager = Arc::new(history_manager::HistoryManager::new(db.clone()));

    // Get symbols from environment or use defaults
    let symbols: Vec<String> = env::var("FUNDING_SYMBOLS")
        .unwrap_or_else(|_| "BTC/USDT,ETH/USDT,SOL/USDT".to_string())
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    // Initialize funding rate calculator
    let funding_calculator = Arc::new(funding_calculator::FundingRateCalculator::new(
        db.clone(),
        oracle_manager.clone(),
        redis_cache.clone(),
        symbols.clone(),
    ));

    // Initialize rate aggregator
    let rate_aggregator = Arc::new(rate_aggregator::RateAggregator::new(db.clone()));

    // Initialize payment distributor
    let payment_distributor = Arc::new(payment_distributor::PaymentDistributor::new(db.clone()));

    // Start 1-second calculation loop
    let calculator_clone = funding_calculator.clone();
    tokio::spawn(async move {
        calculator_clone.start().await;
    });

    // Start hourly aggregation (placeholder - would need proper integration)
    // let aggregator_clone = rate_aggregator.clone();
    // tokio::spawn(async move {
    //     aggregator_clone.start(/* get_samples_fn */).await;
    // });

    // Start hourly payment distribution (placeholder - would need proper integration)
    // let distributor_clone = payment_distributor.clone();
    // tokio::spawn(async move {
    //     distributor_clone.start(/* get_positions_fn */).await;
    // });

    // Start API server
    let api_handle = tokio::spawn(async move {
        api::start_server(
            db.clone(),
            redis_cache.clone(),
            history_manager.clone(),
        ).await;
    });

    info!("Funding Rate Calculation Service started");

    // Wait for shutdown signal
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
    }

    info!("Shutting down Funding Rate Calculation Service");
    Ok(())
}

