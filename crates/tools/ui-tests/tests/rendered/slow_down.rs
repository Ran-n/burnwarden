/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 18:30:16.149272
+ Revised: 	2026/12/15 18:30:16.149272
*/

//! A lone refusal from a service asking to slow down, on an app of its own whose stand-in answers
//! the first read and refuses the next: no warning box (nothing in the danger colour), the figures
//! stay, and the footer says when the next try comes, since Refresh now is greyed out until then.

use std::time::Duration;

use serde_json::{Value, json};
use ui_tests::layout::Colors;
use ui_tests::{Home, snapshot};

use crate::screens::NORMAL;
use crate::{Case, Shared};

const SOON: Duration = Duration::from_secs(5);

pub fn cases() -> Vec<Case> {
    [("light", "english", "slow-down-quiet-light"), ("dark", "spanish", "slow-down-quiet-dark-es")]
        .into_iter()
        .map(|(theme, language, name)| -> Case {
            (
                format!("slow down once quiet {theme} {language}"),
                Box::new(move |_: &mut Shared| refused_once(theme, language, name)),
            )
        })
        .collect()
}

fn refused_once(theme: &str, language: &str, name: &str) -> Result<(), String> {
    let home = Home::new("slow-down")?;
    let mut app = home.launch(&[("CLAUDEMETER_UI_TEST_REFUSE_AFTER", "1".to_owned())])?;
    app.show(json!({"page":"meter","theme":theme,"language":language}), NORMAL)?;
    app.wait_for(SOON, |state| state["meter"]["refreshes"] == 1)?;
    app.send(json!({"cmd":"refresh"}))?;
    let state = app.wait_for(SOON, |state| state["meter"]["refreshes"] == 2)?;
    check_quiet(&state)?;
    let colors = Colors::from_state(&state)?;
    let image = app.capture()?;
    let has_danger = (0..image.height).any(|y| (0..image.width).any(|x| image.pixel(x, y) == colors.danger));
    if has_danger {
        snapshot::keep_failed(name, &image)?;
        return Err(format!("a warning box after a lone refusal; see target/ui-test-output/{name}-actual.png"));
    }
    snapshot::check(name, &image)?;
    app.quit().map(drop)
}

/// The refusal is kept for the back-off, but not shown, and the figures stay.
fn check_quiet(state: &Value) -> Result<(), String> {
    let meter = &state["meter"];
    if meter["problem"] != "RateLimited" {
        return Err(format!("the stand-in's refusal didn't arrive: {}", meter["problem"]));
    }
    if !meter["shown_problem"].is_null() {
        return Err(format!("a lone refusal is shown: {}", meter["shown_problem"]));
    }
    if meter["limits"] == 0 {
        return Err("the figures went with the refusal".to_owned());
    }
    Ok(())
}
