/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 13:46:42.905139
+ Revised: 	2026/12/27 21:59:20.781828
*/

//! The language picker in Settings › General: its list drawn, a pick kept, and each way to close it.

use std::time::Duration;

use serde_json::json;
use ui_tests::image::Rect;
use ui_tests::layout::{Colors, ink_columns, ink_rows};
use ui_tests::{Image, TestApp, snapshot};

use crate::screens::{MINIMUM, NORMAL};
use crate::{Case, Shared};

const SOON: Duration = Duration::from_secs(5);
/// The languages in the order of the list: the code the app says it shows, and the saved name.
const LANGUAGES: [(&str, &str); 3] = [("gl", "galician"), ("en", "english"), ("es", "spanish")];

pub fn cases() -> Vec<Case> {
    vec![
        ("language list".to_owned(), Box::new(|shared: &mut Shared| draw_list(shared.app()))),
        ("language pick".to_owned(), Box::new(|shared: &mut Shared| pick_each(shared.app()))),
        ("language list closes".to_owned(), Box::new(|shared: &mut Shared| close_without_a_pick(shared.app()))),
    ]
}

/// The open list in light and dark, and where there is least room for it.
fn draw_list(app: &mut TestApp) -> Result<(), String> {
    for (theme, language, size, name) in [
        ("light", "english", NORMAL, "language-list-light"),
        ("dark", "galician", NORMAL, "language-list-dark-gl"),
        ("light", "spanish", MINIMUM, "language-list-light-min-es"),
    ] {
        open_general(app, json!({"theme":theme,"language":language}), size)?;
        open_list(app)?;
        snapshot::check(name, &app.capture()?)?;
        close(app)?;
    }
    back_to_usage(app)
}

/// Each language, pressed in the list, changes the app at once, is saved and closes the list.
fn pick_each(app: &mut TestApp) -> Result<(), String> {
    open_general(app, json!({"theme":"light","language":"english"}), NORMAL)?;
    for (index, (code, saved)) in LANGUAGES.into_iter().enumerate() {
        let list = open_list(app)?;
        let row = list.height / LANGUAGES.len() as u32;
        let (x, _) = list.center();
        app.click((x, (list.y + row * index as u32 + row / 2) as i32))?;
        app.wait_for(SOON, |state| state["language"] == code && state["settings"]["language"] == saved)?;
        app.settle()?;
        let after_pick = app.capture()?;
        open_list(app)?;
        let list_after_pick = app.capture()?;
        // Shown anew, nothing is open: the same picture means the pick closed the list.
        open_general(app, json!({}), NORMAL)?;
        if changed(&after_pick, &app.capture()?).is_some() {
            return Err(format!("the list didn't close after {saved}"));
        }
        // Opened again on the same page, the list marks the language just picked.
        open_list(app)?;
        if changed(&list_after_pick, &app.capture()?).is_some() {
            return Err(format!("the list opened after picking {saved} isn't the one for {saved}"));
        }
        close(app)?;
    }
    back_to_usage(app)
}

/// Escape and a press elsewhere close the list and change nothing.
fn close_without_a_pick(app: &mut TestApp) -> Result<(), String> {
    open_general(app, json!({"theme":"light","language":"english"}), NORMAL)?;
    let closed = app.capture()?;
    open_list(app)?;
    app.press_escape()?;
    closes_to(app, &closed, "Escape")?;
    open_list(app)?;
    close(app)?;
    closes_to(app, &closed, "a press elsewhere")?;
    if app.state()?["language"] != "en" {
        return Err("closing the list changed the language".to_owned());
    }
    back_to_usage(app)
}

fn closes_to(app: &mut TestApp, closed: &Image, by: &str) -> Result<(), String> {
    app.settle()?;
    match changed(closed, &app.capture()?) {
        None => Ok(()),
        Some(left) => Err(format!("{by} left something open at {left:?}")),
    }
}

/// Opens Settings › General away from any tab, so nothing of an earlier list is left.
fn open_general(app: &mut TestApp, look: serde_json::Value, size: (u32, u32)) -> Result<(), String> {
    app.show(json!({"page":"meter"}), size)?;
    app.show(look, size)?;
    app.show(json!({"page":"settings","settings_tab":"general"}), size)
}

fn back_to_usage(app: &mut TestApp) -> Result<(), String> {
    app.show(json!({"page":"meter","settings_tab":"general","theme":"light","language":"english"}), NORMAL)
}

/// Presses the empty bottom-left corner of the page.
fn close(app: &mut TestApp) -> Result<(), String> {
    let image = app.capture()?;
    app.click((3, image.height as i32 - 3))?;
    app.settle()
}

/// Presses the picker, the last thing on the page's third line, and returns where its list is.
fn open_list(app: &mut TestApp) -> Result<Rect, String> {
    let colors = Colors::from_state(&app.state()?)?;
    let before = app.capture()?;
    let top = ui_tests::layout::header(&before, &colors)?.height + 2;
    let page = Rect { x: 0, y: top, width: before.width, height: before.height - top };
    let rows = ink_rows(&before, page, colors.background, 1);
    let line = *rows.get(2).ok_or("no language line")?;
    let picker = ink_columns(&before, line, colors.background, 12).pop().ok_or("no language picker")?;
    app.click(picker.center())?;
    // Below the picker: pressing it also changes how the picker itself looks.
    let below = line.y + line.height;
    let under = |image: &Image| image.crop(Rect { x: 0, y: below, width: image.width, height: image.height - below });
    // A busy computer may take a moment to draw it: a window still as before hasn't settled, but not begun.
    let deadline = std::time::Instant::now() + SOON;
    while changed(&under(&before), &under(&app.capture()?)).is_none() {
        if std::time::Instant::now() > deadline {
            return Err("the list didn't open".to_owned());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    app.settle()?;
    let list = changed(&under(&before), &under(&app.capture()?)).ok_or("the list closed by itself")?;
    Ok(Rect { y: list.y + below, ..list })
}

/// The box around every pixel that differs clearly between two captures of one size.
fn changed(before: &Image, after: &Image) -> Option<Rect> {
    let differs = |x, y| before.pixel(x, y).iter().zip(after.pixel(x, y)).any(|(a, b)| a.abs_diff(b) > 16);
    let hits: Vec<(u32, u32)> = (0..before.height.min(after.height))
        .flat_map(|y| (0..before.width.min(after.width)).map(move |x| (x, y)))
        .filter(|&(x, y)| differs(x, y))
        .collect();
    let (left, right) = (hits.iter().map(|hit| hit.0).min()?, hits.iter().map(|hit| hit.0).max()?);
    let (top, bottom) = (hits.iter().map(|hit| hit.1).min()?, hits.iter().map(|hit| hit.1).max()?);
    Some(Rect { x: left, y: top, width: right - left + 1, height: bottom - top + 1 })
}
