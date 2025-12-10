use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::cors::{CorsLayer, AllowOrigin};
use axum::http::HeaderValue;
use crate::database::{Trade, Database};
use crate::settlement_monitor::SettlementMonitor;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct TradeRequest {
    pub user_id: String,
    pub symbol: String,
    pub side: String, // "LONG" | "SHORT"
    pub quantity: f64,
    pub price: f64,
    pub timestamp: i64,
    #[serde(default)]
    pub trade_id: Option<String>, // Optional trade_id from matching engine
}

#[derive(Serialize)]
pub struct TradeResponse {
    pub trade_id: String,
    pub status: String,
}

#[derive(Serialize)]
pub struct SettlementStatusResponse {
    pub batch_id: String,
    pub status: String,
    pub tx_signature: Option<String>,
    pub trade_count: u32,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct SettlementStatsResponse {
    pub total_settled: u64,
    pub success_rate: f64,
    pub avg_latency_ms: u64,
    pub pending_batches: u32,
    pub failed_batches: u32,
}

pub struct AppState {
    pub pending_trades: Arc<Mutex<Vec<Trade>>>,
    pub db: Arc<Database>,
    pub monitor: Arc<SettlementMonitor>,
}

pub async fn start_server(pending_trades: Arc<Mutex<Vec<Trade>>>, db: Arc<Database>, monitor: Arc<SettlementMonitor>) {
    let app_state = AppState {
        pending_trades,
        db,
        monitor,
    };
    
    // Configure CORS to allow requests from the frontend
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(
            HeaderValue::from_static("http://localhost:3000")
        ))
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
        ]);
    
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/trades", post(accept_trade))
        .route("/settlement/status/:batch_id", get(get_settlement_status))
        .route("/settlement/stats", get(get_settlement_stats))
        .layer(cors)
        .with_state(Arc::new(app_state));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}

async fn accept_trade(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<TradeRequest>,
) -> Result<Json<TradeResponse>, StatusCode> {
    // Use trade_id from payload if provided, otherwise generate UUID
    let trade_id = payload.trade_id.unwrap_or_else(|| Uuid::new_v4().to_string());
    
    let trade = Trade {
        id: trade_id.clone(),
        user_id: payload.user_id,
        symbol: payload.symbol,
        side: payload.side,
        quantity: payload.quantity,
        price: payload.price,
        timestamp: payload.timestamp,
        status: "PENDING".to_string(),
        created_at: chrono::Utc::now(),
    };

    // Save to database first
    if let Err(e) = state.db.save_pending_trade(&trade).await {
        eprintln!("Failed to save trade to database: {}", e);
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    // Add to pending trades (in-memory queue)
    let mut trades = state.pending_trades.lock().await;
    trades.push(trade.clone());

    Ok(Json(TradeResponse {
        trade_id: trade_id,
        status: "queued".to_string(),
    }))
}

async fn get_settlement_status(
    axum::extract::Path(batch_id): axum::extract::Path<String>,
) -> Result<Json<SettlementStatusResponse>, StatusCode> {
    // TODO: Query database for batch status
    Ok(Json(SettlementStatusResponse {
        batch_id,
        status: "PENDING".to_string(),
        tx_signature: None,
        trade_count: 0,
        created_at: chrono::Utc::now().to_rfc3339(),
    }))
}

async fn get_settlement_stats(
    State(state): State<Arc<AppState>>,
) -> Result<Json<SettlementStatsResponse>, StatusCode> {
    match state.monitor.get_settlement_stats().await {
        Ok(stats) => Ok(Json(SettlementStatsResponse {
            total_settled: stats.total_settled,
            success_rate: stats.success_rate,
            avg_latency_ms: stats.avg_latency_ms,
            pending_batches: stats.pending_batches,
            failed_batches: stats.failed_batches,
        })),
        Err(e) => {
            eprintln!("Failed to get settlement stats: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

