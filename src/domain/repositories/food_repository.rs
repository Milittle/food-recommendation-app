use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::food::{Food, CreateFood, UpdateFood};
use crate::domain::repositories::Result;

#[async_trait]
pub trait FoodRepository: Send + Sync {
    async fn create(&self, food: CreateFood) -> Result<Food>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Food>>;
    async fn find_all(&self, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Food>>;
    async fn find_by_name(&self, name: &str) -> Result<Vec<Food>>;
    async fn find_by_cuisine(&self, cuisine: &str) -> Result<Vec<Food>>;
    async fn find_by_category(&self, category: &str) -> Result<Vec<Food>>;
    async fn search(&self, query: &str, limit: Option<i64>) -> Result<Vec<Food>>;
    async fn update(&self, id: Uuid, food: UpdateFood) -> Result<Option<Food>>;
    async fn delete(&self, id: Uuid) -> Result<bool>;
    async fn count(&self) -> Result<i64>;
    async fn get_popular(&self, limit: i64) -> Result<Vec<Food>>;
}