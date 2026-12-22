/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 11:11:23.858725
+ Revised: 	2026/12/22 11:11:23.858725
*/

//! A usage promotion on now (the stand-in's holiday 2×): its headline sits in the bottom line in
//! the app's green, between when the figures came and Refresh, and fits the smallest window.

use std::time::Duration;

use serde_json::json;
use ui_tests::layout::Colors;
use ui_tests::{Home, snapshot};

use crate::screens::{MINIMUM, NORMAL};
use crate::{Case, Shared};

/// A case: the theme, the language, the window's size, the baseline's name.
type Variant = (&'static str, &'static str, (u32, u32), &'static str);

pub fn cases() -> Vec<Case> {
    let variants: [Variant; 2] =
        [("light", "english", NORMAL, "promotion-light"), ("dark", "spanish", MINIMUM, "promotion-dark-min-es")];
    variants
        .into_iter()
        .map(|variant| -> Case { (format!("promotion {}", variant.3), Box::new(move |_: &mut Shared| shown(variant))) })
        .collect()
}

fn shown((theme, language, size, name): Variant) -> Result<(), String> {
    let home = Home::new("promotion")?;
    let mut app = home.launch(&[("BURNWARDEN_UI_TEST_PROMOTION", "on".to_owned())])?;
    app.show(json!({"page":"meter","theme":theme,"language":language}), size)?;
    app.wait_for(Duration::from_secs(5), |state| state["promotions"] == 1 && state["meter"]["limits"] == 3)?;
    let colors = Colors::from_state(&app.state()?)?;
    let image = app.capture()?;
    // The bottom line, below the figures: the headline's glyphs are in the success colour there.
    let footer = (image.height - 24)..image.height;
    let green = footer
        .flat_map(|y| (0..image.width).map(move |x| (x, y)))
        .any(|(x, y)| image.pixel(x, y).iter().zip(colors.success).all(|(a, b)| a.abs_diff(b) <= 3));
    if !green {
        snapshot::keep_failed(name, &image)?;
        return Err(format!("no promotion in the bottom line; see target/ui-test-output/{name}-actual.png"));
    }
    snapshot::check(name, &image)?;
    app.quit().map(drop)
}
