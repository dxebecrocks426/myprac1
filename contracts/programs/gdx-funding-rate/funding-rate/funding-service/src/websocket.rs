use axum::extract::ws::{WebSocket, Message};
use futures_util::{SinkExt, StreamExt};
use tracing::{info, error};
use serde::Serialize;

#[derive(Serialize)]
pub struct RateUpdateMessage {
    pub r#type: String,
    pub symbol: String,
    pub funding_rate: String,
    pub mark_price: String,
    pub index_price: String,
    pub premium_index: String,
    pub timestamp: i64,
}

#[derive(Serialize)]
pub struct PaymentNotificationMessage {
    pub r#type: String,
    pub symbol: String,
    pub payment_timestamp: String,
    pub total_payments: i32,
    pub message: String,
}

#[derive(Serialize)]
pub struct AlertMessage {
    pub r#type: String,
    pub symbol: String,
    pub alert_type: String,
    pub message: String,
    pub timestamp: i64,
}

pub async fn handle_websocket(ws: WebSocket, symbol: String) {
    let (mut sender, mut receiver) = ws.split();
    
    info!("WebSocket connection established for symbol: {}", symbol);
    
    // Send initial connection message
    let _ = sender.send(Message::Text(
        serde_json::json!({
            "type": "connected",
            "symbol": symbol,
            "message": "Funding rate stream connected"
        }).to_string()
    )).await;
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                info!("Received message for symbol {}: {}", symbol, text);
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket connection closed for symbol: {}", symbol);
                break;
            }
            Err(e) => {
                error!("WebSocket error for symbol {}: {}", symbol, e);
                break;
            }
            _ => {}
        }
    }
}

pub fn create_rate_update_message(
    symbol: &str,
    funding_rate: rust_decimal::Decimal,
    mark_price: rust_decimal::Decimal,
    index_price: rust_decimal::Decimal,
    premium_index: rust_decimal::Decimal,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "rate_update",
            "symbol": symbol,
            "funding_rate": funding_rate.to_string(),
            "mark_price": mark_price.to_string(),
            "index_price": index_price.to_string(),
            "premium_index": premium_index.to_string(),
            "timestamp": chrono::Utc::now().timestamp(),
        }).to_string()
    )
}

pub fn create_payment_notification_message(
    symbol: &str,
    payment_timestamp: chrono::DateTime<chrono::Utc>,
    total_payments: i32,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "payment_notification",
            "symbol": symbol,
            "payment_timestamp": payment_timestamp.to_rfc3339(),
            "total_payments": total_payments,
            "message": format!("Hourly funding payments distributed for {}", symbol),
        }).to_string()
    )
}

pub fn create_alert_message(
    symbol: &str,
    alert_type: &str,
    message: &str,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "alert",
            "symbol": symbol,
            "alert_type": alert_type,
            "message": message,
            "timestamp": chrono::Utc::now().timestamp(),
        }).to_string()
    )
}

