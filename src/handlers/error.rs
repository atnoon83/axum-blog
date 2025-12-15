use axum::{http::StatusCode, response::IntoResponse, routing::MethodRouter};

pub async fn handle_not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "Not Found".to_string())
}

pub async fn handle_method_not_allowed() -> impl IntoResponse {
    (StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed")
}

pub trait NotAllowedMethodRouter<S> {
    fn or_method_not_allowed(self) -> MethodRouter<S>;
}

impl<S> NotAllowedMethodRouter<S> for MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    fn or_method_not_allowed(self) -> Self {
        self.fallback(handle_method_not_allowed)
    }
}
