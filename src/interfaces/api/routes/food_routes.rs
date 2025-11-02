use axum::{
    routing::{get, post},
    Router,
};

use crate::infrastructure::database::Database;
use crate::interfaces::api::handlers::food_handlers;

pub fn food_routes(database: Database) -> Router {
    Router::new()
        .route("/foods", get(food_handlers::get_foods).post(food_handlers::create_food))
        .route("/foods/popular", get(food_handlers::get_popular_foods))
        .route("/foods/:id", get(food_handlers::get_food_by_id))
        .with_state(database)
}