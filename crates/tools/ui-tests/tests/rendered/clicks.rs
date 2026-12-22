/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.991166
+ Revised: 	2026/12/22 23:55:15.070886
*/

//! Real clicks (posted to the window) change what the app shows and remembers.

use std::time::Duration;

use serde_json::json;
use ui_tests::image::Rect;
use ui_tests::layout::{Colors, header_parts, ink_columns, ink_rows};
use ui_tests::snapshot;

use crate::screens::{MINIMUM, NORMAL};
use crate::{Case, Shared};

const SOON: Duration = Duration::from_secs(5);

pub fn cases() -> Vec<Case> {
    vec![
        ("click pages".to_owned(), Box::new(click_pages)),
        ("click settings tabs".to_owned(), Box::new(click_settings_tabs)),
        ("click refresh".to_owned(), Box::new(click_refresh)),
        ("click keep on top".to_owned(), Box::new(click_keep_on_top)),
        ("reset offer".to_owned(), Box::new(|_: &mut Shared| reset_offer(LIGHT))),
        ("reset offer spanish".to_owned(), Box::new(|_: &mut Shared| reset_offer(DARK_SPANISH))),
    ]
}

/// The bounding box of the pixels within `tolerance` of `color`, within the rows of `band` when
/// given; `None` when there are too few to be a button or its label.
fn filled(image: &ui_tests::Image, color: [u8; 3], band: Option<Rect>, tolerance: u8) -> Option<Rect> {
    let rows = band.map_or(0..image.height, |band| band.y..band.y + band.height);
    let hits: Vec<(u32, u32)> = rows
        .flat_map(|y| (0..image.width).map(move |x| (x, y)))
        .filter(|&(x, y)| image.pixel(x, y).iter().zip(color).all(|(a, b)| a.abs_diff(b) <= tolerance))
        .collect();
    if hits.len() < 20 {
        return None;
    }
    let (left, right) = (hits.iter().map(|hit| hit.0).min()?, hits.iter().map(|hit| hit.0).max()?);
    let (top, bottom) = (hits.iter().map(|hit| hit.1).min()?, hits.iter().map(|hit| hit.1).max()?);
    Some(Rect { x: left, y: top, width: right - left + 1, height: bottom - top + 1 })
}

/// A reset case: the theme, the language, the window's size, and its screenshot's name.
struct ResetCase {
    theme: &'static str,
    language: &'static str,
    size: (u32, u32),
    name: &'static str,
}

const LIGHT: ResetCase = ResetCase { theme: "light", language: "english", size: NORMAL, name: "reset-light" };
const DARK_SPANISH: ResetCase =
    ResetCase { theme: "dark", language: "spanish", size: MINIMUM, name: "reset-dark-min-es" };

/// On the Usage tab of a used-up session, the free reset is offered with its button. Not clicked:
/// it opens claude.ai in the user's own browser. An app of its own, since its session is used up.
fn reset_offer(case: ResetCase) -> Result<(), String> {
    let ResetCase { theme, language, size, name } = case;
    let home = ui_tests::Home::new(name)?;
    let mut app = home.launch(&[("BURNWARDEN_UI_TEST_USED_UP", "session".to_owned())])?;
    app.show(json!({"page":"meter","theme":theme,"language":language}), size)?;
    app.wait_for(SOON, |state| state["reset"]["offered"].is_string() && state["meter"]["limits"] == 3)?;
    let colors = Colors::from_state(&app.state()?)?;
    // The button is the only patch of the primary colour in the window's lower half (the plan's
    // name above may share it).
    let image = app.capture()?;
    let lower = Rect { x: 0, y: image.height / 2, width: image.width, height: image.height / 2 };
    filled(&image, colors.primary, Some(lower), 0).ok_or("no button for the free reset")?;
    snapshot::check(name, &image)?;
    app.quit().map(drop)
}

/// The header's pin turns keep-on-top on and off; the setting is saved and the pin shows its state
/// (green while on).
fn click_keep_on_top(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"meter","theme":"light","language":"english","meter":{"always_on_top":false}}), NORMAL)?;
    let result = (|| {
        let colors = Colors::from_state(&app.state()?)?;
        let pin = header_parts(&app.capture()?, &colors)?.pin;
        app.click(pin.center())?;
        app.wait_for(SOON, |state| state["settings"]["meter"]["always_on_top"] == true)?;
        let on = app.capture()?.crop(pin);
        // On, the pin is drawn in the green for the window (deeper in light, for contrast).
        let green = (0..on.height).any(|y| {
            (0..on.width).any(|x| on.pixel(x, y).iter().zip(colors.green_text).all(|(a, b)| a.abs_diff(b) <= 3))
        });
        if !green {
            return Err("the pin isn't green while on".to_owned());
        }
        app.click(pin.center())?;
        app.wait_for(SOON, |state| state["settings"]["meter"]["always_on_top"] == false)?;
        // Both captures follow a click on the pin, so any hover look is the same in each: only the
        // selected state can tell them apart.
        let off = app.capture()?.crop(pin);
        if on.rgba == off.rgba {
            return Err("the pin looks the same turned on as off".to_owned());
        }
        Ok(())
    })();
    app.show(json!({"page":"meter","meter":{"always_on_top":false}}), NORMAL)?;
    result
}

/// Each header tab opens its page, the gear opens Settings, and the arrow there goes back to the
/// tab it was opened from; the choice is saved.
fn click_pages(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"meter","theme":"light","language":"english"}), NORMAL)?;
    let result = (|| {
        let colors = Colors::from_state(&app.state()?)?;
        let parts = header_parts(&app.capture()?, &colors)?;
        let (tabs, settings) = (&parts.tabs, parts.settings);
        for (control, page) in
            [(tabs[1], "credits"), (tabs[2], "resets"), (tabs[3], "activity"), (settings, "settings")]
        {
            app.click(control.center())?;
            app.wait_for(SOON, |state| state["settings"]["page"] == page)?;
        }
        let back = settings_bar(app)?[0];
        app.click(back.center())?;
        app.wait_for(SOON, |state| state["settings"]["page"] == "activity").map(drop)
    })();
    app.show(json!({"page":"meter"}), NORMAL)?;
    result
}

/// The tabs of Settings, in the header, open their part, and the arrow on About's open licence goes
/// back to About; the choice is saved.
fn click_settings_tabs(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"settings","settings_tab":"licence","theme":"light","language":"english"}), NORMAL)?;
    let result = (|| {
        let tabs = settings_bar(app)?;
        for (index, tab) in [(0, "about"), (2, "updates"), (1, "general"), (3, "about")] {
            app.click(tabs[index].center())?;
            app.wait_for(SOON, |state| state["settings"]["settings_tab"] == tab)?;
        }
        Ok(())
    })();
    app.show(json!({"page":"meter","settings_tab":"general"}), NORMAL)?;
    result
}

/// The arrow back and the three tabs of Settings.
fn settings_bar(app: &mut ui_tests::TestApp) -> Result<Vec<Rect>, String> {
    let colors = Colors::from_state(&app.state()?)?;
    let tabs = header_parts(&app.capture()?, &colors)?.tabs;
    if tabs.len() == 4 { Ok(tabs) } else { Err(format!("{} controls in Settings' bar, not 4", tabs.len())) }
}

/// Refresh, at the right end of the meter's last line, asks for usage again.
fn click_refresh(shared: &mut Shared) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"meter","theme":"light","language":"english"}), NORMAL)?;
    let state = app.state()?;
    let before = state["meter"]["refreshes"].clone();
    let colors = Colors::from_state(&state)?;
    let image = app.capture()?;
    let content = Rect { x: 0, y: 60, width: image.width, height: image.height - 60 };
    let last_line = ink_rows(&image, content, colors.background, 4).pop().ok_or("an empty meter")?;
    let button = ink_columns(&image, last_line, colors.background, 10).pop().ok_or("no Refresh button")?;
    app.click(button.center())?;
    app.wait_for(SOON, |state| state["meter"]["refreshes"] != before).map(drop)
}
