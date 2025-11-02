use async_trait::async_trait;
use uuid::Uuid;
use serde_json::Value;

use crate::domain::entities::recommendation::{Recommendation, CreateRecommendation};
use crate::domain::repositories::Result;

#[async_trait]
pub trait RecommendationRepository: Send + Sync {
    async fn create(&self, recommendation: CreateRecommendation) -> Result<Recommendation>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Recommendation>>;
    async fn find_by_user(&self, user_id: Uuid, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Recommendation>>;
    async fn find_unviewed_by_user(&self, user_id: Uuid, limit: Option<i64>) -> Result<Vec<Recommendation>>;
    async fn mark_as_viewed(&self, id: Uuid) -> Result<bool>;
    async fn mark_as_interacted(&self, id: Uuid) -> Result<bool>;
    async fn delete_old_recommendations(&self, days: i32) -> Result<u64>;
    async fn get_recommendations_by_algorithm(&self, algorithm: &str, limit: i64) -> Result<Vec<Recommendation>>;
    async fn delete_by_user_and_food(&self, user_id: Uuid, food_id: Uuid) -> Result<bool>;
}