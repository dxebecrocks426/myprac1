use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::collections::HashMap;
use uuid::Uuid;
use crate::database::Database;
use crate::session_manager::SessionManager;
use crate::delegation_manager::DelegationManager;
use crate::auto_deposit::AutoDepositCalculator;

#[derive(Deserialize)]
pub struct CreateSessionRequest {
    pub parent_wallet: String,
    pub session_duration: i64,
}

#[derive(Serialize)]
pub struct CreateSessionResponse {
    pub session_id: String,
    pub ephemeral_wallet: String,
    pub vault_pda: String,
}

#[derive(Deserialize)]
pub struct ApproveDelegationRequest {
    pub session_id: String,
    pub max_amount: String,
}

#[derive(Serialize)]
pub struct ApproveDelegationResponse {
    pub tx_signature: String,
}

#[derive(Deserialize)]
pub struct DepositRequest {
    pub session_id: String,
    pub amount: Option<String>,
}

#[derive(Serialize)]
pub struct DepositResponse {
    pub tx_signature: String,
    pub new_balance: String,
}

#[derive(Serialize)]
pub struct SessionStatusResponse {
    pub session: serde_json::Value,
    pub delegation: serde_json::Value,
    pub balance: String,
    pub expiry: String,
}

pub async fn start_server(
    db: Arc<Database>,
    session_manager: Arc<SessionManager>,
    delegation_manager: Arc<DelegationManager>,
    auto_deposit: Arc<AutoDepositCalculator>,
) {
    let app_state = AppState {
        db,
        session_manager,
        delegation_manager,
        auto_deposit,
    };

    let app = Router::new()
        .route("/session/create", post(create_session))
        .route("/session/approve", post(approve_delegation))
        .route("/session/deposit", post(deposit))
        .route("/session/status/:session_id", get(get_session_status))
        .route("/session/revoke/:session_id", delete(revoke_session))
        .route("/sessions/user/:parent_wallet", get(get_user_sessions))
        .route("/session/extend/:session_id", post(extend_session))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8082").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Clone)]
struct AppState {
    db: Arc<Database>,
    session_manager: Arc<SessionManager>,
    delegation_manager: Arc<DelegationManager>,
    auto_deposit: Arc<AutoDepositCalculator>,
}

async fn create_session(
    State(state): State<AppState>,
    Json(payload): Json<CreateSessionRequest>,
) -> Result<Json<CreateSessionResponse>, StatusCode> {
    match state.session_manager.create_session(&payload.parent_wallet, payload.session_duration).await {
        Ok(session) => Ok(Json(CreateSessionResponse {
            session_id: session.id.to_string(),
            ephemeral_wallet: session.ephemeral_wallet,
            vault_pda: session.vault_pda,
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn approve_delegation(
    State(state): State<AppState>,
    Json(payload): Json<ApproveDelegationRequest>,
) -> Result<Json<ApproveDelegationResponse>, StatusCode> {
    let session_id = Uuid::parse_str(&payload.session_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let max_amount = rust_decimal::Decimal::from_str(&payload.max_amount)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.delegation_manager.approve_delegation(session_id, max_amount, &state.db).await {
        Ok(_tx) => {
            // TODO: Submit transaction and get signature
            Ok(Json(ApproveDelegationResponse {
                tx_signature: "placeholder".to_string(),
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn deposit(
    State(state): State<AppState>,
    Json(payload): Json<DepositRequest>,
) -> Result<Json<DepositResponse>, StatusCode> {
    let session_id = Uuid::parse_str(&payload.session_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let amount = payload.amount.and_then(|a| a.parse::<u64>().ok());

    match state.auto_deposit.trigger_auto_deposit(session_id, amount, &state.db).await {
        Ok(_tx) => {
            // TODO: Submit transaction and get signature
            Ok(Json(DepositResponse {
                tx_signature: "placeholder".to_string(),
                new_balance: "0".to_string(),
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_session_status(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<SessionStatusResponse>, StatusCode> {
    let id = Uuid::parse_str(&session_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let session = state.db.get_session(id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let delegation = state.delegation_manager.check_delegation_status(id, &state.db).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SessionStatusResponse {
        session: serde_json::json!({
            "id": session.id,
            "parent_wallet": session.parent_wallet,
            "ephemeral_wallet": session.ephemeral_wallet,
            "vault_pda": session.vault_pda,
            "is_active": session.is_active,
        }),
        delegation: serde_json::json!({
            "is_approved": delegation.is_approved,
            "max_amount": delegation.max_amount.to_string(),
            "used_amount": delegation.used_amount.to_string(),
            "revoked": delegation.revoked,
        }),
        balance: "0".to_string(), // TODO: Get actual balance
        expiry: session.session_expiry.to_rfc3339(),
    }))
}

async fn revoke_session(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let id = Uuid::parse_str(&session_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.session_manager.terminate_session(id).await {
        Ok(_) => Ok(Json(serde_json::json!({
            "status": "revoked"
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_user_sessions(
    State(state): State<AppState>,
    Path(parent_wallet): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // TODO: Implement get user sessions
    Ok(Json(serde_json::json!({
        "sessions": []
    })))
}

async fn extend_session(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(payload): Json<HashMap<String, i64>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let id = Uuid::parse_str(&session_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let additional_duration = payload.get("additional_duration")
        .copied()
        .ok_or(StatusCode::BAD_REQUEST)?;

    match state.session_manager.extend_session(id, additional_duration).await {
        Ok(_) => Ok(Json(serde_json::json!({
            "status": "extended"
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

