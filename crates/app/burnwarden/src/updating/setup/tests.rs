/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 20:04:22.487805
+ Revised: 	2026/12/27 20:21:29.230015
*/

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
    assert_eq!(take_failed_setup(updates.path(), &now(&Version::new(1, 3, 0), &|| false)), None, "a newer one since");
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
