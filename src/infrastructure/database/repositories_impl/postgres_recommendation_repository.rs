use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::entities::recommendation::{Recommendation, CreateRecommendation};
use crate::domain::repositories::{recommendation_repository::RecommendationRepository, Result as RepositoryResult};
use crate::infrastructure::database::Database;

pub struct PostgresRecommendationRepository {
    pool: PgPool,
}

impl PostgresRecommendationRepository {
    pub fn new(database: &Database) -> Self {
        Self {
            pool: database.pool().clone(),
        }
    }
}

#[async_trait]
impl RecommendationRepository for PostgresRecommendationRepository {
    async fn create(&self, recommendation: CreateRecommendation) -> RepositoryResult<Recommendation> {
        let recommendation_id = Uuid::new_v4();

        let recommendation = sqlx::query_as!(
            Recommendation,
            r#"
            INSERT INTO recommendations (id, user_id, food_id, score, algorithm_type, context)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, user_id, food_id, score, algorithm_type, context, created_at, is_viewed, is_interacted
            "#,
            recommendation_id,
            recommendation.user_id,
            recommendation.food_id,
            recommendation.score,
            recommendation.algorithm_type,
            recommendation.context
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(recommendation)
    }

    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Recommendation>> {
        let recommendation = sqlx::query_as!(
            Recommendation,
            "SELECT id, user_id, food_id, score, algorithm_type, context, created_at, is_viewed, is_interacted FROM recommendations WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(recommendation)
    }

    async fn find_by_user(&self, user_id: Uuid, limit: Option<i64>, offset: Option<i64>) -> RepositoryResult<Vec<Recommendation>> {
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        let recommendations = sqlx::query_as!(
            Recommendation,
            r#"
            SELECT id, user_id, food_id, score, algorithm_type, context, created_at, is_viewed, is_interacted
            FROM recommendations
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

        Ok(recommendations)
    }

    async fn find_unviewed_by_user(&self, user_id: Uuid, limit: Option<i64>) -> RepositoryResult<Vec<Recommendation>> {
        let limit = limit.unwrap_or(20);

        let recommendations = sqlx::query_as!(
            Recommendation,
            r#"
            SELECT id, user_id, food_id, score, algorithm_type, context, created_at, is_viewed, is_interacted
            FROM recommendations
            WHERE user_id = $1 AND is_viewed = false
            ORDER BY score DESC, created_at DESC
            LIMIT $2
            "#,
            user_id,
            limit
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(recommendations)
    }

    async fn mark_as_viewed(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query!(
            "UPDATE recommendations SET is_viewed = true WHERE id = $1",
            id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }

    async fn mark_as_interacted(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query!(
            "UPDATE recommendations SET is_viewed = true, is_interacted = true WHERE id = $1",
            id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }

    async fn delete_old_recommendations(&self, days: i32) -> RepositoryResult<u64> {
        let result = sqlx::query!(
            "DELETE FROM recommendations WHERE created_at < NOW() - INTERVAL '1 day' * $1",
            Some(days as f64)
        )
        .execute(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected())
    }

    async fn get_recommendations_by_algorithm(&self, algorithm: &str, limit: i64) -> RepositoryResult<Vec<Recommendation>> {
        let recommendations = sqlx::query_as!(
            Recommendation,
            r#"
            SELECT id, user_id, food_id, score, algorithm_type, context, created_at, is_viewed, is_interacted
            FROM recommendations
            WHERE algorithm_type = $1
            ORDER BY score DESC
            LIMIT $2
            "#,
            algorithm,
            limit
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(recommendations)
    }

    async fn delete_by_user_and_food(&self, user_id: Uuid, food_id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query!(
            "DELETE FROM recommendations WHERE user_id = $1 AND food_id = $2",
            user_id,
            food_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }
}