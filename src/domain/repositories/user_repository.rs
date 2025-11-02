use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entities::user::{User, CreateUser, UpdateUser};
use crate::domain::repositories::Result;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: CreateUser) -> Result<User>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>>;
    async fn update(&self, id: Uuid, user: UpdateUser) -> Result<Option<User>>;
    async fn delete(&self, id: Uuid) -> Result<bool>;
    async fn exists_by_username(&self, username: &str) -> Result<bool>;
    async fn exists_by_email(&self, email: &str) -> Result<bool>;
}