use anyhow::Result;
use axum::{Router, routing::get};
use blog::init_tracing;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    let _guard = init_tracing();

    let addr = SocketAddr::from(([127, 0, 0, 1], 9527));
    let listener = TcpListener::bind(addr).await?;
    info!("Listening on {}", addr);

    // let state = AppState::try_new("postgres://postgres:postgres@localhost/shortener")
    //     .await?;

    let app = Router::new().route("/", get("Hello, World!"));

    axum::serve(listener, app).await?;

    Ok(())
}
