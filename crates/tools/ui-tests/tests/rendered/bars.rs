/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 01:00:19.935362
+ Revised: 	2026/12/20 01:09:49.407168
*/

//! A bar at the top makes the window taller by its own height and gives it back when it goes, on
//! an app of its own whose stand-in finds Claude Code signed out from the second read on.

use std::time::Duration;

use serde_json::{Value, json};
use ui_tests::layout::{Colors, banner};
use ui_tests::{Home, snapshot};

use crate::screens::NORMAL;
use crate::{Case, Shared};

const SOON: Duration = Duration::from_secs(5);

pub fn cases() -> Vec<Case> {
    [("light", "english", "problem-bar-light"), ("dark", "spanish", "problem-bar-dark-es")]
        .into_iter()
        .map(|(theme, language, name)| -> Case {
            (
                format!("problem bar grows the window {theme} {language}"),
                Box::new(move |_: &mut Shared| grows(theme, language, name)),
            )
        })
        .collect()
}

fn grows(theme: &str, language: &str, name: &str) -> Result<(), String> {
    let home = Home::new("bars")?;
    let mut app = home.launch(&[("BURNWARDEN_UI_TEST_SIGN_OUT_AFTER", "1".to_owned())])?;
    app.show(json!({"page":"meter","theme":theme,"language":language}), NORMAL)?;
    let own = height(&app.wait_for(SOON, |state| state["meter"]["refreshes"] == 1)?);
    app.send(json!({"cmd":"refresh"}))?;
    let state = app.wait_for(SOON, |state| height(state) > own)?;
    let image = app.capture()?;
    let colors = Colors::from_state(&state)?;
    let bar = banner(&image, &colors, colors.danger).ok_or("no bar in the danger colour under the header")?;
    let scale = state["window"]["scale"].as_f64().unwrap_or(1.);
    let added = (height(&state) - own) * scale;
    if (added - f64::from(bar.height)).abs() > 1.5 {
        return Err(format!("a bar {} pixels tall made the window {added} taller", bar.height));
    }
    snapshot::check(name, &image)?;
    // Settings doesn't show the figures' problem: the bar goes, and its height with it.
    app.send(json!({"cmd":"show","settings":{"page":"settings"}}))?;
    app.wait_for(SOON, |state| height(state) == own)?;
    // The size remembered is the window's own, whatever the bars added.
    app.send(json!({"cmd":"show","settings":{"page":"meter"}}))?;
    let state = app.wait_for(SOON, |state| height(state) > own && !state["settings"]["window"].is_null())?;
    let saved = state["settings"]["window"]["height"].as_f64().unwrap_or(0.);
    if (saved - own).abs() > 1.5 {
        return Err(format!("the height saved is {saved}, not the window's own {own}"));
    }
    app.quit().map(drop)
}

fn height(state: &Value) -> f64 {
    state["window"]["height"].as_f64().unwrap_or(0.)
}
