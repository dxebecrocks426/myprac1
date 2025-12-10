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
use chrono::{DateTime, Utc};
use crate::database::Database;
use crate::redis_cache::RedisCache;
use crate::history_manager::HistoryManager;
use crate::funding_calculator::FundingRate;

#[derive(Serialize)]
pub struct CurrentRateResponse {
    pub symbol: String,
    pub funding_rate: String,
    pub mark_price: String,
    pub index_price: String,
    pub premium_index: String,
    pub timestamp: i64,
}

#[derive(Serialize)]
pub struct HistoryResponse {
    pub rates: Vec<serde_json::Value>,
}

#[derive(Serialize)]
pub struct PaymentHistoryResponse {
    pub payments: Vec<serde_json::Value>,
}

#[derive(Serialize)]
pub struct StatsResponse {
    pub avg_rate: String,
    pub max_rate: String,
    pub min_rate: String,
    pub total_samples: usize,
}

#[derive(Serialize)]
pub struct NextPaymentResponse {
    pub next_payment_time: String,
    pub seconds_remaining: i64,
}

pub async fn start_server(
    db: Arc<Database>,
    redis_cache: Arc<RedisCache>,
    history_manager: Arc<HistoryManager>,
) {
    let app_state = AppState {
        db,
        redis_cache,
        history_manager,
    };

    let app = Router::new()
        .route("/funding/current/:symbol", get(get_current_rate))
        .route("/funding/history/:symbol", get(get_history))
        .route("/funding/payments/:position_id", get(get_payment_history))
        .route("/funding/stats/:symbol", get(get_stats))
        .route("/funding/next-payment", get(get_next_payment))
        .route("/funding/all-current", get(get_all_current))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8083").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Clone)]
struct AppState {
    db: Arc<Database>,
    redis_cache: Arc<RedisCache>,
    history_manager: Arc<HistoryManager>,
}

async fn get_current_rate(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Result<Json<CurrentRateResponse>, StatusCode> {
    // Try Redis cache first
    match state.redis_cache.get_cached_rate(&symbol).await {
        Ok(Some(rate)) => {
            return Ok(Json(CurrentRateResponse {
                symbol: rate.symbol,
                funding_rate: rate.funding_rate.to_string(),
                mark_price: rate.mark_price.to_string(),
                index_price: rate.index_price.to_string(),
                premium_index: rate.premium_index.to_string(),
                timestamp: rate.timestamp,
            }));
        }
        Ok(None) => {}
        Err(_) => {}
    }

    // Fallback: get from database (latest)
    let history = state.db.get_funding_history(&symbol, None, None, Some(1)).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(latest) = history.first() {
        Ok(Json(CurrentRateResponse {
            symbol: latest.symbol.clone(),
            funding_rate: latest.funding_rate.to_string(),
            mark_price: latest.mark_price.to_string(),
            index_price: latest.index_price.to_string(),
            premium_index: latest.premium_index.to_string(),
            timestamp: latest.timestamp.timestamp(),
        }))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn get_history(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<HistoryResponse>, StatusCode> {
    let start_time = params.get("start_time")
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));
    let end_time = params.get("end_time")
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));
    let limit = params.get("limit")
        .and_then(|s| s.parse::<i64>().ok());

    let history = state.db.get_funding_history(&symbol, start_time, end_time, limit).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rates: Vec<serde_json::Value> = history.into_iter().map(|r| {
        serde_json::json!({
            "timestamp": r.timestamp.to_rfc3339(),
            "funding_rate": r.funding_rate.to_string(),
            "mark_price": r.mark_price.to_string(),
            "index_price": r.index_price.to_string(),
            "premium_index": r.premium_index.to_string(),
        })
    }).collect();

    Ok(Json(HistoryResponse { rates }))
}

async fn get_payment_history(
    State(state): State<AppState>,
    Path(position_id): Path<String>,
) -> Result<Json<PaymentHistoryResponse>, StatusCode> {
    let id = uuid::Uuid::parse_str(&position_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let payments = state.db.get_position_payments(id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let payment_values: Vec<serde_json::Value> = payments.into_iter().map(|p| {
        serde_json::json!({
            "id": p.id.to_string(),
            "symbol": p.symbol,
            "payment_timestamp": p.payment_timestamp.to_rfc3339(),
            "funding_rate": p.funding_rate.to_string(),
            "position_size": p.position_size.to_string(),
            "payment_amount": p.payment_amount.to_string(),
            "payment_direction": p.payment_direction,
            "status": p.status,
        })
    }).collect();

    Ok(Json(PaymentHistoryResponse { payments: payment_values }))
}

async fn get_stats(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<StatsResponse>, StatusCode> {
    let period = params.get("period").map(|s| s.as_str()).unwrap_or("24h");
    
    let (start, end) = match period {
        "1h" => (Utc::now() - chrono::Duration::hours(1), Utc::now()),
        "24h" => (Utc::now() - chrono::Duration::hours(24), Utc::now()),
        "7d" => (Utc::now() - chrono::Duration::days(7), Utc::now()),
        "30d" => (Utc::now() - chrono::Duration::days(30), Utc::now()),
        _ => return Err(StatusCode::BAD_REQUEST),
    };

    let stats = state.history_manager.calculate_statistics(&symbol, start, end).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(StatsResponse {
        avg_rate: stats.avg_rate.to_string(),
        max_rate: stats.max_rate.to_string(),
        min_rate: stats.min_rate.to_string(),
        total_samples: stats.total_samples,
    }))
}

async fn get_next_payment(
    State(_state): State<AppState>,
) -> Result<Json<NextPaymentResponse>, StatusCode> {
    let now = Utc::now();
    let current_hour = now.timestamp() / 3600;
    let next_hour = (current_hour + 1) * 3600;
    let seconds_remaining = next_hour - now.timestamp();

    let next_payment_time = DateTime::from_timestamp(next_hour, 0)
        .unwrap_or_else(|| Utc::now());

    Ok(Json(NextPaymentResponse {
        next_payment_time: next_payment_time.to_rfc3339(),
        seconds_remaining,
    }))
}

async fn get_all_current(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Get all symbols and their current rates
    Ok(Json(serde_json::json!({
        "rates": []
    })))
}

