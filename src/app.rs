use axum::{
    Router,
    http::{Method, StatusCode, header},
    routing::{get, post},
};
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::{Any, CorsLayer},
    trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::Level;

use crate::{
    handlers::{
        auth::{login_handler, logout_handler, signup_handler},
        error::{NotAllowedMethodRouter as _, handle_not_found},
    },
    state::SharedState,
};

pub fn get_router(state: SharedState) -> Router {
    let cors_layer = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]);

    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
        .on_request(DefaultOnRequest::new().level(Level::INFO))
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/signup", post(signup_handler).or_method_not_allowed())
        .route("/login", post(login_handler).or_method_not_allowed())
        .route("/logout", post(logout_handler).or_method_not_allowed())
        .fallback(handle_not_found)
        .layer(cors_layer)
        .layer(trace_layer)
        .layer(CatchPanicLayer::new())
        .with_state(state)
}
