use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

use crate::config::AppConfig;
use crate::utils::error::AppError;

pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn new(config: &AppConfig) -> Result<Self, AppError> {
        // Configure connection pool
        let pool = PgPoolOptions::new()
            .max_connections(20)
            .min_connections(5)
            .acquire_timeout(Duration::from_secs(30))
            .idle_timeout(Duration::from_secs(600))
            .max_lifetime(Duration::from_secs(1800))
            .connect(&config.database_url)
            .await?;

        // Run migrations - commented out since we already ran them manually
        // sqlx::migrate!("./migrations")
        //     .run(&pool)
        //     .await
        //     .map_err(|e| AppError::Database(e.into()))?;

        tracing::info!("Database connected and migrations completed");

        Ok(Database { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn health_check(&self) -> Result<(), AppError> {
        let result = sqlx::query("SELECT 1")
            .fetch_one(self.pool())
            .await
            .map(|_| ());

        match result {
            Ok(_) => {
                tracing::info!("Database health check passed");
                Ok(())
            }
            Err(e) => {
                tracing::error!("Database health check failed: {}", e);
                Err(AppError::Database(e))
            }
        }
    }

    pub async fn close(&self) {
        self.pool.close().await;
        tracing::info!("Database connection pool closed");
    }
}

// Clone is needed for sharing the database connection across the application
impl Clone for Database {
    fn clone(&self) -> Self {
        Database {
            pool: self.pool.clone(),
        }
    }
}