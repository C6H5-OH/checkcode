use crate::protocol::{ClientMessage, ServerMessage};
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, Mutex};
use tokio_tungstenite::tungstenite::Message;

type Tx = mpsc::UnboundedSender<String>;
type PeerMap = Arc<Mutex<HashMap<String, Tx>>>;

struct PairingEntry {
    device_id: String,
    tx: Tx,
}

struct AppState {
    peers: PeerMap,
    /// pairing_code → (desktop device_id, desktop tx)
    pairing: Arc<Mutex<HashMap<String, PairingEntry>>>,
    /// device_id → partner device_id
    paired_with: Arc<Mutex<HashMap<String, String>>>,
}

pub async fn run(addr: &str) {
    let state = AppState {
        peers: Arc::new(Mutex::new(HashMap::new())),
        pairing: Arc::new(Mutex::new(HashMap::new())),
        paired_with: Arc::new(Mutex::new(HashMap::new())),
    };

    let listener = TcpListener::bind(addr).await.expect("Failed to bind");
    tracing::info!("Listening on {}", addr);

    while let Ok((stream, addr)) = listener.accept().await {
        tracing::info!("New connection from {}", addr);
        let peers = state.peers.clone();
        let pairing = state.pairing.clone();
        let paired_with = state.paired_with.clone();

        tokio::spawn(async move {
            let ws_stream = tokio_tungstenite::accept_async(stream)
                .await
                .expect("WebSocket handshake failed");
            let (mut ws_sender, mut ws_receiver) = ws_stream.split();

            let (tx, mut rx) = mpsc::unbounded_channel::<String>();
            let device_id = uuid::Uuid::new_v4().to_string();
            let my_device_id = device_id.clone();

            // Forward messages from channel to WebSocket
            let send_task = tokio::spawn(async move {
                while let Some(msg) = rx.recv().await {
                    if ws_sender.send(Message::Text(msg.into())).await.is_err() {
                        break;
                    }
                }
            });

            // Send registered message
            let reg_msg = serde_json::to_string(&ServerMessage::Registered {
                device_id: device_id.clone(),
            })
            .unwrap();
            tx.send(reg_msg).unwrap();

            let my_id = my_device_id.clone();
            let my_tx = tx.clone();

            while let Some(msg_result) = ws_receiver.next().await {
                match msg_result {
                    Ok(Message::Text(text)) => {
                        handle_message(
                            &text,
                            &my_id,
                            &my_tx,
                            &peers,
                            &pairing,
                            &paired_with,
                        )
                        .await;
                    }
                    Ok(Message::Close(_)) => break,
                    Err(e) => {
                        tracing::warn!("WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }

            // Cleanup
            send_task.abort();
            peers.lock().await.remove(&my_id);

            let mut pw = paired_with.lock().await;
            if let Some(partner) = pw.remove(&my_id) {
                pw.remove(&partner);
            }

            tracing::info!("Device {} disconnected", my_id);
        });
    }
}

async fn handle_message(
    text: &str,
    device_id: &str,
    tx: &Tx,
    peers: &PeerMap,
    pairing: &Arc<Mutex<HashMap<String, PairingEntry>>>,
    paired_with: &Arc<Mutex<HashMap<String, String>>>,
) {
    let msg: ClientMessage = match serde_json::from_str(text) {
        Ok(m) => m,
        Err(e) => {
            let err = serde_json::to_string(&ServerMessage::Error {
                message: format!("Invalid message: {}", e),
            })
            .unwrap();
            tx.send(err).ok();
            return;
        }
    };

    match msg {
        ClientMessage::Register {
            device_id: claimed_id,
            device_type,
        } => {
            tracing::info!("Device {} registered as {}", claimed_id, device_type);
            let mut p = peers.lock().await;
            p.insert(claimed_id, tx.clone());
        }

        ClientMessage::Pair { pairing_code } => {
            let mut pg = pairing.lock().await;
            if let Some(entry) = pg.remove(&pairing_code) {
                // Pairing complete: link both devices
                let mut pw = paired_with.lock().await;
                pw.insert(device_id.to_string(), entry.device_id.clone());
                pw.insert(entry.device_id.clone(), device_id.to_string());

                // Notify both devices
                let paired_msg_phone = serde_json::to_string(&ServerMessage::Paired {
                    partner_device: entry.device_id.clone(),
                })
                .unwrap();
                tx.send(paired_msg_phone).ok();

                let paired_msg_desktop = serde_json::to_string(&ServerMessage::Paired {
                    partner_device: device_id.to_string(),
                })
                .unwrap();
                entry.tx.send(paired_msg_desktop).ok();

                tracing::info!(
                    "Pairing completed: phone={} desktop={}",
                    device_id,
                    entry.device_id
                );
            } else {
                // Desktop waits for phone to pair
                pg.insert(
                    pairing_code,
                    PairingEntry {
                        device_id: device_id.to_string(),
                        tx: tx.clone(),
                    },
                );
                tracing::info!("Device {} waiting for pair with code {}", device_id, pairing_code);
            }
        }

        ClientMessage::Code {
            target_device,
            encrypted_payload,
        } => {
            let p = peers.lock().await;
            if let Some(target_tx) = p.get(&target_device) {
                let forward = serde_json::to_string(&ServerMessage::Code {
                    from_device: device_id.to_string(),
                    encrypted_payload,
                })
                .unwrap();
                target_tx.send(forward).ok();
            } else {
                let err = serde_json::to_string(&ServerMessage::Error {
                    message: format!("Device {} not found", target_device),
                })
                .unwrap();
                tx.send(err).ok();
            }
        }

        ClientMessage::Ping => {
            let pong = serde_json::to_string(&ServerMessage::Pong).unwrap();
            tx.send(pong).ok();
        }
    }
}
