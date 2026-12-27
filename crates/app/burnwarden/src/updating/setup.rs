/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:48.979933
+ Revised: 	2026/12/27 20:21:29.179088
*/

//! An installed copy's update: the verified setup is kept beside the downloads, then run without
//! a window once the app closes. The setup renews the program, the shortcuts, the uninstaller and
//! the installed-app record together, and reopens the app the way it was.
//!
//! An all-users copy's setup is started by the administrator's run (helper.rs) while the app is still
//! open, so a no to the prompt, or a refusal, leaves this version running and says so; the setup then
//! waits for the app to close. It deletes nothing of the user's: its note here is told by the version
//! that runs next.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use semver::Version;
use update::{
    ADMIN_LOG, InstallError, InstalledFor, PENDING_NOTE, PendingSetup, Reopen, Replacer, RunningCopy, SetupRun, Staged,
    copy_has_hash,
};

use super::replacer::Elevate;
use crate::cli::MINIMIZED;

const LOG: &str = "burnwarden::update";

/// A setup kept for the restart.
#[derive(Debug, Clone)]
struct Kept {
    path: PathBuf,
    blake3: String,
    signature: String,
    version: Version,
    page: String,
}

impl Staged for Kept {
    fn path(&self) -> &Path {
        &self.path
    }

    fn blake3(&self) -> &str {
        &self.blake3
    }

    fn signature(&self) -> &str {
        &self.signature
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, &self.page))
    }
}

/// The installed copy's way to update.
pub struct RunSetup {
    /// The installed program.
    pub program: PathBuf,
    pub installed_for: InstalledFor,
    /// The download folder, where the setup, its log and the note are kept.
    pub updates: PathBuf,
    /// Starts the administrator's run: `desktop::run_elevated` in production.
    pub elevate: Elevate,
    kept: Mutex<Option<Kept>>,
}

impl RunSetup {
    pub fn new(program: PathBuf, installed_for: InstalledFor, updates: PathBuf) -> Self {
        Self { program, installed_for, updates, elevate: desktop::run_elevated, kept: Mutex::new(None) }
    }

    /// The folder the installed program is in.
    fn folder(&self) -> &Path {
        self.program.parent().unwrap_or_else(|| Path::new(""))
    }

    fn kept(&self) -> Option<Kept> {
        self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Leaves the note that a setup of `kept` was started, logging into `log`.
    fn leave_note(&self, kept: &Kept, log: PathBuf) -> io::Result<()> {
        let pending = PendingSetup { version: kept.version.clone(), page: kept.page.clone(), log };
        desktop::write_fresh(&self.updates.join(PENDING_NOTE), pending.to_text().as_bytes())
    }

    /// Starts one user's kept setup: checked again (the folder is the user's), the note written, then
    /// run. `running` says whether this copy is closing to update or the setup must close it.
    pub fn start(&self, reopen: Reopen, running: RunningCopy) -> io::Result<()> {
        let kept = self.kept().ok_or_else(|| io::Error::other("no setup is kept"))?;
        copy_has_hash(&kept.path, &kept.blake3)?;
        // One's own copy is never the administrator's to replace, which would make it everyone's.
        desktop::probe_beside(&self.program)?;
        let log = self.updates.join(update::setup_log_name(&kept.version));
        let note = self.updates.join(PENDING_NOTE);
        self.leave_note(&kept, log.clone())?;
        let run = SetupRun {
            folder: self.folder(),
            log: &log,
            note: Some(&note),
            reopen,
            running,
            installed_for: self.installed_for,
        };
        tracing::info!(target: LOG, version = %kept.version, "starting the installer");
        // Nothing would delete the note: it would report a setup that never ran.
        desktop::launch_detached(&kept.path, &run.arguments()).inspect_err(|_| discard_note(&note))
    }

    /// Has the administrator's run start an all-users copy's setup, which then waits for this copy to close.
    /// The note comes after it: the setup changes nothing before this copy closes, and a prompt left
    /// unanswered as the app quits must not read as a setup that stopped.
    fn start_as_administrator(&self, kept: &Kept) -> Result<(), InstallError> {
        tracing::info!(target: LOG, version = %kept.version, "starting the installer with administrator rights");
        update::run_elevated_replace(&self.program, kept, &self.elevate)?;
        if let Err(error) = self.leave_note(kept, self.folder().join(ADMIN_LOG)) {
            tracing::warn!(target: LOG, %error, "the installer's note couldn't be written; if it stops, nothing will say so");
        }
        Ok(())
    }
}

impl Replacer for RunSetup {
    /// Keeps a copy of the verified setup under its download name, checked against the signed hash. An all-users
    /// copy has it started at once, as an administrator.
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let failed = |error: io::Error| InstallError::Replace(error.to_string());
        let (version, page) =
            file.release().ok_or_else(|| InstallError::Replace("not a release's setup".to_owned()))?;
        let path = self.updates.join(update::staged_setup_name(version));
        desktop::copy_fresh(file.path(), &path).map_err(failed)?;
        copy_has_hash(&path, file.blake3()).map_err(failed)?;
        let kept = Kept {
            path,
            blake3: file.blake3().to_owned(),
            signature: file.signature().to_owned(),
            version: version.clone(),
            page: page.to_owned(),
        };
        if self.installed_for == InstalledFor::AllUsers {
            return self.start_as_administrator(&kept);
        }
        *self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(kept);
        tracing::info!(target: LOG, %version, "installer kept for the restart");
        Ok(())
    }

    /// The setup reopens the app when it ends. An all-users copy's already runs, waiting for this copy to close.
    fn restart(&self, _program: &Path, arguments: &[String]) -> io::Result<()> {
        if self.installed_for == InstalledFor::AllUsers {
            return Ok(());
        }
        let reopen = if arguments.iter().any(|argument| argument == MINIMIZED) { Reopen::Tray } else { Reopen::Window };
        self.start(reopen, RunningCopy::WaitForItToQuit)
    }

    fn installs_on_restart(&self) -> bool {
        true
    }
}

/// How long a copy starting while a setup runs waits for it to end before leaving its note alone.
const SETUP_WAIT: Duration = Duration::from_secs(3);

/// A failed setup's log, moved out of the downloads' age-based clean-up while its offer shows.
const FAILED_SETUP_LOG: &str = "burnwarden-failed-setup.log";

/// What a note left behind is weighed against.
pub struct Now<'a> {
    /// The version running.
    pub running: &'a Version,
    /// Whether the installed-app record names the running version, which a setup that finished
    /// always writes.
    pub record_is_current: &'a dyn Fn() -> bool,
    /// The running program's folder, and whom it is installed for; `None` for a portable copy.
    pub installed: Option<(&'a Path, InstalledFor)>,
}

impl Now<'_> {
    /// Whether the note is about a setup of this copy. The copies of one user share the download folder, so another
    /// one's note may be there: it is left for that copy. The log's name tells an administrator's setup from the
    /// user's own. An all-users copy also takes a finished one's note whoever's it is: 0.8.0 logged elsewhere.
    fn is_ours(&self, pending: &PendingSetup) -> bool {
        let Some((folder, whom)) = self.installed else { return false };
        match whom {
            InstalledFor::OneUser => pending.log.file_name() != Some(OsStr::new(ADMIN_LOG)),
            InstalledFor::AllUsers => pending.log.parent() == Some(folder) || pending.version <= *self.running,
        }
    }
}

/// The setup that stopped before it finished, from the note it left, unless a setup still runs
/// (the note is its own then, and it deletes the note when it ends).
pub fn failed_setup(updates: &Path, now: &Now<'_>) -> Option<PendingSetup> {
    // No note, nothing to wait for: an install or reinstall that closes this copy as it starts
    // must find its window up, not a start held up waiting for that very setup.
    // A portable copy runs no setup.
    if now.installed.is_none() || !updates.join(PENDING_NOTE).exists() {
        return None;
    }
    if desktop::setup_still_running(SETUP_WAIT) {
        tracing::info!(target: LOG, "an installer is still running; its note is left to it");
        return None;
    }
    take_failed_setup(updates, now)
}

/// The note an earlier run's setup left: read once and deleted. One for an older version than the
/// running one, or for the running one with the record naming it, is from a setup that put
/// everything in place and only failed to delete it. The running version's own setup (run once
/// after an older updater swapped only the program) leaves the record behind when it stops.
fn take_failed_setup(updates: &Path, now: &Now<'_>) -> Option<PendingSetup> {
    let note = updates.join(PENDING_NOTE);
    let text = match std::fs::read_to_string(&note) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(target: LOG, %error, "the installer's note couldn't be read");
            return None;
        }
    };
    let read = PendingSetup::parse(&text);
    if read.as_ref().is_some_and(|pending| !now.is_ours(pending)) {
        tracing::info!(target: LOG, "an installer's note is another copy's; left to it");
        return None;
    }
    discard_note(&note);
    let Some(mut pending) = read else {
        tracing::warn!(target: LOG, "the installer's note was damaged; it was removed");
        return None;
    };
    if pending.version < *now.running || (pending.version == *now.running && (now.record_is_current)()) {
        tracing::info!(target: LOG, version = %pending.version, "the installer finished but left its note; removed");
        return None;
    }
    tracing::error!(target: LOG, version = %pending.version, "the installer stopped before it finished");
    pending.log = keep_log(updates, &pending.log);
    Some(pending)
}

/// The failed setup's log under a name the downloads' clean-up leaves; where it was when it can't
/// be moved (or the setup stopped before it wrote one). An administrator's stays beside the program.
fn keep_log(updates: &Path, log: &Path) -> PathBuf {
    if log.parent() != Some(updates) {
        return log.to_owned();
    }
    let kept = updates.join(FAILED_SETUP_LOG);
    match std::fs::rename(log, &kept) {
        Ok(()) => kept,
        Err(error) if error.kind() == io::ErrorKind::NotFound => log.to_owned(),
        Err(error) => {
            tracing::warn!(target: LOG, %error, "the failed installer's log couldn't be kept; it goes with the old downloads");
            log.to_owned()
        }
    }
}

/// A note for a setup that never started (half written, or the launch failed) would be read at
/// the next start as a setup that stopped part-way: none is left instead.
fn discard_note(note: &Path) {
    match std::fs::remove_file(note) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(target: LOG, %error, "the installer's note couldn't be removed"),
    }
}

#[cfg(test)]
mod tests;
