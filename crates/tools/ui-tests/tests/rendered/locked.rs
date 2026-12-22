/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 01:00:20.355247
+ Revised: 	2026/12/22 18:25:10.739668
*/

//! A plan limit used up, on an app of its own whose stand-in says so: the countdown takes the
//! gauges' place. The test clock stands still, so the capture is steady; the countdown's ticking
//! is covered by the unit tests of its format (`ui::format_live`).

use std::time::Duration;

use serde_json::json;
use ui_tests::{Home, snapshot};

use crate::screens::{MINIMUM, NORMAL};
use crate::{Case, Shared};

/// A case: the limit used up, the theme, the language, the window's size, the baseline's name.
type Variant = (&'static str, &'static str, &'static str, (u32, u32), &'static str);

pub fn cases() -> Vec<Case> {
    let variants: [Variant; 5] = [
        ("session", "light", "english", NORMAL, "locked-session-light"),
        ("weekly", "dark", "english", NORMAL, "locked-week-dark"),
        ("weekly", "light", "spanish", MINIMUM, "locked-week-light-min-es"),
        ("session", "dark", "spanish", MINIMUM, "locked-session-dark-min-es"),
        ("session-on-credits", "light", "spanish", MINIMUM, "locked-on-credits-light-min-es"),
    ];
    variants
        .into_iter()
        .map(|variant| -> Case {
            (format!("locked out {}", variant.4), Box::new(move |_: &mut Shared| locked_out(variant)))
        })
        .collect()
}

fn locked_out((limit, theme, language, size, name): Variant) -> Result<(), String> {
    let home = Home::new("locked")?;
    let mut app = home.launch(&[("BURNWARDEN_UI_TEST_USED_UP", limit.to_owned())])?;
    app.show(json!({"page":"meter","theme":theme,"language":language}), size)?;
    app.wait_for(Duration::from_secs(5), |state| state["meter"]["limits"] == 3)?;
    snapshot::check(name, &app.capture()?)?;
    app.quit().map(drop)
}
