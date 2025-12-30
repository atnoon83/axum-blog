mod app;
mod auth;
mod error;
mod extractors;
mod handlers;
mod models;
mod repositories;
mod state;

use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    Layer,
    fmt::{self, format::FmtSpan},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

pub use app::get_router;
pub use state::AppState;

pub fn init_tracing() -> WorkerGuard {
    let file_appender = tracing_appender::rolling::never("./logs", "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    let file_layer = fmt::layer()
        .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)
        .with_level(true)
        .with_ansi(false) // 文件禁用 ANSI
        .with_writer(non_blocking)
        .with_filter(LevelFilter::TRACE);

    let stdout_layer = fmt::layer()
        .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)
        .with_level(true)
        .with_writer(std::io::stdout)
        .with_filter(LevelFilter::INFO); // 控制终端噪音

    tracing_subscriber::registry()
        .with(file_layer)
        .with(stdout_layer)
        .init();

    guard
}
