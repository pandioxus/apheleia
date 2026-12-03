pub mod buffer;
pub mod cell;
pub mod events;
pub mod style;
pub mod terminal;

use std::error::Error;

use tracing::info;
use tracing_subscriber::{
    EnvFilter,
    fmt::{self, FormatEvent, FormatFields, format::Writer},
    prelude::*,
    registry::LookupSpan,
};

/// NOTE: AI Used to write this
///
/// A [`FormatEvent`] implementation that writes each log event as a single line.
///
/// Each line has the form `[LEVEL] [TIMESTAMP] [TARGET] message`, where the
/// timestamp uses local time formatted as `YYYY-MM-DD HH:MM:SS`. Fields are
/// formatted by the subscriber's configured field formatter.
struct CustomFormatter;
impl<S, N> FormatEvent<S, N> for CustomFormatter
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &fmt::FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &tracing::Event<'_>,
    ) -> std::fmt::Result {
        let metadata = event.metadata();

        // [LOG_TYPE]
        write!(writer, "[{}] ", metadata.level())?;

        // [TIME]
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        write!(writer, "[{}] ", now)?;

        // [TARGET / MODULE]
        write!(writer, "[{}] ", metadata.target())?;

        // Message
        ctx.field_format().format_fields(writer.by_ref(), event)?;

        writeln!(writer)
    }
}

/// NOTE: AI Used to write this
///
/// Initializes the global tracing subscriber to write logs to `app.log`.
///
/// Logs are written in the current directory through a non-blocking writer, so
/// the returned [`WorkerGuard`](tracing_appender::non_blocking::WorkerGuard)
/// must be kept alive for the lifetime of the program. Dropping it stops the
/// background writer and may lose buffered log lines.
///
/// The minimum level defaults to `debug` and can be overridden with the
/// `RUST_LOG` environment variable. ANSI color codes are disabled in the output.
///
/// # Panics
///
/// Panics if a global subscriber has already been set.
///
/// # Errors
///
/// Returns an error if the logger cannot be set up.
///
/// # Examples
///
/// ```no_run
/// let _guard = setup_logger()?;
/// tracing::info!(target: "CORE", "Application started");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn setup_logger() -> Result<tracing_appender::non_blocking::WorkerGuard, Box<dyn Error>> {
    // Non-blocking file writer to app.log
    let file_appender = tracing_appender::rolling::never(".", "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // Filter levels for the file (defaults to DEBUG; can be overridden via RUST_LOG)
    let file_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));

    // File Layer ONLY
    let file_layer = fmt::layer()
        .event_format(CustomFormatter)
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_filter(file_filter);

    // Register only the file layer
    tracing_subscriber::registry().with(file_layer).init();

    info!(target: "CORE", "Log started");

    Ok(guard)
}
