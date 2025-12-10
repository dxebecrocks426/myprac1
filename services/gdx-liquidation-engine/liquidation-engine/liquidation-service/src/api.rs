use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::collections::HashMap;
use uuid::Uuid;
use crate::database::Database;

#[derive(Serialize)]
pub struct PendingLiquidation {
    pub position_id: String,
    pub margin_ratio: String,
    pub priority_score: String,
}

#[derive(Serialize)]
pub struct LiquidationHistory {
    pub liquidations: Vec<serde_json::Value>,
}

#[derive(Serialize)]
pub struct InsuranceFundStatus {
    pub balance: String,
    pub utilization_ratio: String,
    pub health_status: String,
}

pub async fn start_server(db: Arc<Database>) {
    let app = Router::new()
        .route("/liquidations/pending", get(get_pending_liquidations))
        .route("/liquidations/history", get(get_liquidation_history))
        .route("/liquidations/:id", get(get_liquidation))
        .route("/insurance-fund/status", get(get_insurance_fund_status))
        .route("/liquidators/stats", get(get_liquidator_stats))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_pending_liquidations(
    State(db): State<Arc<Database>>,
    Query(_params): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // Get queued liquidations from database
    match db.get_next_queued_liquidation().await {
        Ok(Some(queued)) => {
            Ok(Json(serde_json::json!({
                "positions": [{
                    "position_id": queued.position_id.to_string(),
                    "margin_ratio": queued.margin_ratio.to_string(),
                    "priority_score": queued.priority_score.to_string(),
                }]
            })))
        }
        Ok(None) => Ok(Json(serde_json::json!({
            "positions": []
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_liquidation_history(
    State(db): State<Arc<Database>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = params.get("limit")
        .and_then(|s| s.parse::<i64>().ok());
    let liquidator = params.get("liquidator").map(|s| s.as_str());
    let symbol = params.get("symbol").map(|s| s.as_str());

    match db.get_liquidations_history(limit, liquidator, symbol).await {
        Ok(liquidations) => Ok(Json(serde_json::json!({
            "liquidations": liquidations
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_liquidation(
    State(db): State<Arc<Database>>,
    Path(liquidation_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let id = Uuid::parse_str(&liquidation_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    match db.get_liquidation(id).await {
        Ok(Some(liquidation)) => Ok(Json(serde_json::json!({
            "liquidation": liquidation
        }))),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_insurance_fund_status(
    State(_db): State<Arc<Database>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Get actual insurance fund status
    Ok(Json(serde_json::json!({
        "balance": "0",
        "utilization_ratio": "0",
        "health_status": "HEALTHY"
    })))
}

async fn get_liquidator_stats(
    State(_db): State<Arc<Database>>,
    Query(_params): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Implement liquidator stats query
    Ok(Json(serde_json::json!({
        "liquidators": []
    })))
}

