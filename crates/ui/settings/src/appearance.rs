/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.108610
+ Revised: 	2026/12/27 20:21:32.073159
*/

//! Settings › General, the look: theme and language.

use gpui_kit::component::button::{Button, ButtonGroup};
use gpui_kit::component::{Selectable, Sizable};
use gpui_kit::{AnyElement, App, Context, IntoElement, Window};
use settings::{Language, ThemeMode};
use ui::{Text, language_picker, tr};

use crate::SettingsView;

pub fn theme(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> AnyElement {
    let current = view.session.read(cx).settings().theme;
    let choices = [
        (ThemeMode::System, Text::ThemeSystem),
        (ThemeMode::Light, Text::ThemeLight),
        (ThemeMode::Dark, Text::ThemeDark),
    ];
    let buttons = choices.map(|(mode, label)| {
        let session = view.session.clone();
        let label = tr(language, label);
        Button::new(("theme", mode as usize))
            .label(label)
            .accessibility_label(format!("{}: {label}", tr(language, Text::Theme)))
            .selected(mode == current)
            .on_click(move |_, _, cx| {
                session.update(cx, |session, cx| session.update_settings(|settings| settings.theme = mode, cx));
            })
    });
    ButtonGroup::new("theme-group").small().outline().children(buttons).into_any_element()
}

/// The language in use, its flag and name, which opens the list of all of them. Until one is picked it
/// is the system's.
pub fn language(
    view: &SettingsView,
    shown_in: Language,
    window: &mut Window,
    cx: &mut Context<SettingsView>,
) -> AnyElement {
    let session = view.session.clone();
    let pick = move |language, cx: &mut App| {
        session.update(cx, |session, cx| session.update_settings(|settings| settings.language = Some(language), cx));
    };
    language_picker(shown_in, pick, window, cx)
}
