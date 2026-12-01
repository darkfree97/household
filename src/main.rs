pub mod errors;
pub mod models;
pub mod repository;

use crate::errors::AppError;
use crate::models::{Product, Recipe, RecipeShort};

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

#[get("/recipes/{id}")]
#[tracing::instrument]
async fn get_recipe(
    id: web::Path<i64>,
    pool: web::Data<SqlitePool>,
) -> ActixResult<Json<Recipe>, AppError> {
    Ok(Json(repository::get_recipe(pool.get_ref(), *id).await?))
}

#[actix_web::main]
async fn main() -> Result<(), IoError> {
    let log_filter =
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let log_subscriber = tracing_subscriber::fmt().with_env_filter(log_filter).json();
    log_subscriber.init();

    let db_url = std::env::var("DATABASE_URL")
        .map_err(|_| IoError::new(IoErrorKind::NotFound, "DATABASE_URL is not set"))?;
    let pool = SqlitePool::connect(&db_url)
        .await
        .map_err(|e| IoError::new(IoErrorKind::Other, e))?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(|e| IoError::new(IoErrorKind::Other, e))?;

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .app_data(web::Data::new(pool.clone()))
            .service(index)
            .service(list_products)
            .service(get_product)
            .service(create_product)
            .service(update_product)
            .service(delete_product)
            .service(get_recipes)
            .service(get_recipe)
    })
    .bind(("0.0.0.0", 8000))?
    .run();

    server.await
}
