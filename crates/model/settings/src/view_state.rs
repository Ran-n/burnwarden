/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.045424
+ Revised: 	2026/12/22 11:55:27.513947
*/

//! Where the user left the window, so the app reopens the same way.

use serde::{Deserialize, Serialize};

/// The window's tabs. `meter` and `settings` keep the names older versions saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    /// The limits.
    #[default]
    Meter,
    /// Extra-usage credits and the linked API organisation.
    Credits,
    /// The limit resets the plan grants.
    Resets,
    /// Where the week's usage went.
    Activity,
    Settings,
}

impl Page {
    /// Whether the tab shows usage figures (and the refresh line under them).
    pub fn shows_usage(self) -> bool {
        self != Page::Settings
    }
}

/// The tabs inside Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingsTab {
    /// Refresh, theme, language, on top, the breakdown, and the tray and logon. Versions up to
    /// 0.4.0 had the theme and the language on a tab of their own, `appearance`.
    #[default]
    #[serde(alias = "appearance")]
    General,
    Updates,
    About,
    /// About with its "Read the licence" fold open: the app's license, then the libraries' under
    /// "Third-party licences". 0.4.0 and 0.5.0 had them on a Credits page of About's, `credits`.
    /// A version without it opens General.
    #[serde(alias = "credits")]
    Licence,
}

/// The window layout this version draws; a size saved under an older one doesn't fit it.
/// 0 (missing) is the first, a tall column; 1 is the wide, low window in tabs; 2 is that window
/// with its header as the title bar (a saved height lacks the room); 3 is the smaller window
/// (460 × 330) with smaller gauges, so a size saved for the bigger one reopens at the new default;
/// 4 is lower still (460 × 280), its pages drawn to fit it without scrolling.
pub const WINDOW_LAYOUT: u32 = 4;

/// Where the main window was and how big, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowPlacement {
    // Every field has a default so a placement written by another version still loads.
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub width: f32,
    #[serde(default)]
    pub height: f32,
    #[serde(default)]
    pub maximized: bool,
    /// The layout the size was chosen for.
    #[serde(default)]
    pub layout: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_meter_opens_first() {
        assert_eq!(Page::default(), Page::Meter);
        assert_eq!(serde_json::from_str::<Page>(r#""settings""#).unwrap(), Page::Settings);
        assert_eq!(serde_json::from_str::<Page>(r#""resets""#).unwrap(), Page::Resets);
    }

    #[test]
    fn only_settings_hides_the_usage_line() {
        for page in [Page::Meter, Page::Credits, Page::Resets, Page::Activity] {
            assert!(page.shows_usage(), "{page:?}");
        }
        assert!(!Page::Settings.shows_usage());
    }

    #[test]
    fn a_window_without_maximized_loads() {
        let placement: WindowPlacement = serde_json::from_str(r#"{"x":1,"y":2,"width":300,"height":400}"#).unwrap();
        assert!(!placement.maximized);
        assert_eq!(placement.layout, 0);
        assert_eq!(placement.width, 300.);
    }

    #[test]
    fn settings_open_on_general() {
        assert_eq!(SettingsTab::default(), SettingsTab::General);
        assert_eq!(serde_json::from_str::<SettingsTab>(r#""about""#).unwrap(), SettingsTab::About);
        // A version before 0.5.0, left on the tab that is now part of General.
        assert_eq!(serde_json::from_str::<SettingsTab>(r#""appearance""#).unwrap(), SettingsTab::General);
        assert_eq!(serde_json::from_str::<SettingsTab>(r#""credits""#).unwrap(), SettingsTab::Licence);
        assert_eq!(serde_json::to_string(&SettingsTab::Licence).unwrap(), r#""licence""#);
    }
}
