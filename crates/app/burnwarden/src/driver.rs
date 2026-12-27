/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.203378
+ Revised: 	2026/12/27 13:48:43.823386
*/

//! The rendered UI test driver: debug builds started with `BURNWARDEN_UI_TEST=1` read one JSON
//! command per stdin line and answer with one `@@{…}` line on stdout. Clicks never come through
//! here: tests post them to the window, like a person would.
//!
//! Commands: `{"cmd":"show","settings":{…},"size":[w,h]}` (a partial settings object, merged;
//! the size without the height the bars at the top add),
//! `{"cmd":"state"}`, `{"cmd":"check"}` (Check now for updates), `{"cmd":"refresh"}` (ask for
//! usage now), `{"cmd":"tray","event":"open"}` (or `action`, `quit`: the tray's events, with no
//! icon on the desktop), `{"cmd":"quit"}`. The app's usage comes from the stand-in.

mod command;
mod privacy;
mod state;

use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::Duration;

use gpui_kit::{App, AsyncApp, Entity, px, size};
use serde_json::{Value, json};
use session::Session;
use updates_ui::Updater;

use crate::app_window::AppWindow;
use command::Command;

/// Time for a change to be laid out and painted before the reply says it is done.
const SETTLE: Duration = Duration::from_millis(400);
const POLL: Duration = Duration::from_millis(50);
/// How long a resize may take on a busy computer.
const RESIZE_LIMIT: Duration = Duration::from_secs(5);

/// Whether this run is driven by the UI tests (debug builds only).
pub fn is_active() -> bool {
    cfg!(debug_assertions) && std::env::var_os("BURNWARDEN_UI_TEST").is_some()
}

/// Whether the test window may be seen (`BURNWARDEN_SHOW_TEST_WINDOW=1`), for watching a run.
pub fn shows_window() -> bool {
    std::env::var_os("BURNWARDEN_SHOW_TEST_WINDOW").is_some_and(|value| value == "1")
}

/// Whether the driven app shows its real tray icon (`BURNWARDEN_UI_TEST_TRAY=1`), for the
/// real-input tests that click it. Otherwise the tray's events come as driver commands.
pub fn keeps_tray() -> bool {
    std::env::var_os("BURNWARDEN_UI_TEST_TRAY").is_some_and(|value| value == "1")
}

/// Whether the driven app makes its automatic update checks (`BURNWARDEN_UI_TEST_CHECKS=on`), for the
/// test of the check at start. Otherwise a driven app checks only when told to.
pub fn checks_for_updates() -> bool {
    is_active() && std::env::var_os("BURNWARDEN_UI_TEST_CHECKS").is_some_and(|value| value == "on")
}

/// Whether animations play. Driven, Windows' setting is left out, so a run doesn't depend on the
/// computer's: on, unless `BURNWARDEN_UI_TEST_MOTION=off`.
pub fn shows_animations() -> bool {
    if is_active() {
        return std::env::var_os("BURNWARDEN_UI_TEST_MOTION").is_none_or(|value| value != "off");
    }
    desktop::shows_animations()
}

pub struct Driver {
    pub session: Entity<Session>,
    pub updater: Entity<Updater>,
    pub window: Entity<AppWindow>,
}

/// Starts reading commands; each answer is printed once its work has settled.
pub fn start(driver: Driver, cx: &mut App) {
    let lines = read_stdin();
    cx.spawn(async move |cx| {
        loop {
            match lines.try_recv() {
                Ok(line) => {
                    let reply = run(&driver, &line, cx).await;
                    answer(reply);
                }
                Err(mpsc::TryRecvError::Empty) => cx.background_executor().timer(POLL).await,
                Err(mpsc::TryRecvError::Disconnected) => {
                    cx.update(|cx| cx.quit());
                    break;
                }
            }
        }
    })
    .detach();
}

fn read_stdin() -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("burnwarden-test-driver".to_owned()).spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    if let Err(error) = spawned {
        tracing::error!(target: "burnwarden::driver", %error, "the test driver couldn't read commands");
    }
    receiver
}

/// Prints one answer; nothing for `null`, what Quit returns once it has answered for itself.
fn answer(reply: Value) {
    if reply.is_null() {
        return;
    }
    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "@@{reply}").and_then(|()| stdout.flush()).is_err() {
        tracing::error!(target: "burnwarden::driver", "the test driver couldn't answer");
    }
}

async fn run(driver: &Driver, line: &str, cx: &mut AsyncApp) -> Value {
    let result = match Command::parse(line) {
        Ok(command) => execute(driver, command, cx).await,
        Err(error) => Err(error),
    };
    result.unwrap_or_else(|error| json!({ "ok": false, "error": error }))
}

async fn execute(driver: &Driver, command: Command, cx: &mut AsyncApp) -> Result<Value, String> {
    match command {
        Command::Show { settings, size: wanted } => {
            show(driver, settings, wanted, cx)?;
            resized(driver, wanted, cx).await?;
            cx.background_executor().timer(SETTLE).await;
            Ok(json!({ "ok": true }))
        }
        Command::State => cx.update(|cx| state::of(driver, cx)),
        Command::Check => {
            cx.update(|cx| {
                driver.updater.update(cx, |updater, cx| updater.check_now(updates_ui::CheckOrigin::User, cx))
            });
            Ok(json!({ "ok": true }))
        }
        Command::Tray(event) => {
            cx.update(|cx| driver.window.update(cx, |window, cx| window.on_tray_event(event, cx)));
            cx.background_executor().timer(SETTLE).await;
            Ok(json!({ "ok": true }))
        }
        Command::Refresh => {
            cx.update(|cx| driver.session.update(cx, |session, cx| session.refresh_now(cx)));
            cx.background_executor().timer(SETTLE).await;
            Ok(json!({ "ok": true }))
        }
        Command::Quit => {
            // Answered before quitting, since nothing may run after; the loop answers nothing more.
            answer(json!({ "ok": true, "quitting": true }));
            cx.update(|cx| cx.quit());
            Ok(Value::Null)
        }
    }
}

/// Waits for the window to have the size asked for: Windows gives it when it gets to it, which on a
/// busy computer is later than [`SETTLE`].
async fn resized(driver: &Driver, wanted: Option<(f32, f32)>, cx: &mut AsyncApp) -> Result<(), String> {
    let Some((width, height)) = wanted else { return Ok(()) };
    let polls = RESIZE_LIMIT.as_millis() / POLL.as_millis();
    for _ in 0..polls {
        let has_it = cx.update(|cx| {
            let window = driver.window.read(cx).window().ok_or("the window is hidden")?;
            let height = height + workspace::grown_by(cx);
            window
                .update(cx, |_, window, _| {
                    let size = window.viewport_size();
                    (f32::from(size.width) - width).abs() < 1. && (f32::from(size.height) - height).abs() < 1.
                })
                .map_err(|error| error.to_string())
        })?;
        if has_it {
            return Ok(());
        }
        cx.background_executor().timer(POLL).await;
    }
    Err(format!("the window didn't take the size {width}x{height}"))
}

fn show(driver: &Driver, patch: Option<Value>, wanted: Option<(f32, f32)>, cx: &mut AsyncApp) -> Result<(), String> {
    cx.update(|cx| {
        if let Some(patch) = patch {
            let current = serde_json::to_value(driver.session.read(cx).settings()).map_err(|e| e.to_string())?;
            let next = serde_json::from_value(command::merge(current, patch)).map_err(|e| e.to_string())?;
            driver.session.update(cx, |session, cx| session.update_settings(|settings| *settings = next, cx));
        }
        if let Some((width, height)) = wanted {
            let window = driver.window.read(cx).window().ok_or("the window is hidden")?;
            window
                .update(cx, |_, window, cx| window.resize(size(px(width), px(height + workspace::grown_by(cx)))))
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    })
}
