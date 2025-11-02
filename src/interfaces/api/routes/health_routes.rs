use axum::{routing::get, Router};

use crate::interfaces::api::handlers::health_handlers;

pub fn health_routes() -> Router {
    Router::new()
        .route("/health", get(health_handlers::health_check))
}