/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.200658
+ Revised: 	2026/12/21 17:40:54.167068
*/

//! The updater as a person meets it: the banner, its buttons, refusals, cancel and quit.

mod flows;
mod refusals;
mod rig;

use std::time::Duration;

use ui_tests::TestApp;
use ui_tests::image::Rect;
use ui_tests::layout::ink_columns;
pub use ui_tests::update_bar::{Bar, find_banner, primary_button};

use crate::Case;

pub fn cases() -> Vec<Case> {
    [flows::cases(), refusals::cases()].into_iter().flatten().collect()
}

/// The last ink cluster in the banner: its rightmost control (× or Cancel).
fn last_control(image: &ui_tests::Image, bar: Rect, color: [u8; 3]) -> Result<Rect, String> {
    ink_columns(image, bar, color, 14).pop().ok_or_else(|| "nothing in the banner".to_owned())
}

/// Waits for the app to exit on its own, and returns what it printed meanwhile.
fn wait_for_exit(app: &mut TestApp, timeout: Duration) -> Result<Vec<String>, String> {
    let deadline = std::time::Instant::now() + timeout;
    let mut printed = Vec::new();
    while std::time::Instant::now() < deadline {
        printed.extend(app.remaining_output());
        if let Some(status) = app.exit_status() {
            printed.extend(app.remaining_output());
            if !status.success() {
                return Err(format!("the app ended with {status}"));
            }
            return app.no_errors_logged().map(|()| printed);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("the app didn't exit".to_owned())
}
