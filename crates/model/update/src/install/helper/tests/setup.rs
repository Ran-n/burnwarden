/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:56:13.383369
+ Revised: 	2026/12/25 01:33:06.989551
*/

//! The helper's setup branch: a verified setup is copied beside the program, checked there, and
//! started with the installer's switches; every refusal removes its copy and starts nothing.

use std::path::PathBuf;

use desktop::sibling;

use super::super::*;
use super::world::{Fake, World, signature_text, world};
use crate::install::{ADMIN_LOG, ADMIN_TEMP, PENDING_NOTE, staged_setup_name};
use crate::signature::SecretKey;
use crate::target::{Form, asset_name};

const SETUP_BYTES: &[u8] = b"setup bytes";

/// The name of the release's setup for `version`, as the signed statement names it.
fn setup_name(version: &str) -> String {
    asset_name(&Version::parse(version).unwrap(), Target::WindowsX86_64, Form::Setup)
}

/// Signs `bytes` as the setup of `version`, with the test key.
fn sign_setup(world: &World, bytes: &[u8], version: &str) {
    world.set_signature(signature_text(&world.key, bytes, version, &setup_name(version)));
}

/// Where the helper copies the setup for `version`: the program's own folder.
fn copy_of(world: &World, version: &str) -> PathBuf {
    let folder = world.program.parent().unwrap();
    folder.join(staged_setup_name(&Version::parse(version).unwrap()))
}

fn assert_refused_without_running(world: &World, code: &str) {
    assert_eq!(world.note_code().as_deref(), Some(code));
    assert!(world.setup.launched.borrow().is_empty(), "nothing runs");
    assert!(!copy_of(world, "0.2.0").exists(), "no copy is left");
    assert_eq!(world.program_bytes(), b"old version");
}

#[test]
fn a_verified_setup_is_copied_beside_the_program_and_started_with_the_installer_switches() {
    let world = world(SETUP_BYTES);
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Done);

    let launched = world.setup.launched.borrow();
    assert_eq!(launched.len(), 1);
    let (program, arguments) = &launched[0];
    assert_eq!(program, &copy_of(&world, "0.2.0"));
    let app = world.program.parent().unwrap();
    assert!(arguments.starts_with(&[
        "/VERYSILENT".to_owned(),
        "/SUPPRESSMSGBOXES".to_owned(),
        "/NORESTART".to_owned(),
        "/ALLUSERS".to_owned()
    ]));
    assert!(arguments.contains(&format!("/DIR={}", app.display())), "{arguments:?}");
    assert!(arguments.contains(&format!("/LOG={}", app.join(ADMIN_LOG).display())), "{arguments:?}");
    let named = world.folder.display().to_string();
    assert!(!arguments.iter().any(|argument| argument.contains(&named)), "nothing of the user's folder: {arguments:?}");
    assert!(arguments.contains(&"/WAITQUIT=60".to_owned()), "{arguments:?}");
    assert!(arguments.contains(&"/REOPEN=window".to_owned()), "{arguments:?}");
    assert_eq!(world.program_bytes(), b"old version", "the running program is not replaced by a setup");
    assert_eq!(std::fs::read(program).unwrap(), SETUP_BYTES);
}

#[test]
fn a_setup_unpacks_itself_in_a_fresh_folder_beside_the_program() {
    let world = world(SETUP_BYTES);
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    let temp = world.program.with_file_name(ADMIN_TEMP);
    std::fs::create_dir(&temp).unwrap();
    std::fs::write(temp.join("left by an earlier run"), b"x").unwrap();
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Done);
    assert_eq!(*world.setup.temp.borrow(), Some(temp));
}

/// A setup still at work: its file is in use, as a running program's is, and its unpacked files are beside it.
#[cfg(windows)]
#[test]
fn a_second_update_leaves_the_files_of_a_setup_still_running() {
    use std::os::windows::fs::OpenOptionsExt;
    const SHARE_READ: u32 = 1;
    let world = world(SETUP_BYTES);
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    let running = copy_of(&world, "0.1.5");
    std::fs::write(&running, b"running").unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(SHARE_READ).open(&running).unwrap();
    let unpacked = world.program.with_file_name(ADMIN_TEMP).join("is-1.tmp");
    std::fs::create_dir_all(&unpacked).unwrap();
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_refused_without_running(&world, "setup");
    assert!(running.exists() && unpacked.exists());
    drop(held);
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Done);
    assert!(!running.exists() && !unpacked.exists(), "an ended one's files go");
}

#[test]
fn a_setup_with_nowhere_to_unpack_is_not_started() {
    let world = world(SETUP_BYTES);
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    // A file where the folder should go: it is no folder to clear.
    std::fs::write(world.program.with_file_name(ADMIN_TEMP), b"x").unwrap();
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_refused_without_running(&world, "setup");
}

#[test]
fn a_setup_of_another_account_does_not_open_the_app() {
    let mut world = world(SETUP_BYTES);
    world.reopen = Reopen::Never;
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Done);
    let launched = world.setup.launched.borrow();
    assert!(!launched[0].1.iter().any(|argument| argument.starts_with("/REOPEN")), "{:?}", launched[0].1);
}

/// Started, refused or failed, the helper leaves the user's folder exactly as it was: notes, logs and files of
/// its names planted there included.
#[test]
fn nothing_in_the_download_folder_is_written_or_deleted() {
    for (signed, started) in [(SETUP_BYTES, true), (b"other bytes".as_slice(), false)] {
        let world = world(SETUP_BYTES);
        sign_setup(&world, signed, "0.2.0");
        for name in [PENDING_NOTE, ADMIN_LOG, "burnwarden-update-1.reason", "burnwarden-update-setup-0.2.0.log"] {
            std::fs::write(world.folder.join(name), b"planted").unwrap();
        }
        let before = world.download_folder();
        let exit = world.run(&Fake::absent(), &world.trusted());
        assert_eq!(exit == HelperExit::Done, started);
        assert_eq!(world.download_folder(), before);
    }
}

#[test]
fn a_setup_changed_after_signing_is_refused_before_anything_runs() {
    let world = world(b"tampered bytes");
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_refused_without_running(&world, "checksum");
}

#[test]
fn a_setup_from_a_stranger_is_refused_unsigned() {
    let world = world(SETUP_BYTES);
    let stranger = SecretKey::generate().unwrap();
    world.set_signature(signature_text(&stranger, SETUP_BYTES, "0.2.0", &setup_name("0.2.0")));
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_refused_without_running(&world, "unsigned");
}

#[test]
fn a_setup_for_an_older_or_equal_version_is_refused() {
    for version in ["0.1.0", "0.0.9"] {
        let world = world(SETUP_BYTES);
        sign_setup(&world, SETUP_BYTES, version);
        assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed, "{version}");
        assert_eq!(world.note_code().as_deref(), Some("not-newer"), "{version}");
        assert!(world.setup.launched.borrow().is_empty(), "{version}");
    }
}

#[test]
fn a_setup_statement_naming_another_file_is_refused() {
    let world = world(SETUP_BYTES);
    let other = format!("{}-other", setup_name("0.2.0"));
    world.set_signature(signature_text(&world.key, SETUP_BYTES, "0.2.0", &other));
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_eq!(world.note_code().as_deref(), Some("wrong-statement"));
    assert!(world.setup.launched.borrow().is_empty());
}

#[test]
fn a_setup_that_will_not_start_is_refused_and_leaves_no_copy() {
    let mut world = world(SETUP_BYTES);
    world.setup.fail = true;
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_eq!(world.note_code().as_deref(), Some("setup"));
    assert_eq!(world.setup.launched.borrow().len(), 1, "the start was tried once");
    assert!(!copy_of(&world, "0.2.0").exists(), "no copy is left");
    assert_eq!(world.program_bytes(), b"old version");
}

#[test]
fn a_setup_whose_copy_cannot_be_made_is_refused_as_setup() {
    let world = world(SETUP_BYTES);
    sign_setup(&world, SETUP_BYTES, "0.2.0");
    // A folder where the copy should go: the copy can't be created over it.
    std::fs::create_dir(copy_of(&world, "0.2.0")).unwrap();
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Failed);
    assert_eq!(world.note_code().as_deref(), Some("setup"));
    assert!(world.setup.launched.borrow().is_empty());
    assert_eq!(world.program_bytes(), b"old version");
}

#[test]
fn a_portable_statement_never_starts_a_setup() {
    let world = world(SETUP_BYTES);
    world.sign_newer(SETUP_BYTES);
    assert_eq!(world.run(&Fake::absent(), &world.trusted()), HelperExit::Done);
    assert!(world.setup.launched.borrow().is_empty());
    assert_eq!(std::fs::read(sibling(&world.program, ".old")).unwrap(), b"old version");
}
