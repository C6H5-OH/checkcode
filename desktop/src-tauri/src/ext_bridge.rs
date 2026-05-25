use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{broadcast, Mutex};

/// Local WebSocket server for browser extension communication
pub struct ExtBridge {
    tx: broadcast::Sender<String>,
}

impl ExtBridge {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(16);
        ExtBridge { tx }
    }

    pub fn sender(&self) -> broadcast::Sender<String> {
        self.tx.clone()
    }

    pub async fn listen(&self, port: u16) {
        let addr = format!("127.0.0.1:{}", port);
        let listener = TcpListener::bind(&addr)
            .await
            .expect("Failed to bind ext bridge");

        eprintln!("Extension bridge listening on ws://{}", addr);

        loop {
            if let Ok((stream, _)) = listener.accept().await {
                let rx = self.tx.subscribe();
                tokio::spawn(handle_connection(stream, rx));
            }
        }
    }
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    mut rx: broadcast::Receiver<String>,
) {
    let ws_stream = match tokio_tungstenite::accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("Ext bridge handshake failed: {}", e);
            return;
        }
    };
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();

    // Forward broadcast messages to extension
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if ws_sender
                .send(tokio_tungstenite::tungstenite::Message::Text(msg.into()))
                .await
                .is_err()
            {
                break;
            }
        }
    });

    // Handle extension messages (ping/pong for now)
    while let Some(msg) = ws_receiver.next().await {
        match msg {
            Ok(tokio_tungstenite::tungstenite::Message::Text(text)) => {
                // Could handle commands from extension here
                eprintln!("Ext bridge received: {}", text);
            }
            Ok(tokio_tungstenite::tungstenite::Message::Close(_)) => break,
            Err(_) => break,
            _ => {}
        }
    }

    send_task.abort();
}
