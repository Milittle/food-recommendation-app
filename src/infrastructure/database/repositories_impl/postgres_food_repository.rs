use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::entities::food::{Food, CreateFood, UpdateFood};
use crate::domain::repositories::{food_repository::FoodRepository, Result as RepositoryResult};
use crate::infrastructure::database::Database;

pub struct PostgresFoodRepository {
    pool: PgPool,
}

impl PostgresFoodRepository {
    pub fn new(database: &Database) -> Self {
        Self {
            pool: database.pool().clone(),
        }
    }
}

#[async_trait]
impl FoodRepository for PostgresFoodRepository {
    async fn create(&self, food: CreateFood) -> RepositoryResult<Food> {
        let food_id = Uuid::new_v4();

        let food = sqlx::query_as!(
            Food,
            r#"
            INSERT INTO foods (
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            "#,
            food_id,
            food.name,
            food.description,
            food.cuisine,
            food.category,
            food.spice_level,
            food.price_level,
            food.calories,
            food.preparation_time,
            &food.dietary_tags,
            &food.ingredients,
            food.image_url
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(food)
    }

    async fn find_by_id(&self, id: Uuid) -> RepositoryResult<Option<Food>> {
        let food = sqlx::query_as!(
            Food,
            r#"
            SELECT
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            FROM foods
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(food)
    }

    async fn find_all(&self, limit: Option<i64>, offset: Option<i64>) -> RepositoryResult<Vec<Food>> {
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        let foods = sqlx::query_as!(
            Food,
            r#"
            SELECT
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            FROM foods
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(foods)
    }

    async fn find_by_name(&self, name: &str) -> RepositoryResult<Vec<Food>> {
        let foods = sqlx::query_as!(
            Food,
            r#"
            SELECT
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            FROM foods
            WHERE name ILIKE $1
            ORDER BY name
            "#,
            format!("%{}%", name)
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(foods)
    }

    async fn find_by_cuisine(&self, cuisine: &str) -> RepositoryResult<Vec<Food>> {
        let foods = sqlx::query_as!(
            Food,
            r#"
            SELECT
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            FROM foods
            WHERE cuisine = $1
            ORDER BY name
            "#,
            cuisine
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(foods)
    }

    async fn find_by_category(&self, category: &str) -> RepositoryResult<Vec<Food>> {
        let foods = sqlx::query_as!(
            Food,
            r#"
            SELECT
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            FROM foods
            WHERE category = $1
            ORDER BY name
            "#,
            category
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(foods)
    }

    async fn search(&self, query: &str, limit: Option<i64>) -> RepositoryResult<Vec<Food>> {
        let limit = limit.unwrap_or(20);
        let search_pattern = format!("%{}%", query);

        let foods = sqlx::query_as!(
            Food,
            r#"
            SELECT
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            FROM foods
            WHERE name ILIKE $1 OR description ILIKE $1 OR cuisine ILIKE $1
            ORDER BY
                CASE WHEN name ILIKE $1 THEN 1 ELSE 2 END,
                name
            LIMIT $2
            "#,
            search_pattern,
            limit
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(foods)
    }

    async fn update(&self, id: Uuid, food: UpdateFood) -> RepositoryResult<Option<Food>> {
        // For simplicity, use a static query with COALESCE
        let updated_food = sqlx::query_as!(
            Food,
            r#"
            UPDATE foods
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                cuisine = COALESCE($4, cuisine),
                category = COALESCE($5, category),
                spice_level = COALESCE($6, spice_level),
                price_level = COALESCE($7, price_level),
                calories = COALESCE($8, calories),
                preparation_time = COALESCE($9, preparation_time),
                dietary_tags = COALESCE($10, dietary_tags),
                ingredients = COALESCE($11, ingredients),
                image_url = COALESCE($12, image_url)
            WHERE id = $1
            RETURNING
                id, name, description, cuisine, category,
                spice_level, price_level, calories, preparation_time,
                dietary_tags, ingredients, image_url, created_at, updated_at
            "#,
            id,
            food.name,
            food.description,
            food.cuisine,
            food.category,
            food.spice_level,
            food.price_level,
            food.calories,
            food.preparation_time,
            food.dietary_tags.as_deref(),
            food.ingredients.as_deref(),
            food.image_url
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(updated_food)
    }

    async fn delete(&self, id: Uuid) -> RepositoryResult<bool> {
        let result = sqlx::query!("DELETE FROM foods WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(result.rows_affected() > 0)
    }

    async fn count(&self) -> RepositoryResult<i64> {
        let count = sqlx::query!("SELECT COUNT(*) as count FROM foods")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(count.count.unwrap_or(0))
    }

    async fn get_popular(&self, limit: i64) -> RepositoryResult<Vec<Food>> {
        let foods = sqlx::query_as!(
            Food,
            r#"
            SELECT
                f.id, f.name, f.description, f.cuisine, f.category,
                f.spice_level, f.price_level, f.calories, f.preparation_time,
                f.dietary_tags, f.ingredients, f.image_url, f.created_at, f.updated_at
            FROM foods f
            LEFT JOIN ratings r ON f.id = r.food_id
            GROUP BY f.id, f.name, f.description, f.cuisine, f.category,
                     f.spice_level, f.price_level, f.calories, f.preparation_time,
                     f.dietary_tags, f.ingredients, f.image_url, f.created_at, f.updated_at
            ORDER BY COALESCE(AVG(r.rating), 0) DESC NULLS LAST
            LIMIT $1
            "#,
            limit
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| crate::domain::repositories::RepositoryError::Database(e.to_string()))?;

        Ok(foods)
    }
}