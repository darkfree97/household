use chrono::{NaiveDate, NaiveDateTime};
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
#[derive(Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub id: Option<u64>,
    pub created_at: NaiveDateTime,
}

// Продукт з чека
pub struct ActualProduct {
    pub id: Option<u64>,
    pub product: Product,
    pub receipt: Receipt,
    pub count: u8,
    pub used_count: u8,
    pub price: f64,
    pub expires: Option<NaiveDate>,
    pub barcode: Option<String>,
    pub used_up: bool,
}
