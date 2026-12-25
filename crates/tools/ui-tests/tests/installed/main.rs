/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:52.432234
+ Revised: 	2026/12/25 01:33:07.395827
*/

//! Installed-update tests (Windows, opt-in): a real installation, updated the way an older
//! version's updater did (only the program swapped), finishes the update at its next start by
//! fetching its own version's setup from a local forge, verified with a test key, and running it.
//! The setup closes the app, renews the record and the shortcuts, and reopens the app in the tray.
//!
//! ```sh
//! cargo build -p burnwarden && cargo test -p burnwarden-ui-tests --test installed
//! ```
//!
//! It builds the installer test's own installer (`build-installer.ps1 -TestIdentity`: another id
//! and name, so a real installation is never touched) from the debug program, installs it into a
//! scratch folder, and uninstalls it at the end, pass or fail. Needs Inno Setup 6. About a minute.

mod system;
mod watch;
mod world;

use std::process::ExitCode;
use std::time::{Duration, Instant};

use serde_json::json;
use ui_tests::update_bar::{Bar, find_banner, primary_button};
use watch::{stage, within_limit};
use world::{Installed, World, take_cleanup_failures};

type Case = (&'static str, fn(&World) -> Result<(), String>);

fn main() -> ExitCode {
    let world = match World::new() {
        Ok(world) => world,
        Err(error) => {
            eprintln!("installed-update tests couldn't start: {error}");
            return ExitCode::FAILURE;
        }
    };
    let cases: [Case; 3] = [
        ("an installed copy's update downloads and keeps the setup", update_through_setup),
        ("an installed copy swapped by an older updater runs its setup once", swapped_by_older_updater),
        ("claudemeter's installed copy swapped by its updater is taken over", swapped_claudemeter),
    ];
    let mut failed = 0;
    for (name, case) in cases {
        println!("        {name}:");
        let started = Instant::now();
        let outcome = within_limit(|| case(&world));
        let failures = take_cleanup_failures();
        let outcome = match (outcome, failures.is_empty()) {
            (outcome, true) => outcome,
            (Ok(()), false) => Err(format!("its clean-up failed: {}", failures.join("; "))),
            (Err(error), false) => Err(format!("{error}; its clean-up failed too: {}", failures.join("; "))),
        };
        match outcome {
            Ok(()) => println!("ok      {name} ({:.1} s)", started.elapsed().as_secs_f64()),
            Err(error) => {
                failed += 1;
                println!("FAILED  {name}: {error}");
            }
        }
    }
    println!("{} of {} passed", cases.len() - failed, cases.len());
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// 0.5.0's updater swapped `burnwarden.exe` for this version and left the rest: the record at the
/// old version and a shortcut spelled the old way.
fn swapped_by_older_updater(world: &World) -> Result<(), String> {
    let installed = Installed::new(world, "swapped", "burnwarden")?;
    installed.set_record_version("0.4.0")?;
    installed.respell_shortcuts()?;
    let mut app = installed.start("burnwarden.exe")?;
    installed.wait_for_refresh(&mut app)?;
    installed.expect_renewed()?;
    installed.expect_no_second_setup()
}

/// claudemeter 0.3.1's updater swapped `claudemeter.exe` (the bridge copy) in its own folder: the
/// setup must put `burnwarden.exe` there, remove `claudemeter.exe`, and reopen the new name.
fn swapped_claudemeter(world: &World) -> Result<(), String> {
    let installed = Installed::new(world, "claudemeter", "claudemeter")?;
    installed.set_record_version("0.3.1")?;
    installed.rename_program("burnwarden.exe", "claudemeter.exe")?;
    let mut app = installed.start("claudemeter.exe")?;
    installed.wait_for_refresh(&mut app)?;
    installed.expect_renewed()?;
    if installed.folder.join("claudemeter.exe").exists() {
        return Err("claudemeter.exe was left in the folder".to_owned());
    }
    installed.expect_no_second_setup()
}

/// Update and restart on an installed copy: the setup is downloaded (never the portable program),
/// checked, kept under its download name, and the restart runs it. The driver reports the restart
/// instead of making it; the setup's run itself is the two cases below and `test-installer.ps1`.
fn update_through_setup(world: &World) -> Result<(), String> {
    let installed = Installed::new(world, "update", "burnwarden")?;
    let newer = semver::Version::new(9, 9, 9);
    installed.publish(world, &newer)?;
    stage("starting the app with its window");
    let mut app = installed.launch_driven()?;
    app.show(json!({"page":"settings","settings_tab":"updates","theme":"light","language":"english"}), (460, 360))?;
    app.send(json!({ "cmd": "check" }))?;
    app.wait_for(Duration::from_secs(20), |state| state["update"]["status"] == "available 9.9.9")?;
    app.settle()?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    stage("waiting for the app to download the setup and close");
    let printed = wait_for_exit(&mut app)?;
    let restart = printed.iter().find(|line| line.contains("\"relaunch\"")).ok_or("no restart was reported")?;
    if !restart.contains("\"installs\":true") {
        return Err(format!("the restart wouldn't run the setup: {restart}"));
    }
    if installed.setup_hits() != 1 {
        return Err(format!("the setup was fetched {} times", installed.setup_hits()));
    }
    let kept = std::fs::read(installed.downloads().join("burnwarden-update-setup-9.9.9.exe"))
        .map_err(|e| format!("the setup wasn't kept: {e}"))?;
    if kept != world.setup_bytes()? {
        return Err("the kept setup isn't the published one".to_owned());
    }
    Ok(())
}

/// Waits up to 30 s for the driven app to end by itself; what it printed meanwhile.
fn wait_for_exit(app: &mut ui_tests::TestApp) -> Result<Vec<String>, String> {
    let mut printed = Vec::new();
    wait_until(Duration::from_secs(30), "the app's restart", || {
        printed.extend(app.remaining_output());
        Ok(app.exit_status().is_some())
    })?;
    printed.extend(app.remaining_output());
    Ok(printed)
}

/// Polls `condition` every 250 ms until it holds or `limit` passes.
fn wait_until(limit: Duration, what: &str, mut condition: impl FnMut() -> Result<bool, String>) -> Result<(), String> {
    let end = Instant::now() + limit;
    loop {
        if condition()? {
            return Ok(());
        }
        if Instant::now() > end {
            return Err(format!("{what} didn't happen within {} s", limit.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}
