/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:44:20.187236
+ Revised: 	2026/12/20 00:23:20.114183
*/

//! The tray icon under the real mouse: a left click brings the window back, a right click opens
//! the menu. The app shows its real icon here (`BURNWARDEN_UI_TEST_TRAY=1`), on the taskbar or among
//! the hidden icons, as Windows decides: the case opens the hidden icons when it has to.

use std::thread::sleep;
use std::time::{Duration, Instant};

use desktop::real_input::pointer::{Cursor, ESCAPE, click, press_key, right_click};
use desktop::real_input::screen::{
    HIDDEN_ICONS, HiddenIconsClosed, TASKBAR, has_menu, hidden_icons_button_area, owner_at, shows_hidden_icons,
};
use serde_json::Value;

use ui_tests::{Home, TestApp};

use crate::{Case, launch, settled_header};

const SOON: Duration = Duration::from_secs(5);
/// How long the taskbar may take to place a new icon.
const PLACING: Duration = Duration::from_secs(10);
/// How often the icon's place is read while it is waited for.
const POLL: Duration = Duration::from_millis(250);

pub fn cases() -> Vec<Case> {
    vec![("real tray click and menu", tray_click_and_menu)]
}

/// Only the taskbar, never a window of the user's.
fn is_taskbar(_: u32, class: &str) -> bool {
    class == TASKBAR
}

/// Where a tray icon can be: the taskbar, or the flyout with its hidden icons.
fn holds_icons(_: u32, class: &str) -> bool {
    class == TASKBAR || class == HIDDEN_ICONS
}

/// The middle of the icon, if it sits where it can be clicked. Windows gives no place for an icon
/// among the hidden icons while their flyout is closed.
fn icon_point(state: &Value) -> Result<(i32, i32), String> {
    let area = &state["tray_area"];
    let number = |key: &str| area[key].as_i64().and_then(|n| i32::try_from(n).ok());
    let (Some(x), Some(y), Some(width), Some(height)) = (number("x"), number("y"), number("width"), number("height"))
    else {
        return Err("unverified: the system doesn't say where the tray icon is, on the taskbar or among the \
                    hidden icons"
            .to_owned());
    };
    let point = (x + width / 2, y + height / 2);
    match owner_at(point.0, point.1) {
        Some((pid, class)) if holds_icons(pid, &class) => Ok(point),
        other => Err(format!("unverified: the tray icon is covered by something else ({other:?})")),
    }
}

/// Opens the flyout with the hidden icons, as a person does; nothing to do where it is open
/// already or the taskbar has no button for it.
fn open_hidden_icons() -> Result<(), String> {
    if shows_hidden_icons() {
        return Ok(());
    }
    let Some(button) = hidden_icons_button_area() else { return Ok(()) };
    let button = button.map_err(|error| error.to_string())?;
    let middle = (button.left + button.width() / 2, button.top + button.height() / 2);
    click(middle.0, middle.1, &is_taskbar).map_err(|error| error.to_string())
}

/// The icon's middle, read again before every press: the flyout closes when another window takes
/// the focus, and a new icon can take a few seconds to be placed, or be moved among the hidden
/// icons meanwhile. It counts once two readings agree.
fn reach_icon(app: &mut TestApp) -> Result<(i32, i32), String> {
    let deadline = Instant::now() + PLACING;
    let mut last = icon_point(&app.state()?);
    loop {
        if last.is_err() {
            open_hidden_icons()?;
        }
        sleep(POLL);
        let now = icon_point(&app.state()?);
        if now.is_ok() && now == last {
            return now;
        }
        if Instant::now() >= deadline {
            return now.and(Err("unverified: the tray icon kept moving".to_owned()));
        }
        last = now;
    }
}

fn hide(app: &mut TestApp) -> Result<(), String> {
    let button = settled_header(app)?.hide;
    app.click(button.center())?;
    app.wait_for(SOON, |state| state["window"].is_null()).map(drop)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Menu {
    Open,
    Closed,
}

/// Waits until process `pid`'s popup menu is as `wanted`.
fn wait_for_menu(pid: u32, wanted: Menu) -> Result<(), String> {
    let deadline = Instant::now() + SOON;
    while Instant::now() < deadline {
        if has_menu(pid) == (wanted == Menu::Open) {
            return Ok(());
        }
        sleep(Duration::from_millis(50));
    }
    Err(format!("the tray menu wasn't {wanted:?} in time"))
}

fn tray_click_and_menu() -> Result<(), String> {
    let home = Home::new("real-tray")?;
    let mut app = launch(&home, &[("BURNWARDEN_UI_TEST_TRAY", "1".to_owned())])?;
    let pid = app.pid();
    hide(&mut app)?;
    let result = (|| {
        let _cursor = Cursor::keep().map_err(|error| error.to_string())?;
        let _closed = HiddenIconsClosed::after_use();
        let icon = reach_icon(&mut app)?;
        click(icon.0, icon.1, &holds_icons).map_err(|error| error.to_string())?;
        app.wait_for(SOON, |state| !state["window"].is_null())?;
        let icon = reach_icon(&mut app)?;
        right_click(icon.0, icon.1, &holds_icons).map_err(|error| error.to_string())?;
        wait_for_menu(pid, Menu::Open)?;
        press_key(ESCAPE).map_err(|error| error.to_string())?;
        wait_for_menu(pid, Menu::Closed)
    })();
    // The case's own failure is the one to tell.
    result.and(app.quit().map(drop))
}
