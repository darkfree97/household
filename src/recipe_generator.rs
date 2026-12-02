// Генерація рецептів через Claude з продуктів, які є в наявності
use crate::claude::ClaudeClient;
use crate::errors::AppError;
use crate::models::{AvailableProduct, Product, Recipe, RecipeIdea};
use serde::Deserialize;
use serde_json::json;

const SYSTEM: &str = "You are a home cooking assistant for a household app. \
You get the list of products the household currently has, with remaining quantity \
and the nearest expiry date. Suggest dishes that can realistically be cooked mostly \
from these products; common pantry staples (salt, pepper, oil, water, sugar) may be \
assumed. Prefer products that expire soon.";

fn system_prompt(claude: &ClaudeClient) -> String {
    match claude.language() {
        Some(lang) => format!(
            "{SYSTEM} Write all text (names, descriptions, recipes) in the language of the locale \"{lang}\"."
        ),
        None => format!("{SYSTEM} Write in the same language as the product names."),
    }
}

#[derive(Deserialize)]
struct Ideas {
    ideas: Vec<RecipeIdea>,
}

#[derive(Deserialize)]
struct GeneratedRecipe {
    name: String,
    prescription: String,
    product_ids: Vec<u64>,
}

fn products_list(products: &[AvailableProduct]) -> String {
    products
        .iter()
        .map(|p| {
            let expires = p
                .expires
                .map(|d| format!(", expires {d}"))
                .unwrap_or_default();
            format!(
                "- id {}: {} (remaining {}{expires})",
                p.id, p.name, p.remaining
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ensure_available(products: &[AvailableProduct]) -> Result<(), AppError> {
    if products.is_empty() {
        return Err(AppError::BadRequest("no products available".into()));
    }
    Ok(())
}

pub async fn suggest_recipes(
    claude: &ClaudeClient,
    products: &[AvailableProduct],
    existing_recipes: &[String],
) -> Result<Vec<RecipeIdea>, AppError> {
    ensure_available(products)?;

    let existing = if existing_recipes.is_empty() {
        String::new()
    } else {
        format!(
            "\n\nThe household already has these recipes, do not repeat them:\n{}",
            existing_recipes.join("\n")
        )
    };
    let prompt = format!(
        "Available products:\n{}{existing}\n\nSuggest 5 different dishes. \
         For each give a name and a one-sentence description.",
        products_list(products)
    );
    let schema = json!({
        "type": "object",
        "properties": {
            "ideas": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "description": {"type": "string"}
                    },
                    "required": ["name", "description"],
                    "additionalProperties": false
                }
            }
        },
        "required": ["ideas"],
        "additionalProperties": false
    });

    let ideas: Ideas = claude
        .ask_json(&system_prompt(claude), &prompt, schema)
        .await?;
    // Схема дозволяє порожні рядки, тож відкидаємо порожні ідеї замість того, щоб віддати їх клієнту
    let ideas: Vec<RecipeIdea> = ideas
        .ideas
        .into_iter()
        .filter(|i| !i.name.trim().is_empty())
        .collect();
    if ideas.is_empty() {
        return Err(AppError::Claude("returned no recipe ideas".into()));
    }
    Ok(ideas)
}

// Повертає рецепт у структурі застосунку, але не зберігає його
pub async fn generate_recipe(
    claude: &ClaudeClient,
    products: &[AvailableProduct],
    idea: &RecipeIdea,
) -> Result<Recipe, AppError> {
    ensure_available(products)?;

    let prompt = format!(
        "Available products:\n{}\n\nWrite a detailed recipe for: {}\n{}\n\n\
         In prescription give quantities and numbered cooking steps as plain text. \
         In product_ids list the ids of the available products the recipe uses.",
        products_list(products),
        idea.name,
        idea.description
    );
    let ids: Vec<u64> = products.iter().map(|p| p.id).collect();
    let schema = json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"},
            "prescription": {"type": "string"},
            "product_ids": {"type": "array", "items": {"type": "integer", "enum": ids}}
        },
        "required": ["name", "prescription", "product_ids"],
        "additionalProperties": false
    });

    let generated: GeneratedRecipe = claude
        .ask_json(&system_prompt(claude), &prompt, schema)
        .await?;
    if generated.name.trim().is_empty() || generated.prescription.trim().is_empty() {
        return Err(AppError::Claude("returned an empty recipe".into()));
    }
    let mut recipe_products: Vec<Product> = products
        .iter()
        .filter(|p| generated.product_ids.contains(&p.id))
        .map(|p| Product {
            id: Some(p.id),
            name: p.name.clone(),
        })
        .collect();
    recipe_products.dedup_by_key(|p| p.id);

    Ok(Recipe {
        id: None,
        name: generated.name,
        prescription: generated.prescription,
        products: recipe_products,
    })
}
