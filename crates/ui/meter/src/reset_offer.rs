/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 10:24:40.957151
+ Revised: 	2026/12/27 20:21:31.090628
*/

//! The free reset at hand, with a button to where it is used: on the Resets tab, and on the Usage
//! tab while a limit is used up. The button opens claude.ai's usage page; BurnWarden can't use a
//! reset itself, since the service refuses it with Claude Code's sign-in (design decision D21).

use gpui_kit::component::button::ButtonVariants;
use gpui_kit::{AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use session::Session;
use ui::{BAR_BUTTON_HEIGHT, Text, bar_button, section_title, tr, tr_with};

/// claude.ai's page with the plan's usage and its resets.
const USAGE_PAGE_URL: &str = "https://claude.ai/settings/usage";
/// The Resets tab's title line, kept at its height with a button in it.
const TITLE_HEIGHT: f32 = BAR_BUTTON_HEIGHT;

/// Where the line goes, which says how the offer reads there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Under the countdown: the offer names the grant.
    Countdown,
    /// In the Resets tab's title row: the grants are listed below, so the offer is only a button
    /// beside the title.
    ResetsTitle,
}

/// The offer as one line, for a panel to hold; `None` when no reset can be used now.
pub fn render(session: &Entity<Session>, place: Place, cx: &App) -> Option<AnyElement> {
    let state = session.read(cx);
    let language = state.language();
    let grant = state.usable_reset()?;
    let line = match place {
        Place::Countdown => row(tr_with(language, Text::ResetOffer, &[&grant.label])),
        Place::ResetsTitle => title_row(tr(language, Text::ResetsTitle), cx),
    };
    let button = bar_button("use-reset", tr(language, Text::ResetUseNow))
        .primary()
        .on_click(|_, _, cx| cx.open_url(USAGE_PAGE_URL));
    Some(line.child(button).into_any_element())
}

/// The section's title with room for a button at the right, as tall as the title alone.
fn title_row(title: &str, cx: &App) -> gpui_kit::Div {
    div().flex().items_center().justify_between().gap_2().h(px(TITLE_HEIGHT)).child(section_title(title, cx))
}

/// One line of text, cut short with an ellipsis rather than taking a second line (the page must fit
/// the smallest window), with its buttons at the right.
fn row(text: String) -> gpui_kit::Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .text_xs()
        .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(ui::read("reset-offer", text)))
}
