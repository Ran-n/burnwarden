/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.185717
+ Revised: 	2026/12/27 20:21:32.219246
*/

//! Settings › General, the usage part: how often to refresh, staying on top, the weekly breakdown.

use gpui_kit::component::button::{Button, ButtonGroup};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Selectable, Sizable};
use gpui_kit::{AnyElement, Context, IntoElement};
use settings::Language;
use ui::{Text, tr};

use crate::SettingsView;

/// The intervals offered, in minutes; all inside `usage::REFRESH_MINUTES_RANGE`.
pub const REFRESH_CHOICES: [u32; 4] = [5, 15, 30, 60];

pub fn refresh(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> AnyElement {
    let current = shown_choice(view.session.read(cx).settings().meter.refresh_minutes);
    let buttons = REFRESH_CHOICES.map(|minutes| {
        let session = view.session.clone();
        Button::new(("refresh-every", minutes as usize))
            .label(minutes.to_string())
            .accessibility_label(format!("{}: {minutes}", tr(language, Text::RefreshEvery)))
            .selected(current == minutes)
            .on_click(move |_, _, cx| {
                session.update(cx, |session, cx| session.update_settings(|s| s.meter.refresh_minutes = minutes, cx));
            })
    });
    ButtonGroup::new("refresh-group").small().outline().children(buttons).into_any_element()
}

/// The choice a saved interval counts as: itself, or the next longer one for a value no longer
/// offered (older versions had 1) or written by hand.
fn shown_choice(minutes: u32) -> u32 {
    REFRESH_CHOICES.into_iter().find(|choice| *choice >= minutes).unwrap_or(REFRESH_CHOICES[REFRESH_CHOICES.len() - 1])
}

pub fn switches(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> [Switch; 2] {
    let preferences = view.session.read(cx).settings().meter;
    let on_top = view.session.clone();
    let breakdown = view.session.clone();
    [
        Switch::new("always-on-top")
            .small()
            .checked(preferences.always_on_top)
            .label(tr(language, Text::AlwaysOnTop))
            .on_click(move |&on, _, cx| {
                on_top.update(cx, |session, cx| session.update_settings(|s| s.meter.always_on_top = on, cx));
            }),
        Switch::new("show-breakdown")
            .small()
            .checked(preferences.show_breakdown)
            .label(tr(language, Text::ShowBreakdown))
            .on_click(move |&on, _, cx| {
                breakdown.update(cx, |session, cx| session.update_settings(|s| s.meter.show_breakdown = on, cx));
            }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_an_allowed_interval() {
        assert!(REFRESH_CHOICES.iter().all(|minutes| usage::REFRESH_MINUTES_RANGE.contains(minutes)));
        assert!(REFRESH_CHOICES.contains(&settings::DEFAULT_REFRESH_MINUTES));
    }

    #[test]
    fn a_saved_interval_shows_as_the_choice_it_counts_as() {
        assert_eq!([1, 5, 20, 60, 90].map(shown_choice), [5, 5, 30, 60, 60]);
    }
}
