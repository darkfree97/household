pub mod claude;
pub mod errors;
pub mod models;
pub mod recipe_generator;
pub mod repository;

use crate::claude::ClaudeClient;
use crate::errors::AppError;
use crate::models::{
    ActualProduct, AvailableProduct, Product, Receipt, Recipe, RecipeIdea, RecipeShort,
};

use actix_web::web::Json;
use actix_web::{App, HttpServer, Responder, Result as ActixResult, delete, get, post, put, web};
use sqlx::sqlite::SqlitePool;
use std::io::{Error as IoError, ErrorKind as IoErrorKind};
use tracing_actix_web::TracingLogger;

#[get("/")]
#[tracing::instrument]
async fn index(pool: web::Data<SqlitePool>) -> impl Responder {
    tracing::info!("index called");
    "ok"
}

#[get("/products")]
#[tracing::instrument(skip(pool))]
async fn list_products(pool: web::Data<SqlitePool>) -> ActixResult<Json<Vec<Product>>, AppError> {
    Ok(Json(repository::get_products(pool.get_ref()).await?))
}

#[get("/products/available")]
#[tracing::instrument(skip(pool))]
async fn get_available_products(
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Vec<AvailableProduct>>, AppError> {
    Ok(Json(
        repository::get_available_products(pool.get_ref()).await?,
    ))
}

#[get("/products/{id}")]
#[tracing::instrument(skip(pool))]
async fn get_product(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Product>, AppError> {
    Ok(Json(repository::get_product(pool.get_ref(), *id).await?))
}

#[post("/products")]
#[tracing::instrument(skip(pool))]
async fn create_product(
    body: Json<Product>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Product>, AppError> {
    Ok(Json(
        repository::create_product(pool.get_ref(), &*body.name).await?,
    ))
}

#[put("/products/{id}")]
#[tracing::instrument(skip(pool))]
async fn update_product(
    id: web::Path<i64>,
    body: Json<Product>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Product>, AppError> {
    Ok(Json(
        repository::update_product(pool.get_ref(), *id, &*body.name).await?,
    ))
}

#[delete("/products/{id}")]
#[tracing::instrument(skip(pool))]
async fn delete_product(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<bool>, AppError> {
    Ok(Json(repository::delete_product(pool.get_ref(), *id).await?))
}

#[get("/recipes")]
#[tracing::instrument]
async fn get_recipes(pool: web::Data<SqlitePool>) -> ActixResult<Json<Vec<RecipeShort>>, AppError> {
    Ok(Json(repository::get_recipes(pool.get_ref()).await?))
}

#[get("/recipes/available")]
#[tracing::instrument(skip(pool))]
async fn get_available_recipes(
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Vec<RecipeShort>>, AppError> {
    Ok(Json(
        repository::get_available_recipes(pool.get_ref()).await?,
    ))
}

#[get("/recipes/ideas")]
#[tracing::instrument(skip(pool, claude))]
async fn suggest_recipes(
    pool: web::Data<SqlitePool>,
    claude: web::Data<ClaudeClient>,
) -> ActixResult<Json<Vec<RecipeIdea>>, AppError> {
    let products = repository::get_available_products(pool.get_ref()).await?;
    let existing: Vec<String> = repository::get_recipes(pool.get_ref())
        .await?
        .into_iter()
        .map(|r| r.name)
        .collect();
    Ok(Json(
        recipe_generator::suggest_recipes(&claude, &products, &existing).await?,
    ))
}

#[post("/recipes/generate")]
#[tracing::instrument(skip(pool, claude))]
async fn generate_recipe(
    body: Json<RecipeIdea>,
    pool: web::Data<SqlitePool>,
    claude: web::Data<ClaudeClient>,
) -> ActixResult<Json<Recipe>, AppError> {
    let products = repository::get_available_products(pool.get_ref()).await?;
    Ok(Json(
        recipe_generator::generate_recipe(&claude, &products, &body).await?,
    ))
}

#[get("/recipes/{id}")]
#[tracing::instrument]
async fn get_recipe(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Recipe>, AppError> {
    Ok(Json(repository::get_recipe(pool.get_ref(), *id).await?))
}

#[post("/recipes")]
#[tracing::instrument]
async fn create_recipe(
    body: Json<Recipe>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Recipe>, AppError> {
    Ok(Json(
        repository::create_recipe(pool.get_ref(), &*body).await?,
    ))
}

#[put("/recipes/{id}")]
#[tracing::instrument]
async fn update_recipe(
    id: web::Path<i64>,
    body: Json<Recipe>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Recipe>, AppError> {
    Ok(Json(
        repository::update_recipe(pool.get_ref(), *id, &*body).await?,
    ))
}

#[delete("/recipes/{id}")]
#[tracing::instrument(skip(pool))]
async fn delete_recipe(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<bool>, AppError> {
    Ok(Json(repository::delete_recipe(pool.get_ref(), *id).await?))
}

#[post("/recipes/{recipe_id}/products/{product_id}")]
#[tracing::instrument]
async fn add_product_to_recipe(
    path: web::Path<(i64, i64)>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<bool>, AppError> {
    let (recipe_id, product_id) = path.into_inner();
    Ok(Json(
        repository::add_product_to_recipe(pool.get_ref(), recipe_id, product_id).await?,
    ))
}

#[delete("/recipes/{recipe_id}/products/{product_id}")]
#[tracing::instrument]
async fn remove_product_from_recipe(
    path: web::Path<(i64, i64)>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<bool>, AppError> {
    let (recipe_id, product_id) = path.into_inner();
    Ok(Json(
        repository::remove_product_from_recipe(pool.get_ref(), recipe_id, product_id).await?,
    ))
}

#[get("/receipts")]
#[tracing::instrument(skip(pool))]
async fn get_receipts(pool: web::Data<SqlitePool>) -> ActixResult<Json<Vec<Receipt>>, AppError> {
    Ok(Json(repository::get_receipts(pool.get_ref()).await?))
}

#[get("/receipts/{id}")]
#[tracing::instrument(skip(pool))]
async fn get_receipt(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Receipt>, AppError> {
    Ok(Json(repository::get_receipt(pool.get_ref(), *id).await?))
}

#[post("/receipts")]
#[tracing::instrument(skip(pool))]
async fn create_receipt(
    body: Json<Receipt>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Receipt>, AppError> {
    Ok(Json(
        repository::create_receipt(pool.get_ref(), &*body).await?,
    ))
}

#[put("/receipts/{id}")]
#[tracing::instrument(skip(pool))]
async fn update_receipt(
    id: web::Path<i64>,
    body: Json<Receipt>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Receipt>, AppError> {
    Ok(Json(
        repository::update_receipt(pool.get_ref(), *id, &*body).await?,
    ))
}

#[delete("/receipts/{id}")]
#[tracing::instrument(skip(pool))]
async fn delete_receipt(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<bool>, AppError> {
    Ok(Json(repository::delete_receipt(pool.get_ref(), *id).await?))
}

#[get("/receipts/{receipt_id}/products/{id}")]
#[tracing::instrument(skip(pool))]
async fn get_receipt_product(
    path: web::Path<(i64, i64)>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<ActualProduct>, AppError> {
    let (receipt_id, id) = path.into_inner();
    Ok(Json(
        repository::get_receipt_product(pool.get_ref(), receipt_id, id).await?,
    ))
}

#[post("/receipts/{receipt_id}/products")]
#[tracing::instrument(skip(pool))]
async fn add_product_to_receipt(
    receipt_id: web::Path<i64>,
    body: Json<ActualProduct>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<ActualProduct>, AppError> {
    Ok(Json(
        repository::add_product_to_receipt(pool.get_ref(), *receipt_id, &*body).await?,
    ))
}

#[put("/receipts/{receipt_id}/products/{id}")]
#[tracing::instrument(skip(pool))]
async fn update_receipt_product(
    path: web::Path<(i64, i64)>,
    body: Json<ActualProduct>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<ActualProduct>, AppError> {
    let (receipt_id, id) = path.into_inner();
    Ok(Json(
        repository::update_receipt_product(pool.get_ref(), receipt_id, id, &*body).await?,
    ))
}

#[delete("/receipts/{receipt_id}/products/{id}")]
#[tracing::instrument(skip(pool))]
async fn remove_product_from_receipt(
    path: web::Path<(i64, i64)>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<bool>, AppError> {
    let (receipt_id, id) = path.into_inner();
    Ok(Json(
        repository::remove_product_from_receipt(pool.get_ref(), receipt_id, id).await?,
    ))
}

#[get("/barcodes/{barcode}")]
#[tracing::instrument(skip(pool))]
async fn find_by_barcode(
    barcode: web::Path<String>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<ActualProduct>, AppError> {
    Ok(Json(
        repository::find_by_barcode(pool.get_ref(), &barcode).await?,
    ))
}

#[actix_web::main]
async fn main() -> Result<(), IoError> {
    dotenvy::dotenv().ok();

    let log_filter =
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let log_subscriber = tracing_subscriber::fmt().with_env_filter(log_filter).json();
    log_subscriber.init();

    let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = match std::env::var("SERVER_PORT") {
        Ok(port) => port.parse().map_err(|_| {
            IoError::new(
                IoErrorKind::InvalidInput,
                format!("SERVER_PORT is not a valid port: {port}"),
            )
        })?,
        Err(_) => 8080,
    };
    let db_url = std::env::var("DATABASE_URL")
        .map_err(|_| IoError::new(IoErrorKind::NotFound, "DATABASE_URL is not set"))?;
    let pool = SqlitePool::connect(&db_url)
        .await
        .map_err(|e| IoError::new(IoErrorKind::Other, e))?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(|e| IoError::new(IoErrorKind::Other, e))?;

    let claude = ClaudeClient::from_env();

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(claude.clone()))
            .service(index)
            .service(list_products)
            .service(get_available_products)
            .service(get_product)
            .service(create_product)
            .service(update_product)
            .service(delete_product)
            .service(get_recipes)
            .service(get_available_recipes)
            .service(suggest_recipes)
            .service(generate_recipe)
            .service(get_recipe)
            .service(create_recipe)
            .service(update_recipe)
            .service(delete_recipe)
            .service(add_product_to_recipe)
            .service(remove_product_from_recipe)
            .service(get_receipts)
            .service(get_receipt)
            .service(create_receipt)
            .service(update_receipt)
            .service(delete_receipt)
            .service(get_receipt_product)
            .service(add_product_to_receipt)
            .service(update_receipt_product)
            .service(remove_product_from_receipt)
            .service(find_by_barcode)
    })
    .bind((host, port))?
    .run();

    server.await
}
