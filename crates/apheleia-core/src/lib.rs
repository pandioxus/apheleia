pub mod buffer;
pub mod cell;
pub mod events;
pub mod style;
pub mod terminal;

use std::error::Error;
use std::path::PathBuf;
use tracing::info;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{self, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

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

fn resolve_log_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Initializes the global tracing subscriber to write logs to `app.log`.
///
/// Logs are written next to the running executable (falling back to `.` if
/// unavailable) through a non-blocking writer, so the returned
/// [`WorkerGuard`](tracing_appender::non_blocking::WorkerGuard) must be kept
/// alive for the lifetime of the program. Dropping it stops the background
/// writer and may lose buffered log lines.
///
/// Bridges `log` crate macros into `tracing` when the `tracing-log` feature is
/// enabled on `tracing-subscriber`. The minimum level defaults to `debug` and
/// can be overridden with the `RUST_LOG` environment variable. ANSI color codes
/// are disabled in the output.
///
/// # Errors
///
/// Returns an error if the `log` bridge fails or if a global subscriber cannot
/// be registered (for example, if one is already set).
///
/// # Examples
///
/// ```no_run
/// let _guard = setup_logger()?;
/// tracing::info!(target: "CORE", "Application started");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn setup_logger() -> Result<tracing_appender::non_blocking::WorkerGuard, Box<dyn Error>> {
    // Bridge `log` crate events into `tracing` if `tracing-log` is enabled.
    #[cfg(feature = "tracing-log")]
    tracing_log::LogTracer::init()?;

    // Anchor `app.log` next to the executable so working-directory shifts don't hide it.
    let log_dir = resolve_log_dir();
    let file_appender = tracing_appender::rolling::never(log_dir, "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // Filter levels for the file (defaults to DEBUG; can be overridden via RUST_LOG).
    let file_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));

    // File Layer ONLY.
    let file_layer = fmt::layer()
        .event_format(CustomFormatter)
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_filter(file_filter);

    // Register the global subscriber without panicking if one already exists.
    tracing_subscriber::registry().with(file_layer).try_init()?;

    info!(target: "CORE", "Log started");

    Ok(guard)
}
