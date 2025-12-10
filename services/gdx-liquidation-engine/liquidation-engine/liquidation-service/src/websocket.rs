use axum::extract::ws::{WebSocket, Message};
use futures_util::{SinkExt, StreamExt};
use tracing::{info, error};
use uuid::Uuid;

pub async fn handle_websocket(ws: WebSocket) {
    let (mut sender, mut receiver) = ws.split();
    
    info!("WebSocket connection established for liquidation stream");
    
    // Send initial connection message
    let _ = sender.send(Message::Text(
        serde_json::json!({
            "type": "connected",
            "message": "Liquidation stream connected"
        }).to_string()
    )).await;
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                info!("Received message: {}", text);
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

pub fn create_liquidation_event_message(
    liquidation_id: Uuid,
    position_id: Uuid,
    liquidation_type: &str,
    data: serde_json::Value,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "liquidation_event",
            "liquidation_id": liquidation_id.to_string(),
            "position_id": position_id.to_string(),
            "liquidation_type": liquidation_type,
            "data": data
        }).to_string()
    )
}

pub fn create_at_risk_alert_message(
    position_id: Uuid,
    margin_ratio: String,
    priority_score: String,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "at_risk_alert",
            "position_id": position_id.to_string(),
            "margin_ratio": margin_ratio,
            "priority_score": priority_score
        }).to_string()
    )
}

pub fn create_insurance_fund_update_message(
    balance: String,
    utilization_ratio: String,
    health_status: String,
) -> Message {
    Message::Text(
        serde_json::json!({
            "type": "insurance_fund_update",
            "balance": balance,
            "utilization_ratio": utilization_ratio,
            "health_status": health_status
        }).to_string()
    )
}

