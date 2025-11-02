use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::entities::rating::{Rating, CreateRating, UpdateRating};
use crate::domain::repositories::{rating_repository::RatingRepository, Result as RepositoryResult};
use crate::infrastructure::database::Database;

pub struct PostgresRatingRepository {
    pool: PgPool,
}

impl PostgresRatingRepository {
    pub fn new(database: &Database) -> Self {
        Self {
            pool: database.pool().clone(),
        }
    }
}

#[async_trait]
impl RatingRepository for PostgresRatingRepository {
    async fn create(&self, rating: CreateRating) -> RepositoryResult<Rating> {
        let rating_id = Uuid::new_v4();

        let rating = sqlx::query_as!(
            Rating,
            r#"
            INSERT INTO ratings (id, user_id, food_id, rating, review)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, user_id, food_id, rating, review, created_at
            "#,
            rating_id,
            rating.user_id,
            rating.food_id,
            rating.rating,
            rating.review
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(rating)
    }

    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Rating>> {
        let rating = sqlx::query_as!(
            Rating,
            "SELECT id, user_id, food_id, rating, review, created_at FROM ratings WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(rating)
    }

    async fn find_by_user(&self, user_id: Uuid, limit: Option<i64>, offset: Option<i64>) -> RepositoryResult<Vec<Rating>> {
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        let ratings = sqlx::query_as!(
            Rating,
            r#"
            SELECT id, user_id, food_id, rating, review, created_at
            FROM ratings
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(ratings)
    }

    async fn find_by_food(&self, food_id: Uuid, limit: Option<i64>, offset: Option<i64>) -> RepositoryResult<Vec<Rating>> {
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        let ratings = sqlx::query_as!(
            Rating,
            r#"
            SELECT id, user_id, food_id, rating, review, created_at
            FROM ratings
            WHERE food_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            food_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(ratings)
    }

    async fn find_by_user_and_food(&self, user_id: Uuid, food_id: Uuid) -> RepositoryResult<Option<Rating>> {
        let rating = sqlx::query_as!(
            Rating,
            "SELECT id, user_id, food_id, rating, review, created_at FROM ratings WHERE user_id = $1 AND food_id = $2",
            user_id,
            food_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(rating)
    }

    async fn update(&self, id: Uuid, rating: UpdateRating) -> RepositoryResult<Option<Rating>> {
        let updated_rating = sqlx::query_as!(
            Rating,
            r#"
            UPDATE ratings
            SET rating = COALESCE($2, rating),
                review = COALESCE($3, review)
            WHERE id = $1
            RETURNING id, user_id, food_id, rating, review, created_at
            "#,
            id,
            rating.rating,
            rating.review
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(updated_rating)
    }

    async fn delete(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query!("DELETE FROM ratings WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }

    async fn get_average_rating(&self, food_id: Uuid) -> RepositoryResult<Option<f64>> {
        let avg_rating = sqlx::query!(
            "SELECT AVG(rating) as avg_rating FROM ratings WHERE food_id = $1",
            food_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(avg_rating.avg_rating.map(|rating| rating.to_string().parse::<f64>().unwrap_or(0.0)))
    }

    async fn count_by_food(&self, food_id: Uuid) -> RepositoryResult<i64> {
        let count = sqlx::query!(
            "SELECT COUNT(*) as count FROM ratings WHERE food_id = $1",
            food_id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(count.count.unwrap_or(0))
    }
}