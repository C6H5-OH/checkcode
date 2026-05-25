mod protocol;
mod relay;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let addr = std::env::var("RELAY_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    tracing::info!("Cloud Relay starting on ws://{}", addr);

    relay::run(&addr).await;
}
