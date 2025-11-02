use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FoodCategory {
    Appetizer,
    MainCourse,
    Dessert,
    Beverage,
    Snack,
    Soup,
    Salad,
    Other(String),
}

impl Default for FoodCategory {
    fn default() -> Self {
        FoodCategory::Other("".to_string())
    }
}

impl From<String> for FoodCategory {
    fn from(s: String) -> Self {
        match s.to_lowercase().as_str() {
            "appetizer" | "开胃菜" => FoodCategory::Appetizer,
            "main course" | "主菜" => FoodCategory::MainCourse,
            "dessert" | "甜点" => FoodCategory::Dessert,
            "beverage" | "饮品" => FoodCategory::Beverage,
            "snack" | "小吃" => FoodCategory::Snack,
            "soup" | "汤" => FoodCategory::Soup,
            "salad" | "沙拉" => FoodCategory::Salad,
            _ => FoodCategory::Other(s),
        }
    }
}