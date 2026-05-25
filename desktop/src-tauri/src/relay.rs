use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::{broadcast, Mutex};
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct CodePayload {
    code: String,
    sender: String,
    timestamp: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
enum ServerMessage {
    #[serde(rename = "registered")]
    Registered { device_id: String },
    #[serde(rename = "paired")]
    Paired { partner_device: String },
    #[serde(rename = "code")]
    Code { from_device: String, encrypted_payload: String },
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "error")]
    Error { message: String },
}

struct RelayState {
    device_id: Option<String>,
    partner_id: Option<String>,
}

pub async fn run(app: AppHandle, bridge_tx: broadcast::Sender<String>) -> Result<(), Box<dyn std::error::Error>> {
    let server_url = std::env::var("RELAY_URL").unwrap_or_else(|_| "ws://127.0.0.1:8080".to_string());
    let state = Arc::new(Mutex::new(RelayState {
        device_id: None,
        partner_id: None,
    }));

    loop {
        match connect_and_listen(&app, &server_url, &state, &bridge_tx).await {
            Ok(()) => {
                eprintln!("Relay disconnected, reconnecting in 5s...");
            }
            Err(e) => {
                eprintln!("Relay error: {}, reconnecting in 5s...", e);
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    }
}

async fn connect_and_listen(
    app: &AppHandle,
    server_url: &str,
    state: &Arc<Mutex<RelayState>>,
    bridge_tx: &broadcast::Sender<String>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (mut ws_stream, _) = tokio_tungstenite::connect_async(server_url).await?;

    // Register
    let register = serde_json::json!({
        "type": "register",
        "device_id": "",
        "device_type": "desktop"
    });
    ws_stream
        .send(Message::Text(register.to_string().into()))
        .await?;

    // Send any stored pairing code
    {
        let s = state.lock().await;
        if let Some(ref device_id) = s.device_id {
            // Re-register with existing device_id
            let re_register = serde_json::json!({
                "type": "register",
                "device_id": device_id,
                "device_type": "desktop"
            });
            ws_stream
                .send(Message::Text(re_register.to_string().into()))
                .await?;
        }
    }

    while let Some(msg) = ws_stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                handle_server_message(&text, app, state, bridge_tx).await;
            }
            Ok(Message::Close(_)) => break,
            Err(e) => return Err(e.into()),
            _ => {}
        }
    }

    Ok(())
}

async fn handle_server_message(text: &str, app: &AppHandle, state: &Arc<Mutex<RelayState>>, bridge_tx: &broadcast::Sender<String>) {
    let msg: ServerMessage = match serde_json::from_str(text) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to parse server message: {}", e);
            return;
        }
    };

    match msg {
        ServerMessage::Registered { device_id } => {
            let mut s = state.lock().await;
            s.device_id = Some(device_id.clone());
            drop(s);
            let _ = app.emit("registered", device_id);
        }

        ServerMessage::Paired { partner_device } => {
            let mut s = state.lock().await;
            s.partner_id = Some(partner_device.clone());
            drop(s);
            let _ = app.emit("paired", partner_device);
        }

        ServerMessage::Code {
            from_device,
            encrypted_payload,
        } => {
            // MVP: payload is JSON, not actually encrypted yet
            let payload: CodePayload = match serde_json::from_str(&encrypted_payload) {
                Ok(p) => p,
                Err(_) => {
                    // Fallback: treat as raw code
                    CodePayload {
                        code: encrypted_payload,
                        sender: from_device,
                        timestamp: 0,
                    }
                }
            };

            // Copy to clipboard
            if let Err(e) = copy_to_clipboard(&payload.code) {
                eprintln!("Clipboard error: {}", e);
            }

            // System notification
            let _ = notify_rust::Notification::new()
                .summary("CheckCode - Verification Code")
                .body(&format!("Code: {} (from {})", payload.code, payload.sender))
                .timeout(5000)
                .show();

            // Emit to frontend
            let _ = app.emit("code-received", &payload);

            // Broadcast to browser extension via local WebSocket
            let ext_msg = json!({
                "type": "code",
                "code": payload.code,
                "sender": payload.sender
            });
            let _ = bridge_tx.send(ext_msg.to_string());
        }

        ServerMessage::Pong => {}

        ServerMessage::Error { message } => {
            eprintln!("Server error: {}", message);
            let _ = app.emit("error", message);
        }
    }
}

fn copy_to_clipboard(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}
