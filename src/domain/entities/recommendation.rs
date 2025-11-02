use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: Uuid,
    pub user_id: Uuid,
    pub food_id: Uuid,
    pub score: BigDecimal,
    pub algorithm_type: String,
    pub context: Option<Value>,
    pub created_at: Option<DateTime<Utc>>,
    pub is_viewed: Option<bool>,
    pub is_interacted: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRecommendation {
    pub user_id: Uuid,
    pub food_id: Uuid,
    pub score: BigDecimal,
    pub algorithm_type: String,
    pub context: Option<Value>,
}