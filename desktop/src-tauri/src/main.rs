mod ext_bridge;
mod relay;

use ext_bridge::ExtBridge;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let handle = app.handle().clone();

            let bridge = std::sync::Arc::new(ExtBridge::new());
            let bridge_sender = bridge.sender();

            // Start extension bridge WebSocket server
            let bridge_ref = bridge.clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
                rt.block_on(async move {
                    bridge_ref.listen(17321).await;
                });
            });

            // Start relay client (sends codes to bridge via broadcast)
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
                rt.block_on(async move {
                    if let Err(e) = relay::run(handle, bridge_sender).await {
                        eprintln!("Relay error: {}", e);
                    }
                });
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
