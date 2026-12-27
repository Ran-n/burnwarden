/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.544522
+ Revised: 	2026/12/27 20:21:32.630646
*/

//! The app's look: its own light and dark palettes (`assets/theme/burnwarden.json`, drawn from
//! slate, with green and gold for the gauges) over the kit's defaults, which fill any colour left out.

use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::theme::{Theme, ThemeMode as KitThemeMode, ThemeSet};
use gpui_kit::{App, Hsla, Window, rgb};
use settings::ThemeMode;

const PALETTE: &str = include_str!("../../../../assets/theme/burnwarden.json");

/// The light scheme's gold and green for text on the window's own background (#eef2f6): the
/// palette's (#a66915 and #1a8666, also the gauges' fills, and text on the white panels) reach only
/// 4.0:1 there.
const LIGHT_GOLD_TEXT: u32 = 0x96600f;
const LIGHT_GREEN_TEXT: u32 = 0x177a5d;

/// Gold text on the window's background (the plan's multiple, a promotion's line): the palette's
/// gold in dark, a deeper one in light.
pub fn gold_text(cx: &App) -> Hsla {
    let theme = cx.theme();
    if theme.is_dark() { theme.warning } else { rgb(LIGHT_GOLD_TEXT).into() }
}

/// Green on the window's background (the plan's name, a used reset's *Used*, the pin): the
/// palette's green in dark, a deeper one in light.
pub fn green_text(cx: &App) -> Hsla {
    let theme = cx.theme();
    if theme.is_dark() { theme.success } else { rgb(LIGHT_GREEN_TEXT).into() }
}

/// Applies the chosen theme; `System` follows the window's appearance.
pub fn apply_theme(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    install_palette(cx);
    match mode {
        ThemeMode::System => Theme::sync_system_appearance(window, cx),
        ThemeMode::Light => Theme::change(KitThemeMode::Light, window, cx),
        ThemeMode::Dark => Theme::change(KitThemeMode::Dark, window, cx),
    }
}

/// Makes the app's palettes the ones the kit loads for light and dark; once is enough.
fn install_palette(cx: &mut App) {
    let theme = Theme::global_mut(cx);
    if theme.light_theme.name.starts_with("burnwarden") {
        return;
    }
    let set = match palette() {
        Ok(set) => set,
        Err(error) => {
            tracing::error!(target: "burnwarden::theme", %error, "palette unreadable, using the kit's colours");
            return;
        }
    };
    for config in set.themes {
        if config.mode.is_dark() {
            theme.dark_theme = Rc::new(config);
        } else {
            theme.light_theme = Rc::new(config);
        }
    }
}

fn palette() -> Result<ThemeSet, serde_json::Error> {
    serde_json::from_str(PALETTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A colour of the light palette, as the JSON writes it.
    fn light(key: &str) -> (f64, f64, f64) {
        let palette: serde_json::Value = serde_json::from_str(PALETTE).unwrap();
        let hex = palette["themes"][0]["colors"][key].as_str().unwrap().trim_start_matches('#').to_owned();
        let channel = |range: std::ops::Range<usize>| f64::from(u8::from_str_radix(&hex[range], 16).unwrap()) / 255.;
        (channel(0..2), channel(2..4), channel(4..6))
    }

    /// WCAG 2.x contrast ratio of two sRGB colours.
    fn contrast(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let luminance = |(r, g, b): (f64, f64, f64)| {
            let linear = |c: f64| if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
            0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        };
        let (lighter, darker) = (luminance(a).max(luminance(b)), luminance(a).min(luminance(b)));
        (lighter + 0.05) / (darker + 0.05)
    }

    const WHITE: (f64, f64, f64) = (1., 1., 1.);

    #[test]
    fn white_text_on_the_light_danger_reaches_text_contrast() {
        assert!(contrast(WHITE, light("danger.background")) >= 4.5);
    }

    #[test]
    fn danger_text_on_the_light_page_reaches_text_contrast() {
        assert!(contrast(light("danger.background"), light("background")) >= 4.5);
    }

    #[test]
    fn the_light_warning_fill_reaches_non_text_contrast_on_the_track() {
        assert!(contrast(light("warning.background"), light("muted.background")) >= 3.);
    }

    /// A colour of the dark palette, as the JSON writes it.
    fn dark(key: &str) -> (f64, f64, f64) {
        let palette: serde_json::Value = serde_json::from_str(PALETTE).unwrap();
        channels(palette["themes"][1]["colors"][key].as_str().unwrap())
    }

    fn channels(hex: &str) -> (f64, f64, f64) {
        let hex = hex.trim_start_matches('#');
        let channel = |range: std::ops::Range<usize>| f64::from(u8::from_str_radix(&hex[range], 16).unwrap()) / 255.;
        (channel(0..2), channel(2..4), channel(4..6))
    }

    #[test]
    fn gold_and_green_text_reach_text_contrast_on_the_window_in_both_schemes() {
        // The plan, a promotion's line and *Used* sit on the window; *Runs out in* on a panel.
        for colour in [LIGHT_GOLD_TEXT, LIGHT_GREEN_TEXT] {
            assert!(contrast(channels(&format!("{colour:06x}")), light("background")) >= 4.5, "{colour:06x}");
        }
        assert!(contrast(light("warning.background"), WHITE) >= 4.5);
        for key in ["warning.background", "success.background"] {
            assert!(contrast(dark(key), dark("background")) >= 4.5, "{key}");
        }
    }

    #[test]
    fn a_switch_that_is_off_reaches_non_text_contrast_in_both_schemes() {
        for (scheme, key) in [(light as fn(&str) -> _, "light"), (dark, "dark")] {
            assert!(contrast(scheme("switch.background"), scheme("background")) >= 3., "{key}");
        }
    }

    #[test]
    fn the_light_success_fill_reaches_non_text_contrast_on_the_track() {
        assert!(contrast(light("success.background"), light("muted.background")) >= 3.);
    }

    #[test]
    fn the_light_success_text_reaches_text_contrast_on_a_panel() {
        assert!(contrast(light("success.background"), WHITE) >= 4.5);
    }

    #[test]
    fn the_palette_has_a_light_and_a_dark_theme() {
        let set = palette().unwrap();
        let modes: Vec<bool> = set.themes.iter().map(|theme| theme.mode.is_dark()).collect();
        assert_eq!(modes, [false, true]);
        assert!(set.themes.iter().all(|theme| theme.name.starts_with("burnwarden")));
    }
}
