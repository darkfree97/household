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
    pub price: f64,
    pub expires: Option<NaiveDate>,
}

// enum VolumeUnits {
//     Liter,
//     Milliliter,
// }
//
// enum WeightUnits {
//     Gram,
//     Kilogram,
//     Milligram,
// }
//
// enum Quantity {
//     VolumeUnits(VolumeUnits),
//     WeightUnits(WeightUnits),
//     Quantity,
//     Unknown(String),
// }
//
// impl From<&str> for Quantity {
//     fn from(s: &str) -> Self {
//         match s {
//             "л." => Quantity::VolumeUnits(VolumeUnits::Liter),
//             "мл." => Quantity::VolumeUnits(VolumeUnits::Milliliter),
//             "г." => Quantity::WeightUnits(WeightUnits::Gram),
//             "кг." => Quantity::WeightUnits(WeightUnits::Kilogram),
//             "мг." => Quantity::WeightUnits(WeightUnits::Milligram),
//             "шт." => Quantity::Quantity,
//             _ => Quantity::Unknown(format!("{s} - невідома одиниця вимірювання")),
//         }
//     }
// }
//
// impl Into<String> for Quantity {
//     fn into(self) -> String {
//         match self {
//             Quantity::VolumeUnits(vol) => match vol {
//                 VolumeUnits::Liter => "л.".to_string(),
//                 VolumeUnits::Milliliter => "мл.".to_string(),
//             },
//             Quantity::WeightUnits(weight) => match weight {
//                 WeightUnits::Gram => "г.".to_string(),
//                 WeightUnits::Kilogram => "кг.".to_string(),
//                 WeightUnits::Milligram => "мг.".to_string(),
//             },
//             Quantity::Quantity => "шт.".to_string(),
//             Quantity::Unknown(s) => s
//                 .strip_suffix(" - невідома одиниця вимірювання")
//                 .unwrap_or(s.as_str())
//                 .to_string(),
//         }
//     }
// }
