use axum::extract::ws::{WebSocket, Message};
use futures_util::{SinkExt, StreamExt};
use tracing::{info, error};
use uuid::Uuid;

pub async fn handle_websocket(ws: WebSocket) {
    let (mut sender, mut receiver) = ws.split();
    
    info!("WebSocket connection established");
    
    // Send initial connection message
    let _ = sender.send(Message::Text(
        serde_json::json!({
            "type": "connected",
            "message": "WebSocket connection established"
        }).to_string()
    )).await;
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                info!("Received message: {}", text);
                
                // Parse subscription request
                if let Ok(subscription) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(sub_type) = subscription.get("type").and_then(|v| v.as_str()) {
                        match sub_type {
                            "subscribe_position" => {
                                // Subscribe to position updates
                                if let Some(position_id) = subscription.get("position_id") {
                                    info!("Subscribing to position: {}", position_id);
                                }
                            }
                            "subscribe_user_positions" => {
                                // Subscribe to all user positions
                                if let Some(user_id) = subscription.get("user_id") {
                                    info!("Subscribing to user positions: {}", user_id);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket connection closed");
                break;
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }
}

pub fn create_position_update_message(position_id: Uuid, data: serde_json::Value) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "position_update",
            "position_id": position_id.to_string(),
            "data": data
        }).to_string()
    )
}

pub fn create_pnl_update_message(position_id: Uuid, unrealized_pnl: String, margin_ratio: String) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "pnl_update",
            "position_id": position_id.to_string(),
            "unrealized_pnl": unrealized_pnl,
            "margin_ratio": margin_ratio
        }).to_string()
    )
}

pub fn create_margin_alert_message(position_id: Uuid, margin_ratio: String, risk_level: String) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "margin_alert",
            "position_id": position_id.to_string(),
            "margin_ratio": margin_ratio,
            "risk_level": risk_level
        }).to_string()
    )
}

pub fn create_position_event_message(event_type: &str, position_id: Uuid, data: serde_json::Value) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "position_event",
            "event": event_type,
            "position_id": position_id.to_string(),
            "data": data
        }).to_string()
    )
}

