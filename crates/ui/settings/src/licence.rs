/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 00:10:35.323767
+ Revised: 	2026/12/20 01:09:48.759706
*/

//! About's "Read the licence" fold, open: the app's own license, then every library it is built
//! from under "Third-party licences", each license to read in place. Both texts are made by
//! `packaging/credits/render.py`, already wrapped to the smallest window, so only the lines in sight
//! are drawn however long they are. "Hide the licence", or the header's arrow, closes it.

use std::ops::Range;
use std::sync::LazyLock;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement, ParentElement, Styled, Window, div, px, uniform_list,
};
use session::Session;
use settings::{Language, SettingsTab};
use ui::{Text, tr};

use crate::about::LICENSE_NAME;

/// The app's own license.
const OWN: &str = include_str!("../../../../assets/credits/license.txt");
/// The libraries' licenses.
const THIRD_PARTY: &str = include_str!("../../../../assets/credits/licenses.txt");
/// Every line's height, in logical pixels: the list needs them all alike.
const LINE_HEIGHT: f32 = 16.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// A license's name, or a section of the app's own.
    Heading(&'static str),
    /// The libraries under a license.
    Libraries(&'static str),
    Plain(&'static str),
    /// Where the libraries' licenses start, in the user's language.
    ThirdPartyTitle,
}

impl Line {
    fn read(line: &'static str) -> Line {
        if let Some(name) = line.strip_prefix("# ") {
            Line::Heading(name)
        } else if let Some(names) = line.strip_prefix("= ") {
            Line::Libraries(names)
        } else {
            Line::Plain(line)
        }
    }

    fn render(self, language: Language, cx: &App) -> Div {
        let row = div().h(px(LINE_HEIGHT)).line_height(px(LINE_HEIGHT)).text_xs().whitespace_nowrap();
        match self {
            Line::Heading(name) => row.font_weight(FontWeight::SEMIBOLD).child(name),
            Line::Libraries(names) => row.text_color(cx.theme().primary).child(names),
            Line::Plain(text) => row.text_color(cx.theme().muted_foreground).child(text),
            Line::ThirdPartyTitle => {
                row.text_sm().font_weight(FontWeight::SEMIBOLD).child(tr(language, Text::ThirdPartyLicences))
            }
        }
    }
}

/// The app's license, a blank line, the title, a blank line, then the libraries'.
static LINES: LazyLock<Vec<Line>> = LazyLock::new(|| {
    let own = OWN.lines().map(Line::read);
    let title = [Line::Plain(""), Line::ThirdPartyTitle, Line::Plain("")];
    own.chain(title).chain(THIRD_PARTY.lines().map(Line::read)).collect()
});

/// Fills the space it is given and scrolls by itself.
pub fn render(session: &Entity<Session>, language: Language) -> AnyElement {
    let session = session.clone();
    let hide = move |_: &_, _: &mut Window, cx: &mut App| {
        session.update(cx, |session, cx| session.update_settings(|s| s.settings_tab = SettingsTab::About, cx));
    };
    let title = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .text_sm()
        .child(format!("{} {LICENSE_NAME}", tr(language, Text::License)))
        .child(Button::new("hide-licence").xsmall().ghost().label(tr(language, Text::HideLicence)).on_click(hide));
    let rows = move |range: Range<usize>, _: &mut Window, cx: &mut App| {
        LINES[range].iter().map(|line| line.render(language, cx)).collect::<Vec<_>>()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .child(title)
        .child(uniform_list("licence", LINES.len(), rows).flex_1().min_h_0())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_own_license_comes_first() {
        assert_eq!(LINES[0], Line::Heading("PayBack License (PBL)"));
        assert!(LINES.contains(&Line::Heading("PREAMBLE")));
    }

    #[test]
    fn the_libraries_follow_under_their_title() {
        let title = LINES.iter().position(|line| *line == Line::ThirdPartyTitle).unwrap();
        assert!(title > 100);
        let libraries: String = LINES[title..]
            .iter()
            .filter_map(|line| match line {
                Line::Libraries(names) => Some(format!("{names} ")),
                _ => None,
            })
            .collect();
        for name in ["gpui-kit ", "rustls ", "Lucide icons"] {
            assert!(libraries.contains(name), "{name} isn't credited");
        }
        assert!(
            LINES[title..].contains(&Line::Heading("MIT")) && LINES[title..].contains(&Line::Heading("Apache-2.0"))
        );
    }

    #[test]
    fn every_library_heading_is_followed_by_libraries_and_a_text() {
        let texts = LINES.windows(2).filter(|pair| matches!(pair[0], Line::Libraries(_)) && pair[1] == Line::Plain(""));
        assert!(texts.count() > 10);
    }
}
