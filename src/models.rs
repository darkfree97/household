use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// Продукти що купуються і можуть використовуватися у рецептах
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Product {
    pub id: Option<u64>,
    pub name: String,
}

// Рецепти приготування страв
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RecipeShort {
    pub id: Option<u64>,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Recipe {
    pub id: Option<u64>,
    pub name: String,
    pub prescription: String,

    #[sqlx(skip)]
    #[serde(skip_deserializing)]
    pub products: Vec<Product>,
}

// Товарний чек із магазину
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Receipt {
    pub id: Option<u64>,
    #[serde(default = "Utc::now")]
    pub created_at: DateTime<Utc>,

    #[sqlx(skip)]
    #[serde(skip_deserializing)]
    pub products: Vec<ActualProduct>,
}

// Продукт з чека
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ActualProduct {
    pub id: Option<u64>,
    pub product_id: u64,
    #[serde(skip_deserializing)]
    pub product_name: String,
    #[serde(skip_deserializing)]
    pub receipt_id: u64,
    #[serde(default = "default_count")]
    pub count: u8,
    #[serde(default)]
    pub used_count: u8,
    pub price: Option<f64>,
    pub expires: Option<NaiveDate>,
    pub barcode: Option<String>,

    // Обчислюється як used_count >= count
    #[serde(skip_deserializing)]
    pub used_up: bool,
}

fn default_count() -> u8 {
    1
}

// Продукт у наявності: сумарний залишок з усіх чеків і найближчий термін придатності
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AvailableProduct {
    pub id: u64,
    pub name: String,
    pub remaining: i64,
    pub expires: Option<NaiveDate>,
}

// Ідея рецепта від Claude: лише назва і короткий опис
#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeIdea {
    pub name: String,
    #[serde(default)]
    pub description: String,
}
