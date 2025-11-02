use axum::{extract::{Path, Query, State}, response::Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::entities::food::{Food, CreateFood};
use crate::domain::repositories::food_repository::FoodRepository;
use crate::infrastructure::database::repositories_impl::PostgresFoodRepository;
use crate::infrastructure::database::Database;
use crate::utils::error::AppError;

#[derive(Deserialize)]
pub struct FoodQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub search: Option<String>,
    pub cuisine: Option<String>,
    pub category: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateFoodRequest {
    pub name: String,
    pub description: Option<String>,
    pub cuisine: Option<String>,
    pub category: Option<String>,
    pub spice_level: i32,
    pub price_level: i32,
    pub calories: Option<i32>,
    pub preparation_time: Option<i32>,
    pub dietary_tags: Vec<String>,
    pub ingredients: Vec<String>,
    pub image_url: Option<String>,
}

#[derive(Serialize)]
pub struct FoodResponse {
    pub foods: Vec<Food>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Serialize)]
pub struct MessageResponse {
    pub message: String,
}

pub async fn get_foods(
    State(database): State<Database>,
    Query(query): Query<FoodQuery>,
) -> Result<Json<FoodResponse>, AppError> {
    let repository = PostgresFoodRepository::new(&database);
    let limit = query.limit.unwrap_or(20);
    let offset = query.offset.unwrap_or(0);

    let foods = if let Some(search_query) = query.search {
        repository.search(&search_query, Some(limit)).await?
    } else if let Some(cuisine) = query.cuisine {
        repository.find_by_cuisine(&cuisine).await?
    } else if let Some(category) = query.category {
        repository.find_by_category(&category).await?
    } else {
        repository.find_all(Some(limit), Some(offset)).await?
    };

    let total = repository.count().await?;

    Ok(Json(FoodResponse {
        foods,
        total,
        limit,
        offset,
    }))
}

pub async fn get_food_by_id(
    State(database): State<Database>,
    Path(id): Path<Uuid>,
) -> Result<Json<Food>, AppError> {
    let repository = PostgresFoodRepository::new(&database);

    match repository.find_by_id(id).await? {
        Some(food) => Ok(Json(food)),
        None => Err(AppError::NotFound("Food not found".to_string())),
    }
}

pub async fn create_food(
    State(database): State<Database>,
    Json(request): Json<CreateFoodRequest>,
) -> Result<Json<Food>, AppError> {
    let repository = PostgresFoodRepository::new(&database);

    let create_food = CreateFood {
        name: request.name,
        description: request.description,
        cuisine: request.cuisine,
        category: request.category,
        spice_level: request.spice_level,
        price_level: request.price_level,
        calories: request.calories,
        preparation_time: request.preparation_time,
        dietary_tags: request.dietary_tags,
        ingredients: request.ingredients,
        image_url: request.image_url,
    };

    let food = repository.create(create_food).await?;

    tracing::info!("Created new food: {}", food.name);

    Ok(Json(food))
}

pub async fn get_popular_foods(
    State(database): State<Database>,
) -> Result<Json<Vec<Food>>, AppError> {
    let repository = PostgresFoodRepository::new(&database);
    let foods = repository.get_popular(10).await?;
    Ok(Json(foods))
}