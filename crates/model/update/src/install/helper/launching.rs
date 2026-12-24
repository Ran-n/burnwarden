/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:56:12.648646
+ Revised: 	2026/12/24 21:30:29.124776
*/

//! The setup branch of the administrator's run. A verified setup is copied into the program's
//! folder (an administrator's place), checked again there, and started detached with the
//! installer's own switches. The helper doesn't wait for it: the setup waits for the closing copy to
//! end, and that copy ends only after this helper has.

use std::io;
use std::path::Path;

use desktop::copy_fresh;

use super::{HelperPorts, Refusal, Scene, Signed, check_copy};
use crate::install::reason::HelperReason;
use crate::install::{PENDING_NOTE, Reopen, RunningCopy, SetupRun, setup_log_name, staged_setup_name};
use crate::registration::InstalledFor;

/// Copies the verified setup into the program's folder, checks the copy, and starts it for all users: only
/// their copy comes here ([`setup_route`](crate::setup_route)). Every refusal or failure removes the
/// copy first, so nothing is left to run later.
pub fn start_setup(download: &Path, scene: &Scene, ports: &HelperPorts, signed: &Signed) -> Result<(), Refusal> {
    let version = &signed.statement.version;
    let install_folder = scene.program.parent().unwrap_or_else(|| Path::new(""));
    let copy = install_folder.join(staged_setup_name(version));
    stage_and_check(download, &copy, signed)?;
    let run = SetupRun {
        folder: install_folder,
        log: &scene.folder.join(setup_log_name(version)),
        note: &scene.folder.join(PENDING_NOTE),
        // Explorer opens an all-users copy again, and it passes no arguments on.
        reopen: Reopen::Window,
        running: RunningCopy::WaitForItToQuit,
        installed_for: InstalledFor::AllUsers,
    };
    ports.setup.launch(&copy, &run.arguments()).map_err(|error| {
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

/// Copies the download to `copy` (created fresh) and checks the copy against the signed hash and
/// signature. A copy that can't be made or doesn't check is removed.
fn stage_and_check(download: &Path, copy: &Path, signed: &Signed) -> Result<(), Refusal> {
    if let Err(error) = copy_fresh(download, copy) {
        discard(copy);
        return Err(Refusal::new(HelperReason::Setup, format!("the setup couldn't be copied: {error}")));
    }
    check_copy(copy, signed.text, signed.key, &signed.statement.blake3).map_err(|error| {
        discard(copy);
        let reason =
            if error.kind() == io::ErrorKind::InvalidData { HelperReason::Checksum } else { HelperReason::Setup };
        Refusal::new(reason, error.to_string())
    })
}

/// Removes a copy that won't be run. A failure is logged; the copy stays until the next clean-up.
fn discard(copy: &Path) {
    match std::fs::remove_file(copy) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(target: "burnwarden::update", %error, "the setup's copy couldn't be removed"),
    }
}
