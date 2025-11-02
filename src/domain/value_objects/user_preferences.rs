use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    pub id: Uuid,
    pub user_id: Uuid,
    pub dietary_restrictions: Vec<String>,
    pub preferred_cuisines: Vec<String>,
    pub spice_level: i32,
    pub calorie_target: Option<i32>,
    pub budget_range: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserPreferences {
    pub dietary_restrictions: Option<Vec<String>>,
    pub preferred_cuisines: Option<Vec<String>>,
    pub spice_level: Option<i32>,
    pub calorie_target: Option<i32>,
    pub budget_range: Option<i32>,
}