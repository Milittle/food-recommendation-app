use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::rating::{Rating, CreateRating, UpdateRating};
use crate::domain::repositories::Result;

#[async_trait]
pub trait RatingRepository: Send + Sync {
    async fn create(&self, rating: CreateRating) -> Result<Rating>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Rating>>;
    async fn find_by_user(&self, user_id: Uuid, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Rating>>;
    async fn find_by_food(&self, food_id: Uuid, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Rating>>;
    async fn find_by_user_and_food(&self, user_id: Uuid, food_id: Uuid) -> Result<Option<Rating>>;
    async fn update(&self, id: Uuid, rating: UpdateRating) -> Result<Option<Rating>>;
    async fn delete(&self, id: Uuid) -> Result<bool>;
    async fn get_average_rating(&self, food_id: Uuid) -> Result<Option<f64>>;
    async fn count_by_food(&self, food_id: Uuid) -> Result<i64>;
}