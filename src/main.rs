use anyhow::Result;
use tracing_subscriber::fmt;

mod config;
mod domain;
mod application;
mod infrastructure;
mod interfaces;
mod utils;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    fmt::init();

    // Load configuration
    let config = config::AppConfig::from_env()?;
    tracing::info!("Configuration loaded successfully");

    // Start the server
    interfaces::api::server::create_server(config).await
}