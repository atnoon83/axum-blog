use axum::{
    Router,
    routing::{get, post},
};

use crate::auth::{AuthError, Claims, authorize};

pub fn get_router() -> Router {
    Router::new()
        .route("/", get("Hello, World!"))
        .route("/protected", get(protected))
        .route("/auth", post(authorize))
}

async fn protected(claims: Claims) -> Result<String, AuthError> {
    // Send the protected data to the user
    Ok(format!(
        "Welcome to the protected area :)\nYour data:\n{claims}",
    ))
}
