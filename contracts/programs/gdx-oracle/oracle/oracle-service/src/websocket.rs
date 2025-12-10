use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{info, warn};
use serde::{Deserialize, Serialize};
use crate::price_aggregator::ConsensusPrice;

pub struct WebSocketManager {
    tx: broadcast::Sender<PriceUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceUpdate {
    pub symbol: String,
    pub price: ConsensusPrice,
}

impl WebSocketManager {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1000);
        Self { tx }
    }

    pub fn broadcast_price_update(&self, update: PriceUpdate) {
        let _ = self.tx.send(update);
    }

    pub async fn handle_connection(ws: WebSocket, manager: Arc<WebSocketManager>, symbol: String) {
        let (mut sender, mut receiver) = ws.split();
        let mut rx = manager.tx.subscribe();
        
        let mut send_task = tokio::spawn(async move {
            while let Ok(update) = rx.recv().await {
                if update.symbol == symbol {
                    let message = serde_json::json!({
                        "type": "price_update",
                        "data": {
                            "symbol": update.symbol,
                            "price": update.price.price.to_string(),
                            "confidence": update.price.confidence.to_string(),
                            "timestamp": update.price.timestamp,
                        }
                    });
                    
                    if sender.send(Message::Text(message.to_string())).await.is_err() {
                        break;
                    }
                }
            }
        });
        
        let mut recv_task = tokio::spawn(async move {
            while let Some(Ok(msg)) = receiver.next().await {
                if let Message::Close(_) = msg {
                    break;
                }
            }
        });
        
        tokio::select! {
            _ = (&mut send_task) => recv_task.abort(),
            _ = (&mut recv_task) => send_task.abort(),
        };
        
        info!("WebSocket connection closed for symbol: {}", symbol);
    }
}

