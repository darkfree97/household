use actix_web::HttpResponse;
use actix_web::body::BoxBody;
use actix_web::error::ResponseError;
use actix_web::http::StatusCode;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    DB(#[from] sqlx::Error),

    #[error("migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
}

#[derive(Debug, Serialize, Deserialize)]
struct ErrorMessage {
    error: String,
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match *self {
            AppError::DB(sqlx::Error::RowNotFound) => StatusCode::NOT_FOUND,
            AppError::DB(sqlx::Error::Database(ref e))
                if !matches!(e.kind(), sqlx::error::ErrorKind::Other) =>
            {
                StatusCode::BAD_REQUEST
            }
            AppError::DB(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Migration(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse<BoxBody> {
        HttpResponse::build(self.status_code()).json(ErrorMessage {
            error: self.to_string(),
        })
    }
}
