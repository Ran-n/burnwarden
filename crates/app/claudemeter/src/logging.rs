/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.296782
+ Revised: 	2026/12/15 09:38:15.860811
*/

//! Logs to the terminal and to a daily file (the last [`KEPT_DAYS`] kept), at the level `LOG_LEVEL`
//! names (`info` by default). The administrator step logs to the terminal only.

use std::path::Path;
use std::sync::Mutex;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;

const DEFAULT_LEVEL: &str = "info";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
/// Daily files kept; older ones are deleted as new days begin.
pub const KEPT_DAYS: usize = 14;

/// Where the log goes. Closed as the app quits ([`LogFile::close`]), or at the latest when
/// dropped: either flushes the file.
pub enum LogFile {
    /// Holds the writer's guard; taking it out and dropping it flushes the file.
    Written(Mutex<Option<WorkerGuard>>),
    /// The file couldn't be opened; only the terminal gets the log, and the window says so.
    TerminalOnly,
}

impl LogFile {
    /// Flushes and closes the file; later lines go to the terminal only. Called as the last step of
    /// quitting: on a Windows shutdown GPUI ends the process right after, before any drop runs.
    pub fn close(&self) {
        let LogFile::Written(guard) = self else { return };
        match guard.lock() {
            Ok(mut guard) => drop(guard.take()),
            Err(poisoned) => drop(poisoned.into_inner().take()),
        }
    }
}

/// The level `LOG_LEVEL` names, read once per start, and the value refused when it couldn't be read
/// (the default is used then). The refusal is logged once logging is up (`warn_refused`); the
/// terminal hears it at once, in case the log can't be opened.
fn level() -> (String, Option<String>) {
    let level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| DEFAULT_LEVEL.to_owned());
    if level_filter(&level).is_some() {
        return (level, None);
    }
    eprintln!("LOG_LEVEL={level} isn't error, warn, info, debug or trace; logging at {DEFAULT_LEVEL}");
    (DEFAULT_LEVEL.to_owned(), Some(level))
}

fn warn_refused(refused: Option<String>) {
    if let Some(refused) = refused {
        tracing::warn!(target: "claudemeter", refused, "LOG_LEVEL isn't error, warn, info, debug or trace; logging at {DEFAULT_LEVEL}");
    }
}

/// Warnings from every crate, and `level` (already checked) from the app's own.
fn filter(level: &str) -> EnvFilter {
    level_filter(level).unwrap_or_default()
}

fn level_filter(level: &str) -> Option<EnvFilter> {
    level.parse::<tracing::Level>().ok()?;
    EnvFilter::builder().parse(format!("warn,claudemeter={level}")).ok()
}

/// The terminal layer, shared by the app's log and the administrator step's.
fn terminal_layer<S>(level: &str) -> impl tracing_subscriber::Layer<S>
where
    S: tracing::Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
{
    tracing_subscriber::fmt::layer()
        .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
        .with_writer(std::io::stderr)
        .with_filter(filter(level))
}

/// The administrator step's log: the terminal only. It may run as another account, so it never
/// writes into this user's log folder. Started elevated by the app it has no console, so its lines
/// go nowhere then: what the app must know comes back through its exit code and the note beside the
/// download. Run by hand from a console, every line shows.
pub fn setup_terminal() {
    let (level, refused) = level();
    tracing_subscriber::registry().with(terminal_layer(&level)).init();
    warn_refused(refused);
}

pub fn setup(folder: &Path) -> LogFile {
    let (level, refused) = level();
    let terminal = terminal_layer(&level);
    let appender = std::fs::create_dir_all(folder).map_err(|error| error.to_string()).and_then(|()| {
        RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix("claudemeter")
            .filename_suffix("log")
            .max_log_files(KEPT_DAYS)
            .build(folder)
            .map_err(|error| error.to_string())
    });
    let (file_layer, guard) = match appender {
        Ok(appender) => {
            let (writer, guard) = tracing_appender::non_blocking(appender);
            let layer = tracing_subscriber::fmt::layer()
                .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
                .with_ansi(false)
                .with_writer(writer)
                .with_filter(filter(&level));
            (Some(layer), LogFile::Written(Mutex::new(Some(guard))))
        }
        Err(error) => {
            eprintln!("claudemeter: logging to the terminal only, the log file could not be opened: {error}");
            (None, LogFile::TerminalOnly)
        }
    };
    tracing_subscriber::registry().with(terminal).with(file_layer).init();
    warn_refused(refused);
    guard
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_level_it_cant_read_is_refused_not_dropped() {
        assert!(level_filter("debug").is_some());
        assert!(level_filter("WARN").is_some());
        assert!(level_filter("verbose").is_none());
        assert!(level_filter("debug,").is_none());
    }
}
