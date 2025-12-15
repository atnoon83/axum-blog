use anyhow::Result;
use blog::{AppState, get_router, init_tracing};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    let _guard = init_tracing();

    let addr = SocketAddr::from(([127, 0, 0, 1], 9527));
    let listener = TcpListener::bind(addr).await?;
    info!("Listening on {}", addr);

    let state = AppState::try_new("postgres://postgres:postgres@localhost/shortener").await?;
    let app = get_router(state);

    axum::serve(listener, app).await?;

    Ok(())
}
