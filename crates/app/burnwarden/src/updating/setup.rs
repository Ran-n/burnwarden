/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:48.979933
+ Revised: 	2026/12/21 17:40:53.790287
*/

//! An installed copy's update: the verified setup is kept beside the downloads, then run without
//! a window once the app closes. The setup renews the program, the shortcuts, the uninstaller and
//! the installed-app record together, and reopens the app the way it was.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use semver::Version;
use update::{
    InstallError, PENDING_NOTE, PendingSetup, Reopen, Replacer, RunningCopy, SetupRun, Staged, copy_has_hash,
};

use crate::cli::MINIMIZED;

const LOG: &str = "burnwarden::update";

/// A setup kept for the restart.
#[derive(Debug, Clone)]
struct Kept {
    path: PathBuf,
    blake3: String,
    version: Version,
    page: String,
}

/// The installed copy's way to update.
pub struct RunSetup {
    /// The folder the installed program is in.
    pub folder: PathBuf,
    /// The download folder, where the setup, its log and the note are kept.
    pub updates: PathBuf,
    kept: Mutex<Option<Kept>>,
}

impl RunSetup {
    pub fn new(folder: PathBuf, updates: PathBuf) -> Self {
        Self { folder, updates, kept: Mutex::new(None) }
    }

    fn kept(&self) -> Option<Kept> {
        self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Starts the kept setup: checked again (the folder is the user's), the note written, then
    /// run. `running` says whether this copy is closing to update or the setup must close it.
    pub fn start(&self, reopen: Reopen, running: RunningCopy) -> io::Result<()> {
        let kept = self.kept().ok_or_else(|| io::Error::other("no setup is kept"))?;
        copy_has_hash(&kept.path, &kept.blake3)?;
        let log = self.updates.join(update::setup_log_name(&kept.version));
        let note = self.updates.join(PENDING_NOTE);
        let pending = PendingSetup { version: kept.version.clone(), page: kept.page.clone(), log: log.clone() };
        std::fs::write(&note, pending.to_text())?;
        let run = SetupRun { folder: &self.folder, log: &log, note: &note, reopen, running };
        tracing::info!(target: LOG, version = %kept.version, "starting the installer");
        desktop::launch_detached(&kept.path, &run.arguments()).inspect_err(|_| {
            // Nothing will delete the note: it would report a setup that never ran.
            if let Err(error) = std::fs::remove_file(&note) {
                tracing::warn!(target: LOG, %error, "the installer's note couldn't be removed");
            }
        })
    }
}

impl Replacer for RunSetup {
    /// Keeps a copy of the verified setup under its download name, checked against the signed hash.
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let failed = |error: io::Error| InstallError::Replace(error.to_string());
        let (version, page) =
            file.release().ok_or_else(|| InstallError::Replace("not a release's setup".to_owned()))?;
        let path = self.updates.join(update::staged_setup_name(version));
        std::fs::copy(file.path(), &path).map_err(failed)?;
        copy_has_hash(&path, file.blake3()).map_err(failed)?;
        let kept = Kept { path, blake3: file.blake3().to_owned(), version: version.clone(), page: page.to_owned() };
        *self.kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(kept);
        tracing::info!(target: LOG, %version, "installer kept for the restart");
        Ok(())
    }

    /// The setup reopens the app when it ends.
    fn restart(&self, _program: &Path, arguments: &[String]) -> io::Result<()> {
        let reopen = if arguments.iter().any(|argument| argument == MINIMIZED) { Reopen::Tray } else { Reopen::Window };
        self.start(reopen, RunningCopy::WaitForItToQuit)
    }

    fn installs_on_restart(&self) -> bool {
        true
    }
}

/// The note an earlier run's setup left: it stopped before it finished. Read once and deleted.
pub fn take_failed_setup(updates: &Path) -> Option<PendingSetup> {
    let note = updates.join(PENDING_NOTE);
    let text = match std::fs::read_to_string(&note) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(target: LOG, %error, "the installer's note couldn't be read");
            return None;
        }
    };
    if let Err(error) = std::fs::remove_file(&note) {
        tracing::warn!(target: LOG, %error, "the installer's note couldn't be removed");
    }
    let pending = PendingSetup::parse(&text);
    match &pending {
        Some(pending) => {
            tracing::error!(target: LOG, version = %pending.version, "the installer stopped before it finished")
        }
        None => tracing::warn!(target: LOG, "the installer's note was damaged; it was removed"),
    }
    pending
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let setup = RunSetup::new(PathBuf::from(r"C:\app"), updates.path().to_owned());
        setup.replace(&downloaded(updates.path(), b"setup")).unwrap();
        let kept = updates.path().join("burnwarden-update-setup-1.2.0.exe");
        assert_eq!(std::fs::read(kept).unwrap(), b"setup");
    }

    #[test]
    fn a_kept_setup_changed_since_is_never_started() {
        let updates = tempfile::tempdir().unwrap();
        let setup = RunSetup::new(PathBuf::from(r"C:\app"), updates.path().to_owned());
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
        let setup = RunSetup::new(PathBuf::from(r"C:\app"), updates.path().to_owned());
        assert!(setup.installs_on_restart());
        setup.replace(&downloaded(updates.path(), &stand_in)).unwrap();
        setup.restart(Path::new(r"C:\app\burnwarden.exe"), &[MINIMIZED.to_owned()]).unwrap();
        let note = std::fs::read_to_string(updates.path().join(PENDING_NOTE)).unwrap();
        let pending = PendingSetup::parse(&note).unwrap();
        assert_eq!(pending.version, Version::new(1, 2, 0));
        assert_eq!(pending.log, updates.path().join("burnwarden-update-setup-1.2.0.log"));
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
        let setup = RunSetup::new(PathBuf::from(r"C:\app"), updates.path().to_owned());
        assert!(matches!(setup.replace(&Bare(updates.path().join("x"))), Err(InstallError::Replace(_))));
        assert!(setup.start(Reopen::Window, RunningCopy::WaitForItToQuit).is_err(), "nothing kept, nothing started");
    }

    #[test]
    fn a_note_left_behind_is_read_once() {
        let updates = tempfile::tempdir().unwrap();
        assert_eq!(take_failed_setup(updates.path()), None);
        let pending = PendingSetup {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0".to_owned(),
            log: updates.path().join("setup.log"),
        };
        std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).unwrap();
        assert_eq!(take_failed_setup(updates.path()), Some(pending));
        assert_eq!(take_failed_setup(updates.path()), None, "deleted once read");
        std::fs::write(updates.path().join(PENDING_NOTE), "garbage").unwrap();
        assert_eq!(take_failed_setup(updates.path()), None);
        assert!(!updates.path().join(PENDING_NOTE).exists(), "a damaged note goes too");
    }
}
