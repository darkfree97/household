pub mod errors;
pub mod repository;
pub mod models;

use actix_web::{get, web, App, HttpServer, Responder};
use sqlx::sqlite::SqlitePool;
use tracing_actix_web::TracingLogger;
use std::io::{Error as IoError, ErrorKind as IoErrorKind};

#[get("/")]
#[tracing::instrument]
async fn index(pool: web::Data<SqlitePool>) -> impl Responder {
    tracing::info!("index called");
    "ok"
}

#[actix_web::main]
async fn main() -> Result<(), IoError> {
    let log_filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let log_subscriber = tracing_subscriber::fmt().with_env_filter(log_filter).json();
    log_subscriber.init();

    let db_url = std::env::var("DATABASE_URL").map_err(|_| IoError::new(IoErrorKind::NotFound, "DATABASE_URL is not set"))?;
    let pool = SqlitePool::connect(&db_url).await.map_err(|e| IoError::new(IoErrorKind::Other, e))?;
    sqlx::migrate!().run(&pool).await.map_err(|e| IoError::new(IoErrorKind::Other, e))?;

    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .app_data(web::Data::new(pool.clone()))
            .service(index)
    })
        .bind(("0.0.0.0", 8000))?
    .run();

    server.await
}
