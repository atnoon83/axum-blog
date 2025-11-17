use std::io::stdout;

use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    Layer,
    fmt::{self, format::FmtSpan, writer::MakeWriterExt as _},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

pub fn init_tracing() -> WorkerGuard {
    let file_appender = tracing_appender::rolling::never(".", "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    let writer = non_blocking.and(stdout);

    let layer = fmt::Layer::new()
        .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)
        .with_writer(writer)
        .with_level(true)
        .with_filter(LevelFilter::TRACE);

    tracing_subscriber::registry().with(layer).init();

    guard
}
