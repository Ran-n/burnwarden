/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.727229
+ Revised: 	2026/12/15 09:38:16.120652
*/

//! How the meter behaves: how often it asks, and whether its window stays on top.

use serde::{Deserialize, Serialize};

/// Minutes between refreshes until the user picks another value.
pub const DEFAULT_REFRESH_MINUTES: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeterPreferences {
    /// Minutes between refreshes; the usage crate keeps it within its allowed range.
    pub refresh_minutes: u32,
    /// The window stays above other windows.
    pub always_on_top: bool,
    /// Shows which surfaces (Claude Code, chats, …) used the weekly limit.
    pub show_breakdown: bool,
}

impl Default for MeterPreferences {
    fn default() -> Self {
        Self { refresh_minutes: DEFAULT_REFRESH_MINUTES, always_on_top: true, show_breakdown: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_refresh_every_five_minutes_with_the_window_on_top() {
        let parsed: MeterPreferences = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed, MeterPreferences { refresh_minutes: 5, always_on_top: true, show_breakdown: true });
    }

    /// Earlier versions saved the old default, off; a file that says so keeps it off.
    #[test]
    fn a_saved_choice_not_to_stay_on_top_is_kept() {
        let parsed: MeterPreferences = serde_json::from_str(r#"{"always_on_top":false}"#).unwrap();
        assert!(!parsed.always_on_top);
    }
}
