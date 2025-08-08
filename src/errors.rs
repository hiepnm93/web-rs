use ntex::http::StatusCode;
use ntex::web::{HttpResponse, WebResponseError};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
    
    #[error("JWT error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),
    
    #[error("Bcrypt error: {0}")]
    Bcrypt(#[from] bcrypt::BcryptError),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Anyhow error: {0}")]
    Anyhow(#[from] anyhow::Error),
    
    #[error("Validation error: {message}")]
    Validation { message: String },
    
    #[error("Authentication required")]
    Unauthorized,
    
    #[error("Access forbidden")]
    Forbidden,
    
    #[error("Resource not found")]
    NotFound,
    
    #[error("Internal server error")]
    Internal,
}

impl WebResponseError for ApiError {
    fn error_response(&self, _req: &ntex::web::HttpRequest) -> HttpResponse {
        let status_code = self.status_code();
        let error_message = self.to_string();
        
        tracing::error!("API Error: {} - {}", status_code, error_message);
        
        let response_json = json!({
            "error": {
                "code": status_code.as_u16(),
                "message": error_message,
                "timestamp": chrono::Utc::now().to_rfc3339()
            }
        });
        
        HttpResponse::build(status_code).json(&response_json)
    }

    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::Validation { .. } => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden => StatusCode::FORBIDDEN,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
