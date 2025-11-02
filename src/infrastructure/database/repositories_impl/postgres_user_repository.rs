use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::entities::user::{User, CreateUser, UpdateUser};
use crate::domain::repositories::{user_repository::UserRepository, Result as RepositoryResult};
use crate::infrastructure::database::Database;

pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(database: &Database) -> Self {
        Self {
            pool: database.pool().clone(),
        }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: CreateUser) -> RepositoryResult<User> {
        let user_id = Uuid::new_v4();

        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, username, email, password_hash)
            VALUES ($1, $2, $3, $4)
            RETURNING id, username, email, password_hash, created_at, updated_at
            "#,
            user_id,
            user.username,
            user.email,
            user.password
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key value violates unique constraint") {
                if e.to_string().contains("users_username_key") {
                    crate::domain::repositories::RepositoryError::Conflict("Username already exists".to_string())
                } else if e.to_string().contains("users_email_key") {
                    crate::domain::repositories::RepositoryError::Conflict("Email already exists".to_string())
                } else {
                    crate::domain::repositories::RepositoryError::Database(e.to_string())
                }
            } else {
                crate::domain::repositories::RepositoryError::Database(e.to_string())
            }
        })?;

        Ok(user)
    }

    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<User>> {
        let user = sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(user)
    }

    async fn find_by_username(&self, username: &str) -> RepositoryResult<Option<User>> {
        let user = sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE username = $1",
            username
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(user)
    }

    async fn find_by_email(&self, email: &str) -> RepositoryResult<Option<User>> {
        let user = sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE email = $1",
            email
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(user)
    }

    async fn update(&self, id: Uuid, user: UpdateUser) -> RepositoryResult<Option<User>> {
        let updated_user = if let Some(username) = user.username {
            if let Some(email) = user.email {
                sqlx::query_as!(
                    User,
                    r#"
                    UPDATE users
                    SET username = $2, email = $3
                    WHERE id = $1
                    RETURNING id, username, email, password_hash, created_at, updated_at
                    "#,
                    id,
                    username,
                    email
                )
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?
            } else {
                sqlx::query_as!(
                    User,
                    r#"
                    UPDATE users
                    SET username = $2
                    WHERE id = $1
                    RETURNING id, username, email, password_hash, created_at, updated_at
                    "#,
                    id,
                    username
                )
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?
            }
        } else if let Some(email) = user.email {
            sqlx::query_as!(
                User,
                r#"
                UPDATE users
                SET email = $2
                WHERE id = $1
                RETURNING id, username, email, password_hash, created_at, updated_at
                "#,
                id,
                email
            )
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?
        } else {
            None
        };

        Ok(updated_user)
    }

    async fn delete(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query!("DELETE FROM users WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }

    async fn exists_by_username(&self, username: &str) -> RepositoryResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE username = $1)",
            username
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(exists.exists.unwrap_or(false))
    }

    async fn exists_by_email(&self, email: &str) -> RepositoryResult<bool> {
        let exists = sqlx::query!(
            "SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)",
            email
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(exists.exists.unwrap_or(false))
    }
}