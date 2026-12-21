/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.249024
+ Revised: 	2026/12/21 17:10:51.801391
*/

//! A wrong signature or a wrong checksum is refused with a plain sentence, and nothing is replaced.

use std::time::Duration;

use test_forge::Reply;
use ui_tests::snapshot;
use update::signature::SecretKey;
use update::signature::hashes::{checksum_line, digest};

use super::rig::{BINARY, NEW, Rig, new_program};
use super::{Bar, find_banner, primary_button};
use crate::Case;

pub fn cases() -> Vec<Case> {
    vec![
        ("update wrong signature refused".to_owned(), Box::new(|_| wrong_signature())),
        ("update wrong checksum refused".to_owned(), Box::new(|_| wrong_checksum())),
        ("update installer stopped".to_owned(), Box::new(|_| installer_stopped())),
    ]
}

/// Click Update and restart, then wait for the refusal banner.
fn try_update(rig: &Rig, expected: &str) -> Result<ui_tests::TestApp, String> {
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    app.wait_for(Duration::from_secs(20), |s| s["update"]["problem"].as_str().is_some_and(|p| p.contains(expected)))?;
    std::thread::sleep(Duration::from_millis(400));
    Ok(app)
}

/// A stranger's signature: refused before the program is requested at all.
fn wrong_signature() -> Result<(), String> {
    let rig = Rig::new("update-signature")?;
    let stranger = SecretKey::generate().map_err(|e| e.to_string())?;
    rig.forge.route("/dl/sig", Reply::ok(rig.signature(&stranger, &new_program())));
    let mut app = try_update(&rig, "NotSigned")?;
    app.expect_error("release signature refused");
    let (image, _, _) = find_banner(&mut app, Bar::Problem)?;
    snapshot::check("banner-signature-refused-light", &image)?;
    if rig.forge.hits(BINARY) != 0 {
        return Err("the program was requested despite a stranger's signature".to_owned());
    }
    rig.program_unchanged()?;
    rig.no_downloads_left()?;
    app.quit().map(drop)
}

/// The installer an earlier run started on its way out stopped before it finished, so its note is
/// still there: the next start says so in the banner, with the log, and the note is gone.
fn installer_stopped() -> Result<(), String> {
    let rig = Rig::new("update-installer-stopped")?;
    std::fs::create_dir_all(&rig.downloads).map_err(|e| e.to_string())?;
    let note = update::PendingSetup {
        version: semver::Version::parse(NEW).map_err(|e| e.to_string())?,
        page: "https://github.com/Ran-n/burnwarden/releases/tag/v9.9.9".to_owned(),
        // A fixed path, so the picture is the same on every computer and shows no user name.
        log: std::path::PathBuf::from(r"C:\cache\updates\burnwarden-update-setup-9.9.9.log"),
    };
    std::fs::write(rig.downloads.join(update::PENDING_NOTE), note.to_text()).map_err(|e| e.to_string())?;
    let mut app = rig.launch()?;
    app.wait_for(Duration::from_secs(20), |s| s["update"]["problem"].as_str().is_some_and(|p| p.contains("Setup")))?;
    std::thread::sleep(Duration::from_millis(400));
    app.expect_error("the installer stopped before it finished");
    let (image, _, _) = find_banner(&mut app, Bar::Problem)?;
    snapshot::check("banner-installer-stopped-light", &image)?;
    if rig.downloads.join(update::PENDING_NOTE).exists() {
        return Err("the note was left for the next start".to_owned());
    }
    rig.program_unchanged()?;
    app.quit().map(drop)
}

/// The program doesn't match the signed checksum: downloaded, refused, deleted.
fn wrong_checksum() -> Result<(), String> {
    let rig = Rig::new("update-checksum")?;
    let other: Vec<u8> = new_program().iter().map(|b| b.wrapping_add(1)).collect();
    // The checksum and signature describe other bytes than the forge serves.
    rig.forge.route("/dl/b3", Reply::ok(checksum_line(&digest(&other), &Rig::asset())));
    rig.forge.route("/dl/sig", Reply::ok(rig.signature(&rig.key, &other)));
    let mut app = try_update(&rig, "ChecksumMismatch")?;
    app.expect_error("download refused");
    let (image, _, _) = find_banner(&mut app, Bar::Problem)?;
    snapshot::check("banner-checksum-refused-light", &image)?;
    rig.program_unchanged()?;
    rig.no_downloads_left()?;
    app.quit().map(drop)
}
