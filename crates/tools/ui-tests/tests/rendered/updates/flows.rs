/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.157982
+ Revised: 	2026/12/27 20:21:30.892696
*/

//! Offer, install and restart; skip; settings before a check; cancel and quit mid-download;
//! quit during a hanging check; Stop skipping while a check runs.

use std::time::Duration;

use serde_json::json;
use test_forge::Reply;
use ui_tests::snapshot;

use super::rig::{BINARY, NEW, Rig, new_program};
use super::{Bar, find_banner, last_control, primary_button, wait_for_exit};
use crate::Case;

pub fn cases() -> Vec<Case> {
    vec![
        ("update settings before a check".to_owned(), Box::new(|_| settings_before_check())),
        ("update check at every start".to_owned(), Box::new(|_| check_at_start())),
        ("update no check at start when off".to_owned(), Box::new(|_| no_check_at_start_when_off())),
        ("update retry for newer settings when off".to_owned(), Box::new(|_| retry_for_newer_settings_when_off())),
        ("update offer, install and restart".to_owned(), Box::new(|_| install_and_restart())),
        ("update skip this version".to_owned(), Box::new(|_| skip_version())),
        ("update cancel mid-download".to_owned(), Box::new(|_| cancel_download())),
        ("update quit mid-download".to_owned(), Box::new(|_| quit_mid_download())),
        ("update quit during a hanging check".to_owned(), Box::new(|_| quit_during_check())),
        ("update stop skipping during a check".to_owned(), Box::new(|_| stop_skipping_during_check())),
    ]
}

/// Settings › Updates on a release build, before any check ("Not checked yet"), in both themes.
fn settings_before_check() -> Result<(), String> {
    let rig = Rig::new("update-settings")?;
    let mut app = rig.launch()?;
    for theme in ["light", "dark"] {
        app.show(json!({"page":"settings","settings_tab":"updates","theme":theme}), crate::screens::NORMAL)?;
        snapshot::check(&format!("settings-updates-release-{theme}"), &app.capture()?)?;
    }
    app.quit().map(drop)
}

/// Settings whose last check was a moment ago, with `automatic` as the choice to check by itself.
fn just_checked(automatic: &serde_json::Value) -> serde_json::Value {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs());
    json!({"theme":"light","language":"english","page":"meter",
        "updates":{"check_automatically":automatic,"last_check":now}})
}

/// A start looks for a new version by itself and offers it, even just after the last check.
fn check_at_start() -> Result<(), String> {
    let rig = Rig::new("update-start")?;
    let mut app = rig.launch_checking_by_itself(&just_checked(&json!(true)))?;
    app.wait_for(Duration::from_secs(20), |s| s["update"]["status"] == format!("available {NEW}"))?;
    find_banner(&mut app, Bar::Offer)?;
    app.quit().map(drop)?;
    let asked = (rig.forge.hits("/github"), rig.forge.hits("/gitlab"));
    if asked == (1, 1) { Ok(()) } else { Err(format!("GitHub and GitLab were asked {asked:?} times, not once")) }
}

/// With automatic checks off, a start asks nobody.
fn no_check_at_start_when_off() -> Result<(), String> {
    let rig = Rig::new("update-start-off")?;
    let app = rig.launch_checking_by_itself(&just_checked(&json!(false)))?;
    // Well past the two seconds a start waits.
    std::thread::sleep(Duration::from_secs(5));
    app.quit().map(drop)?;
    if rig.forge.requests().is_empty() { Ok(()) } else { Err("it checked with automatic checks off".to_owned()) }
}

/// Settings from a newer version are checked for even with automatic checks off and the version
/// skipped, and a failed check is made again a minute later, not at the ordinary 15.
fn retry_for_newer_settings_when_off() -> Result<(), String> {
    let rig = Rig::new("update-newer")?;
    rig.forge.route("/github", Reply::status(500));
    rig.forge.route("/gitlab", Reply::status(500));
    let mut settings = just_checked(&json!(false));
    settings["version"] = json!(99);
    settings["updates"]["skipped_version"] = json!(NEW);
    let mut app = rig.launch_checking_by_itself(&settings)?;
    let has_failed =
        |s: &serde_json::Value| s["update"]["status"].as_str().is_some_and(|text| text.starts_with("Failed"));
    app.wait_for(Duration::from_secs(20), has_failed)?;
    let failed = std::time::Instant::now();
    rig.publish(&new_program());
    app.wait_for(Duration::from_secs(90), |s| s["update"]["status"] == format!("available {NEW}"))?;
    let waited = failed.elapsed().as_secs();
    app.quit().map(drop)?;
    if waited >= 55 { Ok(()) } else { Err(format!("it checked again after {waited} s, not a minute")) }
}

/// The offer banner in both themes; a click on Update and restart installs and restarts.
fn install_and_restart() -> Result<(), String> {
    let rig = Rig::new("update-install")?;
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    for theme in ["dark", "light"] {
        app.show(json!({"theme":theme}), crate::screens::NORMAL)?;
        let (image, _, _) = find_banner(&mut app, Bar::Offer)?;
        snapshot::check(&format!("banner-offer-{theme}"), &image)?;
    }
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    let printed = wait_for_exit(&mut app, Duration::from_secs(30))?;
    let relaunch = printed.iter().find(|line| line.contains("\"relaunch\"")).ok_or("no restart was reported")?;
    if !relaunch.contains("program.exe") {
        return Err(format!("it would restart something else: {relaunch}"));
    }
    if std::fs::read(&rig.program).map_err(|e| e.to_string())? != new_program() {
        return Err("the program wasn't replaced with the download".to_owned());
    }
    rig.no_downloads_left()
}

/// Skip this version: the banner goes, the choice is saved, and nothing is downloaded.
fn skip_version() -> Result<(), String> {
    let rig = Rig::new("update-skip")?;
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    let primary = primary_button(&image, &colors, bar)?;
    let right_of_primary = ui_tests::image::Rect {
        x: primary.x + primary.width + 2,
        width: bar.x + bar.width - primary.x - primary.width - 2,
        ..bar
    };
    let skip = ui_tests::layout::ink_columns(&image, right_of_primary, colors.accent, 14);
    app.click(skip.first().ok_or("no Skip button")?.center())?;
    app.wait_for(Duration::from_secs(5), |s| s["settings"]["updates"]["skipped_version"] == NEW)?;
    let state = app.state()?;
    if !state["update"]["status"].as_str().unwrap_or_default().starts_with("Skipped") {
        return Err(format!("status after skipping: {}", state["update"]["status"]));
    }
    if rig.forge.hits(BINARY) != 0 {
        return Err("skipping downloaded the program".to_owned());
    }
    app.quit().map(drop)
}

/// Between the pieces of a slow download: a minute in all, so it never ends before a busy computer has
/// pressed Cancel.
const SLOW_PIECE: Duration = Duration::from_secs(1);

/// Cancel during a slow download: back to the offer, the partial file deleted, nothing replaced.
fn cancel_download() -> Result<(), String> {
    let rig = Rig::new("update-cancel")?;
    rig.forge.route(BINARY, Reply::ok(new_program()).paced(2000, SLOW_PIECE));
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    app.wait_for(Duration::from_secs(10), |s| s["update"]["phase"].as_str().unwrap_or("").starts_with("downloading"))?;
    // No baseline here: the percentage moves while it downloads. Its Cancel is drawn a moment
    // after the phase changes, so it is looked for until it shows.
    let cancel = poll(Duration::from_secs(5), || {
        let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
        last_control(&image, bar, colors.accent)
    })?;
    app.click(cancel.center())?;
    // Back to the offer, with nothing left of the download.
    app.wait_for(Duration::from_secs(10), |s| {
        s["update"]["phase"] == "idle"
            && s["update"]["status"].as_str().is_some_and(|status| status.starts_with("available"))
    })?;
    poll(Duration::from_secs(5), || rig.no_downloads_left())?;
    rig.program_unchanged()?;
    app.quit().map(drop)
}

/// Quitting mid-download stops it, deletes it, and exits without replacing anything.
fn quit_mid_download() -> Result<(), String> {
    let rig = Rig::new("update-quit")?;
    rig.forge.route(BINARY, Reply::ok(new_program()).paced(2000, SLOW_PIECE));
    let mut app = rig.launch()?;
    rig.check_until_offered(&mut app)?;
    let (image, colors, bar) = find_banner(&mut app, Bar::Offer)?;
    app.click(primary_button(&image, &colors, bar)?.center())?;
    app.wait_for(Duration::from_secs(10), |s| s["update"]["phase"].as_str().unwrap_or("").starts_with("downloading"))?;
    let printed = app.quit()?;
    if printed.iter().any(|line| line.contains("relaunch")) {
        return Err("quitting mid-download restarted".to_owned());
    }
    rig.no_downloads_left()?;
    rig.program_unchanged()
}

/// A check that never answers doesn't keep the app from quitting.
fn quit_during_check() -> Result<(), String> {
    let rig = Rig::new("update-hang")?;
    rig.forge.route("/github", Reply::hanging());
    rig.forge.route("/gitlab", Reply::hanging());
    let mut app = rig.launch()?;
    app.send(json!({ "cmd": "check" }))?;
    app.wait_for(Duration::from_secs(5), |s| s["update"]["checking"] == true)?;
    app.quit().map(drop)
}

/// Stop skipping pressed while a slow check that still skips the version runs: its answer is not
/// kept, the check is asked again, and the version is offered.
fn stop_skipping_during_check() -> Result<(), String> {
    let rig = Rig::new("update-unskip")?;
    rig.forge.route("/github", Reply::ok(rig.github_release()).paced(40, Duration::from_millis(100)));
    let mut app = rig.launch()?;
    app.show(json!({"updates":{"skipped_version":NEW}}), crate::screens::NORMAL)?;
    app.send(json!({ "cmd": "check" }))?;
    app.wait_for(Duration::from_secs(5), |s| s["update"]["checking"] == true)?;
    app.show(json!({"updates":{"skipped_version":null}}), crate::screens::NORMAL)?;
    app.wait_for(Duration::from_secs(60), |s| {
        s["update"]["checking"] == false && s["update"]["status"].as_str().unwrap_or_default().starts_with("available")
    })?;
    if rig.forge.hits("/github") < 2 {
        return Err("the check wasn't asked again after Stop skipping".to_owned());
    }
    app.quit().map(drop)
}

/// Tries `attempt` until it succeeds, a fifth of a second apart, for at most `limit`; the last
/// failure is the answer.
fn poll<T>(limit: Duration, mut attempt: impl FnMut() -> Result<T, String>) -> Result<T, String> {
    let deadline = std::time::Instant::now() + limit;
    loop {
        match attempt() {
            Ok(value) => return Ok(value),
            Err(error) if std::time::Instant::now() > deadline => return Err(error),
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}
