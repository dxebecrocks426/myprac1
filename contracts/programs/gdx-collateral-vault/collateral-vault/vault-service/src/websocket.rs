use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{error, info};

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct BalanceUpdate {
    pub vault_pubkey: String,
    pub total_balance: u64,
    pub locked_balance: u64,
    pub available_balance: u64,
    pub timestamp: i64,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct TransactionNotification {
    pub vault_pubkey: String,
    pub transaction_type: String,
    pub amount: u64,
    pub signature: String,
    pub timestamp: i64,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum WebSocketMessage {
    BalanceUpdate(BalanceUpdate),
    Transaction(TransactionNotification),
    Lock { vault_pubkey: String, amount: u64 },
    Unlock { vault_pubkey: String, amount: u64 },
}

#[derive(Clone)]
pub struct WebSocketManager {
    pub tx: broadcast::Sender<WebSocketMessage>,
}

impl WebSocketManager {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(100); // Buffer for 100 messages
        Self { tx }
    }

    pub async fn publish_message(&self, message: WebSocketMessage) {
        if let Err(e) = self.tx.send(message) {
            error!("Failed to publish WebSocket message: {}", e);
        }
    }
}

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(websocket_manager): State<Arc<WebSocketManager>>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, websocket_manager))
}

async fn handle_socket(mut socket: WebSocket, websocket_manager: Arc<WebSocketManager>) {
    let mut rx = websocket_manager.tx.subscribe();
    info!("WebSocket client connected.");

    loop {
        tokio::select! {
            // Send updates to client
            msg = rx.recv() => {
                match msg {
                    Ok(message) => {
                        let message_json = serde_json::to_string(&message).unwrap_or_default();
                        if socket.send(Message::Text(message_json)).await.is_err() {
                            info!("WebSocket client disconnected.");
                            break;
                        }
                    }
                    Err(e) => {
                        error!("Failed to receive message from broadcast channel: {}", e);
                        break;
                    }
                }
            }
            // Handle incoming messages (e.g., subscriptions, pings)
            msg = socket.recv() => {
                let msg = if let Some(msg) = msg {
                    match msg {
                        Ok(msg) => msg,
                        Err(e) => {
                            error!("WebSocket receive error: {}", e);
                            break;
                        }
                    }
                } else {
                    info!("WebSocket client disconnected.");
                    break;
                };

                if matches!(msg, Message::Close(_)) {
                    info!("WebSocket client sent close message.");
                    break;
                }
                // Process other messages if needed (e.g., subscription requests)
            }
        }
    }
}
