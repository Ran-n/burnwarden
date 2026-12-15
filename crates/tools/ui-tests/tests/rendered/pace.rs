/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 09:01:22.750845
+ Revised: 	2026/12/15 09:38:17.794384
*/

//! A limit whose pace runs out before it resets, on an app of its own whose clock is set early in
//! the session: its gauge's faint arc turns amber to the end, with "Runs out in …" under it in the
//! warning colour (its pixels are what the case looks for; the baseline holds the arc).

use serde_json::json;
use ui_tests::layout::Colors;
use ui_tests::{Home, snapshot};

use crate::screens::NORMAL;
use crate::{Case, Shared};

/// An hour into the stand-in's session (it resets at 17:00): 24.7 % so far is on course for 123 %.
const EARLY_IN_THE_SESSION: &str = "2026-12-09T13:00:00Z";

pub fn cases() -> Vec<Case> {
    [("light", "english", "pace-runs-out-light"), ("dark", "spanish", "pace-runs-out-dark-es")]
        .into_iter()
        .map(|(theme, language, name)| -> Case {
            (
                format!("pace runs out {theme} {language}"),
                Box::new(move |_: &mut Shared| runs_out(theme, language, name)),
            )
        })
        .collect()
}

fn runs_out(theme: &str, language: &str, name: &str) -> Result<(), String> {
    let home = Home::new("pace")?;
    let mut app = home.launch(&[("CLAUDEMETER_UI_TEST_NOW", EARLY_IN_THE_SESSION.to_owned())])?;
    app.show(json!({"page":"meter","theme":theme,"language":language}), NORMAL)?;
    let colors = Colors::from_state(&app.state()?)?;
    let image = app.capture()?;
    // The "Runs out in" line is written in the warning colour; its glyphs' cores are exact.
    let has_warning = (0..image.height).any(|y| (0..image.width).any(|x| close(image.pixel(x, y), colors.warning, 3)));
    if !has_warning {
        snapshot::keep_failed(name, &image)?;
        return Err(format!("nothing in the warning colour; see target/ui-test-output/{name}-actual.png"));
    }
    snapshot::check(name, &image)?;
    app.quit().map(drop)
}

fn close(pixel: [u8; 3], color: [u8; 3], tolerance: u8) -> bool {
    pixel.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= tolerance)
}
