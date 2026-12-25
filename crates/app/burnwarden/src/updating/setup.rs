/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:48.979933
+ Revised: 	2026/12/25 02:19:52.958312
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
mod tests {
    use super::*;

    #[test]
    fn a_note_for_a_setup_that_never_started_is_discarded() {
        let updates = tempfile::tempdir().unwrap();
        let note = updates.path().join(PENDING_NOTE);
        std::fs::write(&note, "version = 1").unwrap();
        discard_note(&note);
        assert!(!note.exists());
        discard_note(&note);
        assert!(take_failed_setup(updates.path(), &now(&Version::new(0, 1, 0), &|| true)).is_none());
    }

    struct File {
        path: PathBuf,
        blake3: String,
        version: Version,
    }

    impl Staged for File {
        fn path(&self) -> &Path {
            &self.path
        }
        fn blake3(&self) -> &str {
            &self.blake3
        }
        fn signature(&self) -> &str {
            ""
        }
        fn release(&self) -> Option<(&Version, &str)> {
            Some((&self.version, "https://example.invalid/v1.2.0"))
        }
    }

    fn downloaded(folder: &Path, bytes: &[u8]) -> File {
        let path = folder.join("burnwarden-update-download");
        std::fs::write(&path, bytes).unwrap();
        File { path, blake3: blake3::hash(bytes).to_hex().to_string(), version: Version::new(1, 2, 0) }
    }

    #[test]
    fn the_verified_setup_is_kept_under_its_download_name() {
        let updates = tempfile::tempdir().unwrap();
        let setup =
            RunSetup::new(PathBuf::from(r"C:\app\burnwarden.exe"), InstalledFor::OneUser, updates.path().to_owned());
        setup.replace(&downloaded(updates.path(), b"setup")).unwrap();
        let kept = updates.path().join("burnwarden-update-setup-1.2.0.exe");
        assert_eq!(std::fs::read(kept).unwrap(), b"setup");
    }

    #[test]
    fn a_kept_setup_changed_since_is_never_started() {
        let updates = tempfile::tempdir().unwrap();
        let setup =
            RunSetup::new(PathBuf::from(r"C:\app\burnwarden.exe"), InstalledFor::OneUser, updates.path().to_owned());
        setup.replace(&downloaded(updates.path(), b"setup")).unwrap();
        std::fs::write(updates.path().join("burnwarden-update-setup-1.2.0.exe"), b"changed").unwrap();
        let error = setup.start(Reopen::Window, RunningCopy::WaitForItToQuit).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!updates.path().join(PENDING_NOTE).exists(), "no note for a setup that never ran");
    }

    /// The restart starts the kept setup and leaves the note for it. A harmless system program
    /// stands in for the setup: it ends at once on the setup's switches.
    #[cfg(windows)]
    #[test]
    fn the_restart_starts_the_kept_setup_and_leaves_its_note() {
        let updates = tempfile::tempdir().unwrap();
        let stand_in = std::fs::read(r"C:\Windows\System32\whoami.exe").unwrap();
        let program = updates.path().join("burnwarden.exe");
        let setup = RunSetup::new(program, InstalledFor::OneUser, updates.path().to_owned());
        assert!(setup.installs_on_restart());
        setup.replace(&downloaded(updates.path(), &stand_in)).unwrap();
        setup.restart(Path::new(""), &[MINIMIZED.to_owned()]).unwrap();
        let note = std::fs::read_to_string(updates.path().join(PENDING_NOTE)).unwrap();
        let pending = PendingSetup::parse(&note).unwrap();
        assert_eq!(pending.version, Version::new(1, 2, 0));
        assert_eq!(pending.log, updates.path().join("burnwarden-update-setup-1.2.0.log"));
    }

    /// An all-users copy in `root` whose administrator's run is `elevate`, and its download folder.
    fn all_users(root: &Path, elevate: Elevate) -> (RunSetup, PathBuf) {
        let updates = root.join("updates");
        std::fs::create_dir(&updates).unwrap();
        std::fs::create_dir(root.join("app")).unwrap();
        let mut setup = RunSetup::new(root.join("app").join("burnwarden.exe"), InstalledFor::AllUsers, updates.clone());
        setup.elevate = elevate;
        (setup, updates)
    }

    /// The folder can be written here, and the administrator's run is asked for all the same: the record decides.
    #[test]
    fn an_all_users_setup_is_started_as_administrator_while_the_app_is_open() {
        fn yes(program: &Path, arguments: &[String]) -> io::Result<u32> {
            assert!(program.ends_with("app/burnwarden.exe"));
            assert_eq!(arguments[0], update::REPLACE_FLAG);
            assert!(arguments[1].ends_with("burnwarden-update-setup-1.2.0.exe"), "{arguments:?}");
            let note = Path::new(&arguments[1]).with_file_name(PENDING_NOTE);
            assert!(!note.exists(), "no note while the question may still get a no");
            Ok(update::EXIT_DONE)
        }
        let root = tempfile::tempdir().unwrap();
        let (setup, updates) = all_users(root.path(), yes);
        setup.replace(&downloaded(&updates, b"setup")).unwrap();
        let note = PendingSetup::parse(&std::fs::read_to_string(updates.join(PENDING_NOTE)).unwrap()).unwrap();
        assert_eq!(note.log, root.path().join("app").join(ADMIN_LOG));
        // Nothing is left to start at the restart: a second start would fail here, as none is kept.
        setup.restart(Path::new(""), &[]).unwrap();
        assert!(setup.kept().is_none());
    }

    #[test]
    fn a_no_to_the_administrator_question_is_no_permission_and_leaves_no_note() {
        fn no(_: &Path, _: &[String]) -> io::Result<u32> {
            Err(io::Error::from_raw_os_error(desktop::ERROR_CANCELLED))
        }
        fn failed(_: &Path, _: &[String]) -> io::Result<u32> {
            Ok(update::EXIT_FAILED)
        }
        for elevate in [no as Elevate, failed] {
            let root = tempfile::tempdir().unwrap();
            let (setup, updates) = all_users(root.path(), elevate);
            let error = setup.replace(&downloaded(&updates, b"setup")).unwrap_err();
            assert!(matches!(error, InstallError::NoPermission | InstallError::Administrator { .. }), "{error:?}");
            assert!(!updates.join(PENDING_NOTE).exists());
        }
    }

    /// The administrator's setup never deletes the note, so after a good update the new version finds it: the
    /// record names that version, and nothing is reported. A stopped one is, its log left where it is.
    #[test]
    fn an_all_users_note_reports_only_a_setup_that_stopped() {
        let root = tempfile::tempdir().unwrap();
        let (setup, updates) = all_users(root.path(), |_, _| Ok(update::EXIT_DONE));
        let log = root.path().join("app").join(ADMIN_LOG);
        std::fs::write(&log, "the log").unwrap();
        setup.replace(&downloaded(&updates, b"setup")).unwrap();
        let app = root.path().join("app");
        let everyones = Some((app.as_path(), InstalledFor::AllUsers));
        let (old, new) = (Version::new(1, 1, 0), Version::new(1, 2, 0));
        let portable = Now { installed: None, ..now(&old, &|| true) };
        for other in [portable, now(&old, &|| true)] {
            assert_eq!(failed_setup(&updates, &other), None, "a portable copy's, or one's own, is not this one");
            assert!(updates.join(PENDING_NOTE).exists(), "left for the copy it is about");
        }
        assert_eq!(take_failed_setup(&updates, &Now { installed: everyones, ..now(&new, &|| true) }), None);
        assert!(!updates.join(PENDING_NOTE).exists(), "the app deletes it");
        setup.replace(&downloaded(&updates, b"setup")).unwrap();
        let stopped = take_failed_setup(&updates, &Now { installed: everyones, ..now(&old, &|| true) }).unwrap();
        assert_eq!(stopped.log, log);
        assert!(log.exists());
    }

    #[test]
    fn a_file_with_no_release_is_refused() {
        struct Bare(PathBuf);
        impl Staged for Bare {
            fn path(&self) -> &Path {
                &self.0
            }
            fn blake3(&self) -> &str {
                ""
            }
            fn signature(&self) -> &str {
                ""
            }
        }
        let updates = tempfile::tempdir().unwrap();
        let setup =
            RunSetup::new(PathBuf::from(r"C:\app\burnwarden.exe"), InstalledFor::OneUser, updates.path().to_owned());
        assert!(matches!(setup.replace(&Bare(updates.path().join("x"))), Err(InstallError::Replace(_))));
        assert!(setup.start(Reopen::Window, RunningCopy::WaitForItToQuit).is_err(), "nothing kept, nothing started");
    }

    #[test]
    fn a_note_left_behind_is_read_once_with_its_log_kept() {
        let updates = tempfile::tempdir().unwrap();
        let running = Version::new(1, 1, 0);
        assert_eq!(take_failed_setup(updates.path(), &now(&running, &|| true)), None);
        let log = updates.path().join(update::setup_log_name(&Version::new(1, 2, 0)));
        std::fs::write(&log, "the log").unwrap();
        let pending =
            PendingSetup { version: Version::new(1, 2, 0), page: "https://example.invalid/v1.2.0".to_owned(), log };
        std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).unwrap();
        let kept = updates.path().join(FAILED_SETUP_LOG);
        assert_eq!(
            take_failed_setup(updates.path(), &now(&running, &|| true)),
            Some(PendingSetup { log: kept.clone(), ..pending })
        );
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "the log", "moved out of the downloads' clean-up");
        assert_eq!(take_failed_setup(updates.path(), &now(&running, &|| true)), None, "deleted once read");
        std::fs::write(updates.path().join(PENDING_NOTE), "garbage").unwrap();
        assert_eq!(take_failed_setup(updates.path(), &now(&running, &|| true)), None);
        assert!(!updates.path().join(PENDING_NOTE).exists(), "a damaged note goes too");
    }

    #[test]
    fn a_note_for_an_installed_version_is_from_a_setup_that_finished() {
        let updates = tempfile::tempdir().unwrap();
        let pending = PendingSetup {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            log: updates.path().join("setup.log"),
        };
        std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).unwrap();
        assert_eq!(take_failed_setup(updates.path(), &now(&Version::new(1, 2, 0), &|| true)), None);
        assert!(!updates.path().join(PENDING_NOTE).exists());
        std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).unwrap();
        assert_eq!(
            take_failed_setup(updates.path(), &now(&Version::new(1, 3, 0), &|| false)),
            None,
            "a newer one since"
        );
    }

    #[test]
    fn the_running_versions_own_setup_that_stopped_is_reported() {
        let updates = tempfile::tempdir().unwrap();
        let pending = PendingSetup {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            log: updates.path().join("setup.log"),
        };
        std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).unwrap();
        assert_eq!(take_failed_setup(updates.path(), &now(&Version::new(1, 2, 0), &|| false)), Some(pending));
    }

    fn now<'a>(running: &'a Version, record_is_current: &'static dyn Fn() -> bool) -> Now<'a> {
        Now { running, record_is_current, installed: Some((Path::new(r"C:\app"), InstalledFor::OneUser)) }
    }

    #[test]
    fn a_failed_setup_without_a_log_points_where_it_would_have_been() {
        let updates = tempfile::tempdir().unwrap();
        let log = updates.path().join("missing.log");
        let pending = PendingSetup {
            version: Version::new(2, 0, 0),
            page: "https://example.invalid/v2.0.0".to_owned(),
            log: log.clone(),
        };
        std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).unwrap();
        assert_eq!(take_failed_setup(updates.path(), &now(&Version::new(1, 0, 0), &|| true)).map(|p| p.log), Some(log));
    }
}
