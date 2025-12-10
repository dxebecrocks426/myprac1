use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use crate::oracle_manager::OracleManager;
use crate::database::Database;
use crate::price_cache::PriceCache;

#[derive(Serialize)]
pub struct PriceResponse {
    pub symbol: String,
    pub price: String,
    pub confidence: String,
    pub timestamp: i64,
    pub sources: Vec<String>,
}

#[derive(Serialize)]
pub struct PricesResponse {
    pub prices: Vec<PriceResponse>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub sources: Vec<SourceHealth>,
    pub overall_health: String,
}

#[derive(Serialize)]
pub struct SourceHealth {
    pub source: String,
    pub status: String,
}

pub fn create_router(
    oracle_manager: Arc<OracleManager>,
    database: Arc<Database>,
    price_cache: Arc<PriceCache>,
) -> Router {
    Router::new()
        .route("/oracle/price/:symbol", get(get_price))
        .route("/oracle/prices", get(get_all_prices))
        .route("/oracle/history/:symbol", get(get_history))
        .route("/oracle/sources/:symbol", get(get_sources))
        .route("/oracle/health", get(get_health))
        .with_state(AppState {
            oracle_manager,
            database,
            price_cache,
        })
}

#[derive(Clone)]
struct AppState {
    oracle_manager: Arc<OracleManager>,
    database: Arc<Database>,
    price_cache: Arc<PriceCache>,
}

async fn get_price(
    Path(symbol): Path<String>,
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<PriceResponse>, StatusCode> {
    match state.oracle_manager.get_price(&symbol).await {
        Ok(consensus_price) => {
            Ok(Json(PriceResponse {
                symbol,
                price: consensus_price.price.to_string(),
                confidence: consensus_price.confidence.to_string(),
                timestamp: consensus_price.timestamp,
                sources: consensus_price.sources.iter()
                    .map(|s| format!("{:?}", s))
                    .collect(),
            }))
        }
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn get_all_prices(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<PricesResponse>, StatusCode> {
    let symbols = state.oracle_manager.get_symbols().await;
    let mut prices = Vec::new();
    
    for symbol in symbols {
        if let Ok(consensus_price) = state.oracle_manager.get_price(&symbol).await {
            prices.push(PriceResponse {
                symbol: symbol.clone(),
                price: consensus_price.price.to_string(),
                confidence: consensus_price.confidence.to_string(),
                timestamp: consensus_price.timestamp,
                sources: consensus_price.sources.iter()
                    .map(|s| format!("{:?}", s))
                    .collect(),
            });
        }
    }
    
    Ok(Json(PricesResponse { prices }))
}

#[derive(Deserialize)]
struct HistoryQuery {
    start_time: Option<String>,
    end_time: Option<String>,
    limit: Option<i64>,
}

async fn get_history(
    Path(symbol): Path<String>,
    Query(params): Query<HistoryQuery>,
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Parse start_time and end_time from params
    match state.database.get_price_history(&symbol, None, None, params.limit).await {
        Ok(history) => {
            let json_history: Vec<serde_json::Value> = history.iter().map(|record| {
                json!({
                    "symbol": record.symbol,
                    "timestamp": record.timestamp.to_rfc3339(),
                    "price": record.price.to_string(),
                    "confidence": record.confidence.as_ref().map(|c| c.to_string()),
                    "source": record.source,
                })
            }).collect();
            Ok(Json(json!(json_history)))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_sources(
    Path(symbol): Path<String>,
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Get prices from all sources separately
    Ok(Json(json!({
        "symbol": symbol,
        "sources": []
    })))
}

async fn get_health(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<HealthResponse>, StatusCode> {
    let pyth_health = state.oracle_manager.check_source_health("PYTH").await;
    let switchboard_health = state.oracle_manager.check_source_health("SWITCHBOARD").await;
    
    let sources = vec![
        SourceHealth {
            source: "PYTH".to_string(),
            status: format!("{:?}", pyth_health),
        },
        SourceHealth {
            source: "SWITCHBOARD".to_string(),
            status: format!("{:?}", switchboard_health),
        },
    ];
    
    use crate::oracle_manager::HealthStatus;
    let overall_health = if pyth_health == HealthStatus::Healthy ||
        switchboard_health == HealthStatus::Healthy {
        "HEALTHY".to_string()
    } else {
        "DEGRADED".to_string()
    };
    
    Ok(Json(HealthResponse {
        sources,
        overall_health,
    }))
}

