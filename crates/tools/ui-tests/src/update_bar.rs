/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:52.566455
+ Revised: 	2026/12/21 17:40:52.566455
*/

//! The update banner as the tests find it on screen: the bar of an offer or of a problem, and its
//! primary button.

use crate::TestApp;
use crate::image::{Image, Rect};
use crate::layout::{Colors, banner};
use crate::pixels::blobs;

/// Which banner a test expects: the accent bar of an offer or a download, or the danger bar of a problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bar {
    Offer,
    Problem,
}

/// The banner of kind `bar`, and its colours.
pub fn find_banner(app: &mut TestApp, bar: Bar) -> Result<(Image, Colors, Rect), String> {
    let state = app.state()?;
    let colors = Colors::from_state(&state)?;
    let image = app.capture()?;
    let color = match bar {
        Bar::Offer => colors.accent,
        Bar::Problem => colors.danger,
    };
    let Some(bar) = banner(&image, &colors, color) else {
        let saved =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/ui-test-output/no-banner.png");
        image.save(&saved)?;
        return Err(format!("no banner; the screen is in {}", saved.display()));
    };
    Ok((image, colors, bar))
}

/// The banner's primary button (Update and restart).
pub fn primary_button(image: &Image, colors: &Colors, bar: Rect) -> Result<Rect, String> {
    blobs(image, colors.primary, 2, 600)
        .into_iter()
        .find(|rect| rect.y >= bar.y && rect.y + rect.height <= bar.y + bar.height + 1)
        .ok_or_else(|| "no primary button in the banner".to_owned())
}
