use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use dashmap::DashMap;
use uuid::Uuid;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromStr;
use crate::position_manager::PositionManager;
use crate::database::Position as DbPosition;

#[derive(Deserialize)]
pub struct OpenPositionRequest {
    pub symbol: String,
    pub side: String, // "LONG" | "SHORT"
    pub size: String, // Decimal as string
    pub leverage: u16,
    pub entry_price: String, // Decimal as string
}

#[derive(Serialize)]
pub struct OpenPositionResponse {
    pub position_id: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct ModifyPositionRequest {
    pub modification_type: String, // "INCREASE" | "DECREASE" | "ADD_MARGIN" | "REMOVE_MARGIN"
    pub size_delta: Option<String>,
    pub margin_delta: Option<String>,
    pub new_price: Option<String>,
}

#[derive(Serialize)]
pub struct PositionResponse {
    pub position: Position,
    pub unrealized_pnl: String,
    pub margin_ratio: String,
    pub liquidation_price: String,
}

pub async fn start_server(
    manager: Arc<PositionManager>,
    cache: Arc<RwLock<DashMap<String, DbPosition>>>,
) {
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/positions/open", post(open_position))
        .route("/positions/:id", get(get_position))
        .route("/positions/:id/modify", put(modify_position))
        .route("/positions/:id/close", delete(close_position))
        .route("/users/:id/positions", get(get_user_positions))
        .route("/positions/:id/pnl-history", get(get_pnl_history))
        .with_state((manager, cache));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}

async fn open_position(
    State((manager, _cache)): State<(Arc<PositionManager>, Arc<RwLock<DashMap<String, DbPosition>>>)>,
    Json(payload): Json<OpenPositionRequest>,
) -> Result<Json<OpenPositionResponse>, StatusCode> {
    let size = Decimal::from_str(&payload.size)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let entry_price = Decimal::from_str(&payload.entry_price)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // TODO: Get user_id from authentication
    let user_id = "user123"; // Placeholder
    
    match manager.open_position(
        user_id,
        &payload.symbol,
        &payload.side,
        size,
        payload.leverage,
        entry_price,
    ).await {
        Ok(position) => Ok(Json(OpenPositionResponse {
            position_id: position.id.to_string(),
            status: "opened".to_string(),
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_position(
    State((manager, _cache)): State<(Arc<PositionManager>, Arc<RwLock<DashMap<String, DbPosition>>>)>,
    Path(position_id): Path<String>,
) -> Result<Json<PositionResponse>, StatusCode> {
    let id = Uuid::parse_str(&position_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let position = manager.get_position(id).await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    
    // Get current mark price from cache (simplified)
    // In production, get from oracle
    let mark_price = Decimal::from(50000); // Placeholder
    
    // Calculate unrealized PnL
    let pnl_tracker = crate::pnl_tracker::PnLTracker::new();
    let unrealized_pnl = pnl_tracker.calculate_unrealized_pnl(
        position.side == "LONG",
        position.size.clone(),
        mark_price.clone(),
        position.entry_price.clone(),
    ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // Calculate margin ratio
    let margin_calc = crate::margin_calculator::MarginCalculator::new();
    let position_value = position.size.clone() * mark_price;
    let margin_ratio = margin_calc.calculate_margin_ratio(
        position.margin.clone(),
        unrealized_pnl.clone(),
        position_value,
    ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(PositionResponse {
        position,
        unrealized_pnl: unrealized_pnl.to_string(),
        margin_ratio: margin_ratio.to_string(),
        liquidation_price: position.liquidation_price.to_string(),
    }))
}

async fn modify_position(
    State((manager, _cache)): State<(Arc<PositionManager>, Arc<RwLock<DashMap<String, DbPosition>>>)>,
    Path(position_id): Path<String>,
    Json(payload): Json<ModifyPositionRequest>,
) -> Result<Json<PositionResponse>, StatusCode> {
    let id = Uuid::parse_str(&position_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let size_delta = payload.size_delta.and_then(|s| Decimal::from_str(&s).ok());
    let margin_delta = payload.margin_delta.and_then(|s| Decimal::from_str(&s).ok());
    let new_price = payload.new_price.and_then(|s| Decimal::from_str(&s).ok());
    
    match manager.modify_position(id, &payload.modification_type, size_delta, margin_delta, new_price).await {
        Ok(position) => {
            // Return simplified response
            Ok(Json(PositionResponse {
                position: position.clone(),
                unrealized_pnl: position.unrealized_pnl.to_string(),
                margin_ratio: "0".to_string(), // Placeholder
                liquidation_price: position.liquidation_price.to_string(),
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn close_position(
    State((manager, _cache)): State<(Arc<PositionManager>, Arc<RwLock<DashMap<String, DbPosition>>>)>,
    Path(position_id): Path<String>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let id = Uuid::parse_str(&position_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let exit_price = params.get("exit_price")
        .and_then(|s| Decimal::from_str(s).ok())
        .ok_or(StatusCode::BAD_REQUEST)?;
    
    match manager.close_position(id, exit_price).await {
        Ok(realized_pnl) => Ok(Json(serde_json::json!({
            "position_id": position_id,
            "realized_pnl": realized_pnl.to_string(),
            "status": "closed"
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_user_positions(
    State((manager, _cache)): State<(Arc<PositionManager>, Arc<RwLock<DashMap<String, DbPosition>>>)>,
    Path(user_id): Path<String>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let status = params.get("status").map(|s| s.as_str());
    
    match manager.get_user_positions(&user_id, status).await {
        Ok(positions) => Ok(Json(serde_json::json!({
            "positions": positions
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_pnl_history(
    State((_manager, _cache)): State<(Arc<PositionManager>, Arc<RwLock<DashMap<String, DbPosition>>>)>,
    Path(_position_id): Path<String>,
    Query(_params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Implement PnL history retrieval
    Ok(Json(serde_json::json!({
        "snapshots": []
    })))
}

