/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.920874
+ Revised: 	2026/12/27 19:02:20.224025
*/

//! The About section's pictures, the Breren logo and the app icon, compared closely with reviewed
//! baselines: a picture shrunk from a far larger bitmap comes out jagged and fails here. Clicked,
//! each plays its animation (the icon's flame and blink, the logo forming) and comes back to rest.

use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::json;
use ui_tests::image::{Image, Rect};
use ui_tests::pixels::blobs;
use ui_tests::snapshot;

use crate::screens::NORMAL;
use crate::{Case, Shared};

/// Logical sizes in About, and where each picture's marker colour sits in its SVG (0..1).
const LOGO_SIZE: f64 = 48.;
const ICON_SIZE: f64 = 40.;
/// The logo's huts cluster around its centre; the icon's eye white is centred at (128, 160) of 256.
const ICON_MARKER: (f64, f64) = (128. / 256., 160. / 256.);
const ICON_EYE: [u8; 3] = [0xff, 0xf1, 0xc2];

/// When a moving frame is captured after the click, and when the animation has surely ended: the
/// icon plays 3 s (its first blink at 0.9 s), the logo 4.3 s (no rampart before 1.4 s).
const ICON_TIMES: (Duration, Duration) = (Duration::from_millis(900), Duration::from_millis(3600));
const LOGO_TIMES: (Duration, Duration) = (Duration::from_millis(1000), Duration::from_millis(4900));
/// How much later than those times a busy computer may be.
const LATE: Duration = Duration::from_secs(5);
/// A channel this close counts as unchanged.
const SAME: u8 = 8;

pub fn cases() -> Vec<Case> {
    let still: Case = ("about animations off".to_owned(), Box::new(|_: &mut Shared| nothing_plays_without_motion()));
    [("light", [0x6b, 0x44, 0x23]), ("dark", [0xc9, 0x94, 0x4f])]
        .into_iter()
        .flat_map(|(theme, hut)| -> [Case; 2] {
            [
                (
                    format!("about pictures {theme}"),
                    Box::new(move |shared: &mut Shared| about_pictures(shared, theme, hut)),
                ),
                (
                    format!("about animations {theme}"),
                    Box::new(move |shared: &mut Shared| animations(shared, theme, hut)),
                ),
            ]
        })
        .chain([still])
        .collect()
}

/// Clicking the icon, then the logo: each moves, then rests exactly as it was.
fn animations(shared: &mut Shared, theme: &str, hut: [u8; 3]) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"settings","settings_tab":"about","theme":theme,"language":"english"}), NORMAL)?;
    let scale = app.state()?["window"]["scale"].as_f64().unwrap_or(1.);
    let result = (|| {
        let image = app.capture()?;
        let logo =
            square_around(marker_center(&image, hut, 2, "the Breren logo's huts")?, (0.5, 0.5), LOGO_SIZE * scale);
        let icon =
            square_around(marker_center(&image, ICON_EYE, 6, "the app icon's eye")?, ICON_MARKER, ICON_SIZE * scale);
        for (what, area, (moving_at, rest_at)) in
            [("the app icon", icon, ICON_TIMES), ("the Breren logo", logo, LOGO_TIMES)]
        {
            let still = image.crop(area);
            app.click(area.center())?;
            sleep(moving_at);
            wait_until(|| Ok(changed(&still, &app.capture()?.crop(area)) >= area.area() / 20))
                .map_err(|error| format!("{what} didn't move when clicked: {error}"))?;
            sleep(rest_at - moving_at);
            wait_until(|| Ok(changed(&still, &app.capture()?.crop(area)) == 0))
                .map_err(|error| format!("{what} didn't come back to rest: {error}"))?;
        }
        Ok(())
    })();
    app.show(json!({"page":"meter","settings_tab":"general"}), NORMAL)?;
    result
}

/// Looks until `is_so`, for [`LATE`] at most: on a busy computer an animation starts late, and one
/// still playing would spoil the cases after it.
fn wait_until(mut is_so: impl FnMut() -> Result<bool, String>) -> Result<(), String> {
    let deadline = Instant::now() + LATE;
    while !is_so()? {
        if Instant::now() > deadline {
            return Err(format!("not within {} s", LATE.as_secs()));
        }
        sleep(Duration::from_millis(50));
    }
    Ok(())
}

/// With animations off (Windows' setting, stood in for by `BURNWARDEN_UI_TEST_MOTION=off`), a click
/// on either picture plays nothing.
fn nothing_plays_without_motion() -> Result<(), String> {
    let home = ui_tests::Home::new("about-still")?;
    let mut app = home.launch(&[("BURNWARDEN_UI_TEST_MOTION", "off".to_owned())])?;
    app.show(json!({"page":"settings","settings_tab":"about","theme":"light","language":"english"}), NORMAL)?;
    let scale = app.state()?["window"]["scale"].as_f64().unwrap_or(1.);
    let image = app.capture()?;
    let logo = square_around(
        marker_center(&image, [0x6b, 0x44, 0x23], 2, "the Breren logo's huts")?,
        (0.5, 0.5),
        LOGO_SIZE * scale,
    );
    let icon = square_around(marker_center(&image, ICON_EYE, 6, "the app icon's eye")?, ICON_MARKER, ICON_SIZE * scale);
    for (what, area, (moving_at, _)) in [("the app icon", icon, ICON_TIMES), ("the Breren logo", logo, LOGO_TIMES)] {
        let asked = app.state()?["pictures_asked_to_play"].as_u64().unwrap_or_default();
        app.click(area.center())?;
        sleep(moving_at);
        let moved = changed(&image.crop(area), &app.capture()?.crop(area));
        if moved > 0 {
            return Err(format!("{what} moved with animations off: {moved} pixels differ"));
        }
        // The click must have reached the picture, or staying still would prove nothing.
        if app.state()?["pictures_asked_to_play"].as_u64().unwrap_or_default() != asked + 1 {
            return Err(format!("the click on {what} didn't reach it"));
        }
    }
    app.quit().map(drop)
}

/// How many pixels differ between two captures of the same area.
fn changed(a: &Image, b: &Image) -> u32 {
    let mut count = 0;
    for y in 0..a.height.min(b.height) {
        for x in 0..a.width.min(b.width) {
            if a.pixel(x, y).iter().zip(b.pixel(x, y)).any(|(p, q)| p.abs_diff(q) > SAME) {
                count += 1;
            }
        }
    }
    count
}

fn about_pictures(shared: &mut Shared, theme: &str, hut: [u8; 3]) -> Result<(), String> {
    let app = shared.app();
    app.show(json!({"page":"settings","settings_tab":"about","theme":theme,"language":"english"}), NORMAL)?;
    let scale = app.state()?["window"]["scale"].as_f64().unwrap_or(1.);
    let image = app.capture()?;
    let result = (|| {
        let logo =
            square_around(marker_center(&image, hut, 2, "the Breren logo's huts")?, (0.5, 0.5), LOGO_SIZE * scale);
        let icon =
            square_around(marker_center(&image, ICON_EYE, 6, "the app icon's eye")?, ICON_MARKER, ICON_SIZE * scale);
        snapshot::check(&format!("about-logo-{theme}"), &image.crop(logo))?;
        snapshot::check(&format!("about-icon-{theme}"), &image.crop(icon))
    })();
    app.show(json!({"page":"meter","settings_tab":"general"}), NORMAL)?;
    result.map_err(|error| match snapshot::keep_failed(&format!("about-{theme}"), &image) {
        Ok(()) => format!("{error}; whole window in target/ui-test-output/about-{theme}-actual.png"),
        Err(keeping) => format!("{error}; keeping the capture failed too: {keeping}"),
    })
}

/// The middle of every blob of `color` together (the logo's huts are six small circles).
fn marker_center(image: &Image, color: [u8; 3], tolerance: u8, what: &str) -> Result<(f64, f64), String> {
    let found = blobs(image, color, tolerance, 4);
    if found.is_empty() {
        return Err(format!("{what} aren't on screen"));
    }
    let left = found.iter().map(|rect| rect.x).min().unwrap_or(0);
    let top = found.iter().map(|rect| rect.y).min().unwrap_or(0);
    let right = found.iter().map(|rect| rect.x + rect.width).max().unwrap_or(0);
    let bottom = found.iter().map(|rect| rect.y + rect.height).max().unwrap_or(0);
    Ok((f64::from(left + right) / 2., f64::from(top + bottom) / 2.))
}

/// The picture's square, two pixels larger on every side, given where its marker landed.
fn square_around(marker: (f64, f64), at: (f64, f64), side: f64) -> Rect {
    let (x, y) = (marker.0 - at.0 * side - 2., marker.1 - at.1 * side - 2.);
    let side = (side + 4.).round() as u32;
    Rect { x: x.round().max(0.) as u32, y: y.round().max(0.) as u32, width: side, height: side }
}
