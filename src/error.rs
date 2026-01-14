use actix_web::{HttpResponse, ResponseError};
use std::fmt;

#[derive(Debug)]
pub enum ApiError {
    DatabaseError(String),
    RedisError(String),
    SerializationError(String),
    NotFound(String),
    InternalError(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            ApiError::RedisError(msg) => write!(f, "Redis error: {}", msg),
            ApiError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            ApiError::NotFound(msg) => write!(f, "Not found: {}", msg),
            ApiError::InternalError(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::NotFound(msg) => {
                HttpResponse::NotFound().json(serde_json::json!({
                    "error": msg
                }))
            }
            ApiError::DatabaseError(msg) => {
                eprintln!("Database error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Internal server error"
                }))
            }
            ApiError::RedisError(msg) => {
                eprintln!("Redis error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Internal server error"
                }))
            }
            ApiError::SerializationError(msg) => {
                eprintln!("Serialization error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Internal server error"
                }))
            }
            ApiError::InternalError(msg) => {
                eprintln!("Internal error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Internal server error"
                }))
            }
        }
    }
}

// Convert from anyhow::Error to ApiError
impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        let error_msg = err.to_string();
        
        if error_msg.contains("NotFound") {
            ApiError::NotFound("Resource not found".to_string())
        } else if error_msg.contains("Redis") || error_msg.contains("redis") {
            ApiError::RedisError(error_msg)
        } else if error_msg.contains("database") || error_msg.contains("Database") {
            ApiError::DatabaseError(error_msg)
        } else if error_msg.contains("serialize") || error_msg.contains("deserialize") {
            ApiError::SerializationError(error_msg)
        } else {
            ApiError::InternalError(error_msg)
        }
    }
}

// Convert from diesel::result::Error to ApiError
impl From<diesel::result::Error> for ApiError {
    fn from(err: diesel::result::Error) -> Self {
        match err {
            diesel::result::Error::NotFound => {
                ApiError::NotFound("Article not found".to_string())
            }
            _ => ApiError::DatabaseError(err.to_string()),
        }
    }
}

// Convert from diesel::r2d2::PoolError to ApiError
impl From<diesel::r2d2::PoolError> for ApiError {
    fn from(err: diesel::r2d2::PoolError) -> Self {
        ApiError::DatabaseError(format!("Connection pool error: {}", err))
    }
}

// Convert from redis::RedisError to ApiError
impl From<redis::RedisError> for ApiError {
    fn from(err: redis::RedisError) -> Self {
        ApiError::RedisError(err.to_string())
    }
}

// Convert from serde_json::Error to ApiError
impl From<serde_json::Error> for ApiError {
    fn from(err: serde_json::Error) -> Self {
        ApiError::SerializationError(err.to_string())
    }
}