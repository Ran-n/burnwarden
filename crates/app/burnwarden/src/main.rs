/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.384016
+ Revised: 	2026/12/27 20:21:28.924712
*/

//! burnwarden: the composition root. Builds every concrete piece and hands it to the GUI.

// Release builds on Windows open no console window beside the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app_tray;
mod app_window;
mod cli;
mod composition;
mod driver;
mod gui;
mod instance;
mod logging;
mod logon;
mod paths;
mod start_error;
// Only the test driver uses it, and it exists only in debug builds: no fixtures in a release.
#[cfg(debug_assertions)]
mod stand_in;
mod updating;
mod window_geometry;

use std::process::ExitCode;
use std::sync::Arc;

use cli::Command;

fn main() -> ExitCode {
    let parsed = cli::parse(std::env::args().skip(1));
    // Never for the window: Windows ends every program attached to a terminal when it closes.
    if !matches!(parsed, Ok(Command::Gui(_))) {
        desktop::attach_parent_console();
    }
    let command = match parsed {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}\n\n{}", cli::HELP);
            return ExitCode::from(2);
        }
    };
    match command {
        // Before any window, log file or lock: the administrator's copy only swaps and records, then
        // exits. Its log goes to the terminal: run elevated it has none, so what the app must know
        // comes back through its exit code and the note in the program's folder.
        Command::ReplaceInstalled(job) => {
            logging::setup_terminal();
            ExitCode::from(updating::replace_installed(job))
        }
        Command::Help => {
            println!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("{}", cli::version_line());
            ExitCode::SUCCESS
        }
        Command::Gui(start) => run_with_logging(|paths, log_file| gui::run(paths, start, log_file)),
    }
}

/// Sets logging up first, so every later step is recorded, then runs the command.
fn run_with_logging(run: impl FnOnce(&paths::AppPaths, Arc<logging::LogFile>) -> ExitCode) -> ExitCode {
    let paths = match paths::AppPaths::for_user() {
        Ok(paths) => paths,
        // No folders means no log either: the user is told, in their language.
        Err(message) => {
            eprintln!("burnwarden: {message}");
            start_error::tell_user(ui::Text::NoHomeFolder);
            return ExitCode::FAILURE;
        }
    };
    let log_file = Arc::new(logging::setup(&paths.logs));
    tracing::info!(target: "burnwarden", version = env!("CARGO_PKG_VERSION"), "starting");
    paths.log_adopted();
    // "stopped" is logged by the run on each way out, before it closes the log.
    run(&paths, log_file)
}
