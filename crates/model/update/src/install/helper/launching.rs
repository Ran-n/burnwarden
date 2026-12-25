/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:56:12.648646
+ Revised: 	2026/12/25 01:33:06.913056
*/

//! The setup branch of the administrator's run. A setup's checked bytes are written into the program's
//! folder (an administrator's place) and started detached with the installer's own switches; its log
//! goes there too. The helper doesn't wait for it: the setup waits for the closing copy to end, and that
//! copy ends only after this helper has.

use std::io;
use std::path::Path;

use semver::Version;

use super::{HelperPorts, Refusal, Scene, home};
use crate::install::reason::HelperReason;
use crate::install::{ADMIN_LOG, ADMIN_TEMP, RunningCopy, SetupRun, is_staged_setup, staged_setup_name};
use crate::registration::InstalledFor;

/// Writes the checked setup into the program's folder and starts it for all users: only their copy comes
/// here. One that doesn't start is removed, so nothing is left to run later.
pub fn start_setup(bytes: &[u8], scene: &Scene, ports: &HelperPorts, version: &Version) -> Result<(), Refusal> {
    let folder = home(scene);
    clear_ended_setups(folder)
        .map_err(|error| Refusal::new(HelperReason::Setup, format!("another setup may still be running: {error}")))?;
    let temp = folder.join(ADMIN_TEMP);
    make_fresh_folder(&temp).map_err(|error| {
        Refusal::new(HelperReason::Setup, format!("the setup's temporary folder couldn't be made: {error}"))
    })?;
    let copy = folder.join(staged_setup_name(version));
    desktop::write_fresh(&copy, bytes)
        .map_err(|error| Refusal::new(HelperReason::Setup, format!("the setup couldn't be written: {error}")))?;
    let run = SetupRun {
        folder,
        log: &folder.join(ADMIN_LOG),
        // The app's note is in the user's folder, so it is the app's to delete.
        note: None,
        reopen: ports.reopen,
        running: RunningCopy::WaitForItToQuit,
        installed_for: InstalledFor::AllUsers,
    };
    ports.setup.launch(&copy, &run.arguments(), &temp).map_err(|error| {
        discard(&copy);
        Refusal::new(HelperReason::Setup, format!("the setup couldn't be started: {error}"))
    })?;
    tracing::info!(target: "burnwarden::update", %version, "the setup was started");
    // The setup runs from this copy, so the copy goes at the restart, like the replaced program.
    if let Err(error) = ports.ops.delete_at_restart(&copy) {
        tracing::warn!(target: "burnwarden::update", %error, "the setup's copy couldn't be scheduled for removal");
    }
    Ok(())
}

/// Removes the setups earlier runs started from here, before anything else of theirs is touched. One still running
/// can't be removed (Windows holds a running program's file, from its first moment to its last): this run then stops,
/// leaving that setup's temporary folder and log alone.
fn clear_ended_setups(folder: &Path) -> io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        if is_staged_setup(&entry.file_name().to_string_lossy()) && entry.file_type()?.is_file() {
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// An empty folder at `path`, with the permissions of the one it is in. What an earlier run left there goes first.
fn make_fresh_folder(path: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    std::fs::create_dir(path)
}

/// Removes a copy that won't be run. A failure is logged; the uninstaller takes what stays.
fn discard(copy: &Path) {
    match std::fs::remove_file(copy) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(target: "burnwarden::update", %error, "the setup's copy couldn't be removed"),
    }
}
