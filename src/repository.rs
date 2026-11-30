use crate::models::Product;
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

pub async fn update_product(pool: &SqlitePool, id: i64, name: &str) -> Result<Product, sqlx::Error> {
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