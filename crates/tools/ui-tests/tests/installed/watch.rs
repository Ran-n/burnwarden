/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 01:33:06.279531
+ Revised: 	2026/12/25 01:33:06.279531
*/

//! A limit on every case, whatever it waits for. Each wait of the tests has its own, but a call into the app's window
//! (a capture of one that no longer answers) never returns, and on 2026-12-24 a release build hung in this
//! binary's step without a word. Each stage is said as it starts, so the log names the one that stuck.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::system::stop_left_running;

/// A case takes about 20 s, and minutes on a busy computer.
const CASE_LIMIT: Duration = Duration::from_secs(5 * 60);
/// What a case whose programs were stopped then gets to fail and uninstall by itself.
const CLEANUP_LIMIT: Duration = Duration::from_secs(3 * 60);

/// The scratch folder of the case under way: its programs are the ones to stop.
static FOLDER: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn watch_folder(folder: &Path) {
    *FOLDER.lock().unwrap_or_else(PoisonError::into_inner) = Some(folder.to_owned());
}

/// Says what a case is about to do.
pub fn stage(what: &str) {
    println!("        {what}");
}

/// Runs `case`. Past its limit, says what was running and stops it, so that the case fails and cleans up; one that
/// still doesn't end takes the whole run with it.
pub fn within_limit<T>(case: impl FnOnce() -> T) -> T {
    let (done, waiting) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if waiting.recv_timeout(CASE_LIMIT) != Err(RecvTimeoutError::Timeout) {
            return;
        }
        println!("STUCK   after {} s; running then:\n{}", CASE_LIMIT.as_secs(), stop_programs());
        if waiting.recv_timeout(CLEANUP_LIMIT) == Err(RecvTimeoutError::Timeout) {
            println!("STUCK   for good: ending the run; the test installation may be left");
            std::process::exit(1);
        }
    });
    let outcome = case();
    // Fails only when the watch has already ended.
    drop(done);
    outcome
}

fn stop_programs() -> String {
    let folder = FOLDER.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let Some(folder) = folder else { return "nothing was started yet".to_owned() };
    stop_left_running(&folder).unwrap_or_else(|error| format!("couldn't be told: {error}"))
}
