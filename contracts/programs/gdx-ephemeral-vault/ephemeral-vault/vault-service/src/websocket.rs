use axum::extract::ws::{WebSocket, Message};
use futures_util::{SinkExt, StreamExt};
use tracing::{info, error};
use uuid::Uuid;

pub async fn handle_websocket(ws: WebSocket, session_id: Uuid) {
    let (mut sender, mut receiver) = ws.split();
    
    info!("WebSocket connection established for session: {}", session_id);
    
    // Send initial connection message
    let _ = sender.send(Message::Text(
        serde_json::json!({
            "type": "connected",
            "session_id": session_id.to_string(),
            "message": "Session stream connected"
        }).to_string()
    )).await;
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                info!("Received message for session {}: {}", session_id, text);
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket connection closed for session: {}", session_id);
                break;
            }
            Err(e) => {
                error!("WebSocket error for session {}: {}", session_id, e);
                break;
            }
            _ => {}
        }
    }
}

pub fn create_balance_update_message(
    session_id: Uuid,
    balance: String,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "balance_update",
            "session_id": session_id.to_string(),
            "balance": balance
        }).to_string()
    )
}

pub fn create_transaction_message(
    session_id: Uuid,
    tx_type: &str,
    tx_signature: &str,
    amount: String,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "transaction",
            "session_id": session_id.to_string(),
            "transaction_type": tx_type,
            "tx_signature": tx_signature,
            "amount": amount
        }).to_string()
    )
}

pub fn create_expiry_warning_message(
    session_id: Uuid,
    minutes_remaining: i64,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "expiry_warning",
            "session_id": session_id.to_string(),
            "minutes_remaining": minutes_remaining
        }).to_string()
    )
}

pub fn create_delegation_update_message(
    session_id: Uuid,
    status: &str,
    max_amount: String,
    used_amount: String,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "delegation_update",
            "session_id": session_id.to_string(),
            "status": status,
            "max_amount": max_amount,
            "used_amount": used_amount
        }).to_string()
    )
}

