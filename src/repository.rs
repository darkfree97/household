use crate::models::{ActualProduct, AvailableProduct, Product, Receipt, Recipe, RecipeShort};
use chrono::{DateTime, Utc};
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

// Продукти, які не використані повністю і не прострочені
pub async fn get_available_products(
    pool: &SqlitePool,
) -> Result<Vec<AvailableProduct>, sqlx::Error> {
    sqlx::query_as::<_, AvailableProduct>(
        "select p.id, p.name, sum(rp.count - rp.used_count) as remaining, min(rp.expires) as expires
         from receipt_products rp inner join products p on p.id = rp.product_id
         where rp.used_count < rp.count and (rp.expires is null or rp.expires >= date('now'))
         group by p.id, p.name
         order by p.name",
    )
    .fetch_all(pool)
    .await
}

pub async fn get_available_recipes(pool: &SqlitePool) -> Result<Vec<RecipeShort>, sqlx::Error> {
    sqlx::query_as::<_, RecipeShort>(
        "select r.id, r.name from recipe r
         where exists (select 1 from recipe_products rp where rp.recipe_id = r.id)
           and not exists (
             select 1 from recipe_products rp
             where rp.recipe_id = r.id
               and rp.product_id not in (
                 select product_id from receipt_products
                 where used_count < count and (expires is null or expires >= date('now'))
               )
           )
         order by r.name",
    )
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

// sqlx приймає лише статичні рядки, тому спільний select через concat!
macro_rules! receipt_product_select {
    () => {
        "select rp.id, rp.product_id, p.name as product_name, rp.receipt_id, rp.count, rp.used_count, rp.price, rp.expires, rp.barcode, rp.used_count >= rp.count as used_up from receipt_products rp inner join products p on p.id = rp.product_id"
    };
}

// Той самий формат, що й у DEFAULT колонки created_at
fn format_created_at(created_at: &DateTime<Utc>) -> String {
    created_at.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

pub async fn get_receipts(pool: &SqlitePool) -> Result<Vec<Receipt>, sqlx::Error> {
    sqlx::query_as::<_, Receipt>("select * from receipt order by created_at desc")
        .fetch_all(pool)
        .await
}

pub async fn get_receipt(pool: &SqlitePool, id: i64) -> Result<Receipt, sqlx::Error> {
    let mut receipt = sqlx::query_as::<_, Receipt>("select * from receipt where id = $1 limit 1")
        .bind(id)
        .fetch_one(pool)
        .await?;

    receipt.products = sqlx::query_as::<_, ActualProduct>(concat!(
        receipt_product_select!(),
        " where rp.receipt_id = $1"
    ))
    .bind(id)
    .fetch_all(pool)
    .await?;

    Ok(receipt)
}

pub async fn create_receipt(pool: &SqlitePool, receipt: &Receipt) -> Result<Receipt, sqlx::Error> {
    sqlx::query_as::<_, Receipt>("insert into receipt (created_at) values ($1) RETURNING *")
        .bind(format_created_at(&receipt.created_at))
        .fetch_one(pool)
        .await
}

pub async fn update_receipt(
    pool: &SqlitePool,
    id: i64,
    receipt: &Receipt,
) -> Result<Receipt, sqlx::Error> {
    sqlx::query_as::<_, Receipt>("update receipt set created_at = $2 where id = $1 returning *")
        .bind(id)
        .bind(format_created_at(&receipt.created_at))
        .fetch_one(pool)
        .await
}

pub async fn delete_receipt(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM receipt_products WHERE receipt_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let res = sqlx::query("DELETE FROM receipt WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(res.rows_affected() > 0)
}

pub async fn get_receipt_product(
    pool: &SqlitePool,
    receipt_id: i64,
    id: i64,
) -> Result<ActualProduct, sqlx::Error> {
    sqlx::query_as::<_, ActualProduct>(concat!(
        receipt_product_select!(),
        " where rp.receipt_id = $1 and rp.id = $2 limit 1"
    ))
    .bind(receipt_id)
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn add_product_to_receipt(
    pool: &SqlitePool,
    receipt_id: i64,
    product: &ActualProduct,
) -> Result<ActualProduct, sqlx::Error> {
    let (id,): (i64,) = sqlx::query_as(
        "insert into receipt_products (receipt_id, product_id, count, used_count, price, expires, barcode) values ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(receipt_id)
    .bind(product.product_id as i64)
    .bind(product.count)
    .bind(product.used_count)
    .bind(product.price)
    .bind(product.expires)
    .bind(&product.barcode)
    .fetch_one(pool)
    .await?;

    get_receipt_product(pool, receipt_id, id).await
}

pub async fn update_receipt_product(
    pool: &SqlitePool,
    receipt_id: i64,
    id: i64,
    product: &ActualProduct,
) -> Result<ActualProduct, sqlx::Error> {
    sqlx::query(
        "update receipt_products set product_id = $3, count = $4, used_count = $5, price = $6, expires = $7, barcode = $8 where receipt_id = $1 and id = $2",
    )
    .bind(receipt_id)
    .bind(id)
    .bind(product.product_id as i64)
    .bind(product.count)
    .bind(product.used_count)
    .bind(product.price)
    .bind(product.expires)
    .bind(&product.barcode)
    .execute(pool)
    .await?;

    get_receipt_product(pool, receipt_id, id).await
}

pub async fn remove_product_from_receipt(
    pool: &SqlitePool,
    receipt_id: i64,
    id: i64,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM receipt_products WHERE receipt_id = $1 AND id = $2")
        .bind(receipt_id)
        .bind(id)
        .execute(pool)
        .await?;

    Ok(res.rows_affected() > 0)
}

// Остання покупка з таким штрихкодом, для автозаповнення форми
pub async fn find_by_barcode(
    pool: &SqlitePool,
    barcode: &str,
) -> Result<ActualProduct, sqlx::Error> {
    sqlx::query_as::<_, ActualProduct>(concat!(
        receipt_product_select!(),
        " inner join receipt r on r.id = rp.receipt_id where rp.barcode = $1 order by r.created_at desc, rp.id desc limit 1"
    ))
    .bind(barcode)
    .fetch_one(pool)
    .await
}
