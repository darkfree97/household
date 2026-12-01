use crate::models::{Product, Recipe, RecipeShort};
use sqlx::SqlitePool;

pub async fn get_products(pool: &SqlitePool) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>("select * from products")
        .fetch_all(pool)
        .await
}

pub async fn get_product(pool: &SqlitePool, id: i64) -> Result<Product, sqlx::Error> {
    sqlx::query_as::<_, Product>("select * from products where id = $1 limit 1")
        .bind(id)
        .fetch_one(pool)
        .await
}

pub async fn create_product(pool: &SqlitePool, name: &str) -> Result<Product, sqlx::Error> {
    sqlx::query_as::<_, Product>("insert into products (name) values ($1) RETURNING *")
        .bind(name)
        .fetch_one(pool)
        .await
}

pub async fn update_product(
    pool: &SqlitePool,
    id: i64,
    name: &str,
) -> Result<Product, sqlx::Error> {
    sqlx::query_as::<_, Product>("update products set name = $2 where id = $1 returning *")
        .bind(id)
        .bind(name)
        .fetch_one(pool)
        .await
}

pub async fn delete_product(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM products WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn get_recipes(pool: &SqlitePool) -> Result<Vec<RecipeShort>, sqlx::Error> {
    sqlx::query_as::<_, RecipeShort>("select id, name from recipe")
        .fetch_all(pool)
        .await
}

pub async fn get_recipe(pool: &SqlitePool, id: i64) -> Result<Recipe, sqlx::Error> {
    let mut recipe = sqlx::query_as::<_, Recipe>("select * from recipe where id = $1 limit 1")
        .bind(id)
        .fetch_one(pool)
        .await?;

    let products = sqlx::query_as::<_, Product>("select id, name from recipe_products rp inner join products on products.id = rp.product_id where rp.recipe_id = $1").bind(id).fetch_all(pool).await?;
    recipe.products = products;

    Ok(recipe)
}

pub async fn create_recipe(pool: &SqlitePool, recipe: &Recipe) -> Result<Recipe, sqlx::Error> {
    sqlx::query_as::<_, Recipe>(
        "insert into recipe (name, prescription) values ($1, $2) RETURNING *",
    )
    .bind(&recipe.name)
    .bind(&recipe.prescription)
    .fetch_one(pool)
    .await
}

pub async fn update_recipe(
    pool: &SqlitePool,
    id: i64,
    recipe: &Recipe,
) -> Result<Recipe, sqlx::Error> {
    sqlx::query_as::<_, Recipe>(
        "update recipe set name = $2, prescription = $3 where id = $1 returning *",
    )
    .bind(id)
    .bind(&recipe.name)
    .bind(&recipe.prescription)
    .fetch_one(pool)
    .await
}

pub async fn delete_recipe(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM recipe WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn add_product_to_recipe(
    pool: &SqlitePool,
    recipe_id: i64,
    product_id: i64,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("INSERT INTO recipe_products (recipe_id, product_id) values($1, $2)")
        .bind(&recipe_id)
        .bind(&product_id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

pub async fn remove_product_from_recipe(
    pool: &SqlitePool,
    recipe_id: i64,
    product_id: i64,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM recipe_products WHERE recipe_id=$1 AND product_id=$2")
        .bind(&recipe_id)
        .bind(&product_id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}
