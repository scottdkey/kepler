// Unified logging module for consistent log formatting across the application
use chrono::Utc;
use colored::*;
use std::env;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tracing::{debug, error, info, warn, Event, Level, Subscriber};
use tracing_subscriber::{
    fmt::{format::Writer, time::ChronoUtc, FmtContext, FormatEvent, FormatFields},
    layer::SubscriberExt,
    registry::LookupSpan,
    util::SubscriberInitExt,
    EnvFilter,
};

/// Custom formatter for consistent log output
struct CustomFormatter;

impl<S, N> FormatEvent<S, N> for CustomFormatter
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> std::fmt::Result {
        let metadata = event.metadata();
        let level = *metadata.level();
        let timestamp = Utc::now().format("%Y-%m-%d %H:%M:%S%.3f");

        // Format: [TIMESTAMP] LEVEL message
        let level_str = match level {
            Level::ERROR => "ERROR".red().bold(),
            Level::WARN => "WARN ".yellow().bold(),
            Level::INFO => "INFO ".cyan().bold(),
            Level::DEBUG => "DEBUG".blue().bold(),
            Level::TRACE => "TRACE".magenta().bold(),
        };

        write!(writer, "[{}] {} ", timestamp, level_str)?;

        // Write the message
        ctx.format_fields(writer.by_ref(), event)?;

        writeln!(writer)
    }
}

/// Initialize the logging system
///
/// Supports both JSON and human-readable formats based on environment variables:
/// - KEPLER_JSON_LOG or KEPLER_LOG_FORMAT=json for JSON output
/// - Otherwise uses human-readable format with timestamps, levels, and colors
pub fn init() {
    // Check if JSON logging is requested (for log viewers)
    let json_log = env::var("KEPLER_JSON_LOG").is_ok()
        || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    if json_log {
        // JSON format for log viewers - includes timestamp, level, message, and fields
        tracing_subscriber::registry()
            .with(filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_timer(ChronoUtc::rfc_3339())
                    .with_target(true),
            )
            .init();
    } else {
        // Human-readable format with custom formatter
        tracing_subscriber::registry()
            .with(filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .event_format(CustomFormatter)
                    .with_ansi(true),
            )
            .init();
    }
}

/// Log an informational message with optional structured fields
pub fn info_msg(message: impl AsRef<str>) {
    let msg = message.as_ref();
    info!(target: "kepler", message = %msg);
}

/// Log a debug message
pub fn debug_msg(message: impl AsRef<str>) {
    let msg = message.as_ref();
    debug!(target: "kepler", message = %msg);
}

/// Log a warning message
pub fn warn_msg(message: impl AsRef<str>) {
    let msg = message.as_ref();
    warn!(target: "kepler", message = %msg);
}

/// Log an error message
pub fn error_msg(message: impl AsRef<str>) {
    let msg = message.as_ref();
    error!(target: "kepler", message = %msg);
}

/// Log a success message
pub fn success_msg(message: impl AsRef<str>) {
    let msg = message.as_ref();
    let is_json = env::var("KEPLER_JSON_LOG").is_ok()
        || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

    if is_json {
        info!(target: "kepler", level = "success", message = %msg);
    } else {
        println!("{}", format!("✓ {}", msg).green());
    }
}

/// Log a progress/status message
pub fn progress_msg(message: impl AsRef<str>) {
    let msg = message.as_ref();
    let is_json = env::var("KEPLER_JSON_LOG").is_ok()
        || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

    if is_json {
        info!(target: "kepler", level = "progress", message = %msg);
    } else {
        info!(target: "kepler", message = %msg);
    }
}

/// Log a structured message with additional fields
///
/// For structured logging, use tracing macros directly with field syntax:
/// ```rust
/// use tracing::info;
/// let value = 42;
/// info!(target: "kepler", field_name = value, "message");
/// ```
pub fn info_with_fields(message: impl AsRef<str>) {
    info!(target: "kepler", message = %message.as_ref());
}

/// Log a structured debug message with additional fields
///
/// For structured logging, use tracing macros directly with field syntax:
/// ```rust
/// use tracing::debug;
/// let value = 42;
/// debug!(target: "kepler", field_name = value, "message");
/// ```
pub fn debug_with_fields(message: impl AsRef<str>) {
    debug!(target: "kepler", message = %message.as_ref());
}

/// Print a message directly (for user-facing output that should always be visible)
///
/// This bypasses the logging system and prints directly to stdout.
/// Use this for interactive prompts, command output, etc.
pub fn print(message: impl AsRef<str>) {
    println!("{}", message.as_ref());
}

/// Print a colored message directly
pub fn print_colored(message: impl AsRef<str>, color: fn(&str) -> ColoredString) {
    println!("{}", color(message.as_ref()));
}

/// Print an error message directly to stderr
pub fn print_error(message: impl AsRef<str>) {
    eprintln!("{}", message.as_ref().red());
}

/// Print a warning message directly
pub fn print_warning(message: impl AsRef<str>) {
    println!("{}", message.as_ref().yellow());
}

/// Print a success message directly
pub fn print_success(message: impl AsRef<str>) {
    println!("{}", message.as_ref().green());
}

/// Print a progress/info message directly
pub fn print_info(message: impl AsRef<str>) {
    println!("{}", message.as_ref().cyan());
}

// ============================================================================
// Loading Spinner
// ============================================================================

/// Simple spinner for loading indicators
struct Spinner {
    frames: Vec<&'static str>,
    current: usize,
}

impl Spinner {
    fn new() -> Self {
        Self {
            frames: vec!["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
            current: 0,
        }
    }

    fn next(&mut self) -> &'static str {
        let frame = self.frames[self.current];
        self.current = (self.current + 1) % self.frames.len();
        frame
    }
}

/// Handle for managing a loading spinner
pub struct LoadingSpinner {
    handle: Option<JoinHandle<()>>,
    message: Arc<Mutex<String>>,
    stop_tx: Option<mpsc::Sender<()>>,
}

impl LoadingSpinner {
    /// Start a new loading spinner with the given message
    pub fn start(message: impl AsRef<str>) -> Self {
        let message = Arc::new(Mutex::new(message.as_ref().to_string()));
        let message_clone = message.clone();
        let (tx, mut rx) = mpsc::channel::<()>(1);

        let handle = tokio::spawn(async move {
            let mut spinner = Spinner::new();
            loop {
                let msg = message_clone.lock().unwrap().clone();
                let frame = spinner.next();

                // Check if we should stop
                if rx.try_recv().is_ok() {
                    break;
                }

                let is_json = env::var("KEPLER_JSON_LOG").is_ok()
                    || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

                if is_json {
                    // In JSON mode, log progress periodically
                    info!(target: "kepler", level = "loading", message = %msg);
                } else {
                    // In terminal mode, show spinner
                    print!("\r{} {} ", frame.cyan(), msg.cyan());
                    std::io::stdout().flush().ok();
                }

                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });

        Self {
            handle: Some(handle),
            message,
            stop_tx: Some(tx),
        }
    }

    /// Update the spinner message
    pub fn update_message(&self, message: impl AsRef<str>) {
        if let Ok(mut msg) = self.message.lock() {
            *msg = message.as_ref().to_string();
        }
    }

    /// Stop the spinner and optionally show a success message
    pub fn stop(mut self, success_message: Option<impl AsRef<str>>) {
        // Send stop signal
        if let Some(tx) = self.stop_tx.take() {
            let _ = tx.try_send(());
        }

        // Wait for the task to finish
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }

        let is_json = env::var("KEPLER_JSON_LOG").is_ok()
            || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

        if !is_json {
            // Clear the spinner line
            print!("\r{}", " ".repeat(80));
            std::io::stdout().flush().ok();
            print!("\r");
        }

        // Show success message if provided
        if let Some(msg) = success_message {
            if is_json {
                info!(target: "kepler", level = "success", message = %msg.as_ref());
            } else {
                println!("{}", format!("✓ {}", msg.as_ref()).green());
            }
        }
    }

    /// Stop the spinner with an error message
    pub fn stop_with_error(mut self, error_message: impl AsRef<str>) {
        // Send stop signal
        if let Some(tx) = self.stop_tx.take() {
            let _ = tx.try_send(());
        }

        // Wait for the task to finish
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }

        let is_json = env::var("KEPLER_JSON_LOG").is_ok()
            || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

        if !is_json {
            // Clear the spinner line
            print!("\r{}", " ".repeat(80));
            std::io::stdout().flush().ok();
            print!("\r");
        }

        // Show error message
        if is_json {
            error!(target: "kepler", message = %error_message.as_ref());
        } else {
            println!("{}", format!("✗ {}", error_message.as_ref()).red());
        }
    }
}

impl Drop for LoadingSpinner {
    fn drop(&mut self) {
        // If dropped without calling stop(), clean up
        if let Some(tx) = self.stop_tx.take() {
            let _ = tx.try_send(());
        }
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }
    }
}

/// Start a loading spinner with the given message
pub fn start_loading(message: impl AsRef<str>) -> LoadingSpinner {
    LoadingSpinner::start(message)
}
