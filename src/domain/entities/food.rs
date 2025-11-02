use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Food {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub cuisine: Option<String>,
    pub category: Option<String>,
    pub spice_level: Option<i32>,
    pub price_level: Option<i32>,
    pub calories: Option<i32>,
    pub preparation_time: Option<i32>,
    pub dietary_tags: Option<Vec<String>>,
    pub ingredients: Option<Vec<String>>,
    pub image_url: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFood {
    pub name: String,
    pub description: Option<String>,
    pub cuisine: Option<String>,
    pub category: Option<String>,
    pub spice_level: i32,
    pub price_level: i32,
    pub calories: Option<i32>,
    pub preparation_time: Option<i32>,
    pub dietary_tags: Vec<String>,
    pub ingredients: Vec<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFood {
    pub name: Option<String>,
    pub description: Option<String>,
    pub cuisine: Option<String>,
    pub category: Option<String>,
    pub spice_level: Option<i32>,
    pub price_level: Option<i32>,
    pub calories: Option<i32>,
    pub preparation_time: Option<i32>,
    pub dietary_tags: Option<Vec<String>>,
    pub ingredients: Option<Vec<String>>,
    pub image_url: Option<String>,
}