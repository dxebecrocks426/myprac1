use crate::balance_tracker::BalanceTracker;
use crate::database::Database;
use crate::error::VaultServiceError;
use crate::vault_manager::VaultManager;
use crate::vault_monitor::VaultMonitor;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub vault_manager: Arc<VaultManager>,
    pub balance_tracker: Arc<BalanceTracker>,
    pub vault_monitor: Arc<VaultMonitor>,
    pub database: Arc<Database>,
}

pub fn create_router(
    vault_manager: Arc<VaultManager>,
    balance_tracker: Arc<BalanceTracker>,
    vault_monitor: Arc<VaultMonitor>,
    database: Arc<Database>,
) -> Router {
    let app_state = AppState {
        vault_manager,
        balance_tracker,
        vault_monitor,
        database,
    };

    Router::new()
        .route("/vault/initialize", post(initialize_vault))
        .route("/vault/deposit", post(deposit))
        .route("/vault/withdraw", post(withdraw))
        .route("/vault/balance/:user_pubkey", get(get_balance))
        .route("/vault/transactions/:user_pubkey", get(get_transactions))
        .route("/vault/tvl", get(get_tvl))
        .route("/vault/reconcile/:user_pubkey", post(reconcile))
        .with_state(app_state)
}

#[derive(Deserialize)]
struct InitializeVaultRequest {
    user_pubkey: String,
}

#[derive(Serialize)]
struct InitializeVaultResponse {
    vault_pubkey: String,
    token_account: String,
    transaction_signature: String,
}

async fn initialize_vault(
    State(state): State<AppState>,
    Json(req): Json<InitializeVaultRequest>,
) -> Result<Json<InitializeVaultResponse>, StatusCode> {
    let user_pubkey = Pubkey::from_str(&req.user_pubkey).map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.vault_manager.initialize_vault(&user_pubkey).await {
        Ok(vault_info) => Ok(Json(InitializeVaultResponse {
            vault_pubkey: vault_info.vault_pubkey.to_string(),
            token_account: vault_info.token_account.to_string(),
            transaction_signature: vault_info.transaction_signature.to_string(),
        })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Deserialize)]
struct DepositRequest {
    user_pubkey: String,
    amount: u64,
}

#[derive(Serialize)]
struct DepositResponse {
    transaction_signature: String,
    new_balance: u64,
}

async fn deposit(
    State(state): State<AppState>,
    Json(req): Json<DepositRequest>,
) -> Result<Json<DepositResponse>, StatusCode> {
    let user_pubkey = Pubkey::from_str(&req.user_pubkey).map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.vault_manager.deposit(&user_pubkey, req.amount).await {
        Ok(signature) => {
            let balance = state
                .vault_manager
                .get_vault_balance(&user_pubkey)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(Json(DepositResponse {
                transaction_signature: signature.to_string(),
                new_balance: balance.total_balance,
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Deserialize)]
struct WithdrawRequest {
    user_pubkey: String,
    amount: u64,
}

#[derive(Serialize)]
struct WithdrawResponse {
    transaction_signature: String,
    new_balance: u64,
}

async fn withdraw(
    State(state): State<AppState>,
    Json(req): Json<WithdrawRequest>,
) -> Result<Json<WithdrawResponse>, StatusCode> {
    let user_pubkey = Pubkey::from_str(&req.user_pubkey).map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.vault_manager.withdraw(&user_pubkey, req.amount).await {
        Ok(signature) => {
            let balance = state
                .vault_manager
                .get_vault_balance(&user_pubkey)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(Json(WithdrawResponse {
                transaction_signature: signature.to_string(),
                new_balance: balance.total_balance,
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Serialize)]
struct BalanceResponse {
    total_balance: u64,
    locked_balance: u64,
    available_balance: u64,
}

async fn get_balance(
    Path(user_pubkey): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<BalanceResponse>, StatusCode> {
    let user_pubkey = Pubkey::from_str(&user_pubkey).map_err(|_| StatusCode::BAD_REQUEST)?;

    match state.vault_manager.get_vault_balance(&user_pubkey).await {
        Ok(balance) => Ok(Json(BalanceResponse {
            total_balance: balance.total_balance,
            locked_balance: balance.locked_balance,
            available_balance: balance.available_balance,
        })),
        Err(VaultServiceError::VaultNotFound(_)) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Deserialize)]
struct TransactionsQuery {
    limit: Option<i64>,
    offset: Option<i64>,
    #[serde(rename = "type")]
    tx_type: Option<String>,
}

async fn get_transactions(
    Path(user_pubkey): Path<String>,
    Query(params): Query<TransactionsQuery>,
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let user_pubkey = Pubkey::from_str(&user_pubkey).map_err(|_| StatusCode::BAD_REQUEST)?;

    match state
        .vault_manager
        .get_transaction_history(
            &user_pubkey,
            params.limit,
            params.offset,
            params.tx_type.as_deref(),
        )
        .await
    {
        Ok(transactions) => {
            let json_transactions: Vec<serde_json::Value> = transactions
                .iter()
                .map(|tx| {
                    serde_json::json!({
                        "id": tx.id,
                        "transaction_type": tx.transaction_type,
                        "amount": tx.amount,
                        "status": tx.status,
                        "timestamp": tx.timestamp.to_rfc3339(),
                        "signature": tx.on_chain_signature,
                    })
                })
                .collect();
            Ok(Json(json_transactions.into()))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Serialize)]
struct TVLResponse {
    tvl: u64,
    vault_count: u64,
    timestamp: i64,
}

async fn get_tvl(State(state): State<AppState>) -> Result<Json<TVLResponse>, StatusCode> {
    match state.vault_monitor.get_tvl().await {
        Ok(tvl) => {
            let vault_count = state
                .database
                .get_vault_count()
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(Json(TVLResponse {
                tvl,
                vault_count: vault_count as u64,
                timestamp: chrono::Utc::now().timestamp(),
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[derive(Serialize)]
struct ReconcileResponse {
    on_chain_balance: u64,
    off_chain_balance: u64,
    discrepancy: i64,
}

async fn reconcile(
    Path(user_pubkey): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ReconcileResponse>, StatusCode> {
    let user_pubkey = Pubkey::from_str(&user_pubkey).map_err(|_| StatusCode::BAD_REQUEST)?;

    // TODO: Implement reconciliation
    Ok(Json(ReconcileResponse {
        on_chain_balance: 0,
        off_chain_balance: 0,
        discrepancy: 0,
    }))
}

use std::str::FromStr;
