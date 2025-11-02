use anyhow::Result;
use axum::Router;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;

use crate::{
    config::AppConfig,
    infrastructure::database::Database,
    interfaces::api::{routes::health_routes::health_routes, routes::food_routes::food_routes},
};

pub async fn create_server(config: AppConfig) -> Result<()> {
    // Initialize database connection
    let database = Database::new(&config).await?;

    // Perform database health check
    database.health_check().await?;

    // Create the application
    let app = Router::new()
        .nest("/api/v1", Router::new()
            .merge(food_routes(database.clone()))
            .merge(health_routes()))
        .merge(health_routes())
        .layer(TraceLayer::new_for_http());

    // Run the server
    let addr = SocketAddr::from((
        config.host.parse::<std::net::IpAddr>()?,
        config.port,
    ));

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}