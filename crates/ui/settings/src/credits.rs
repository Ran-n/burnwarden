/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 00:10:35.323767
+ Revised: 	2026/12/20 01:09:48.759706
*/

//! Credits, opened from About: the libraries the app is built from, each with its license to read
//! in place. The text is made by `packaging/credits/render.py`, already wrapped to the smallest
//! window, so only the lines in sight are drawn however long it is. The header's arrow goes back.

use std::ops::Range;
use std::sync::LazyLock;

use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px, uniform_list};
use settings::Language;
use ui::{Text, section_title, tr};

const LICENSES: &str = include_str!("../../../../assets/credits/licenses.txt");
/// Every line's height, in logical pixels: the list needs them all alike.
const LINE_HEIGHT: f32 = 16.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// A license's name.
    Heading(&'static str),
    /// The libraries under it.
    Libraries(&'static str),
    Plain(&'static str),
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

    fn render(self, cx: &App) -> Div {
        let row = div().h(px(LINE_HEIGHT)).line_height(px(LINE_HEIGHT)).text_xs().whitespace_nowrap();
        match self {
            Line::Heading(name) => row.font_weight(FontWeight::SEMIBOLD).child(name),
            Line::Libraries(names) => row.text_color(cx.theme().primary).child(names),
            Line::Plain(text) => row.text_color(cx.theme().muted_foreground).child(text),
        }
    }
}

static LINES: LazyLock<Vec<Line>> = LazyLock::new(|| LICENSES.lines().map(Line::read).collect());

/// Fills the space it is given and scrolls by itself.
pub fn render(language: Language, cx: &App) -> AnyElement {
    let rows = |range: Range<usize>, _: &mut gpui_kit::Window, cx: &mut App| {
        LINES[range].iter().map(|line| line.render(cx)).collect::<Vec<_>>()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .child(section_title(tr(language, Text::Credits), cx))
        .child(div().text_xs().child(tr(language, Text::CreditsIntro)))
        .child(uniform_list("credits", LINES.len(), rows).flex_1().min_h_0())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_credits_name_libraries_and_their_licenses() {
        assert!(LINES.contains(&Line::Heading("MIT")) && LINES.contains(&Line::Heading("Apache-2.0")));
        let libraries: String = LINES
            .iter()
            .filter_map(|line| match line {
                Line::Libraries(names) => Some(format!("{names} ")),
                _ => None,
            })
            .collect();
        for name in ["gpui-kit ", "rustls ", "Lucide icons"] {
            assert!(libraries.contains(name), "{name} isn't credited");
        }
    }

    #[test]
    fn every_heading_is_followed_by_libraries_and_a_text() {
        let headings = LINES.iter().filter(|line| matches!(line, Line::Heading(_))).count();
        let texts = LINES.windows(2).filter(|pair| matches!(pair[0], Line::Libraries(_)) && pair[1] == Line::Plain(""));
        assert!(headings > 10 && texts.count() > 10);
    }
}
