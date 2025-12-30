use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Wrong credentials")]
    WrongCredentials,
    #[error("Missing credentials")]
    MissingCredentials,
    #[error("Token creation error")]
    TokenCreation,
    #[error("Invalid token")]
    InvalidToken,
    #[error("Wrong password")]
    WrongPassword,
    #[error(transparent)]
    Unexpected(#[from] anyhow::Error),
    #[error(transparent)]
    SqlError(#[from] sqlx::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::WrongCredentials => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::MissingCredentials => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::TokenCreation => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            AppError::InvalidToken => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::WrongPassword => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::Unexpected(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
            AppError::SqlError(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
        };
        let body = Json(json!({
            "error": error_message,
        }));
        (status, body).into_response()
    }
}
