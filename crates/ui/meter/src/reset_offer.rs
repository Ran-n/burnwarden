/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 10:24:40.957151
+ Revised: 	2026/12/22 12:03:22.261354
*/

//! The free reset at hand, with its button: on the Resets tab, and on the Usage tab while a limit
//! is used up. Two steps (Use reset, then Use it) since a reset can't be given back; while the
//! request is out or being checked no button is offered, and what came of it stays until
//! dismissed, save a used reset's line, which goes at the next refresh.

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Disableable, Sizable};
use gpui_kit::{AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use session::{ResetUse, Session};
use settings::Language;
use ui::{Text, section_title, tr, tr_with};

use crate::words;

/// The Resets tab's title line, kept at its height with a button in it.
const TITLE_HEIGHT: f32 = 20.;

/// Where the line goes, which says how the offer reads there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Under the countdown: the offer names the grant.
    Countdown,
    /// In the Resets tab's title row: the grants are listed below, so the offer is only a button
    /// beside the title.
    ResetsTitle,
}

/// The offer, the confirmation or the outcome as one line, for a panel to hold; `None` when there
/// is nothing to say.
pub fn render(session: &Entity<Session>, place: Place, cx: &App) -> Option<AnyElement> {
    let state = session.read(cx);
    let language = state.language();
    let use_state = state.reset_use().clone();
    let grant = state.usable_reset().and_then(|grant| Some((grant.id.clone()?, grant.label.clone())));
    let body = match (&use_state, grant) {
        (ResetUse::Idle, Some((id, label))) => {
            let text = match place {
                Place::Countdown => row(tr_with(language, Text::ResetOffer, &[&label])),
                Place::ResetsTitle => title_row(tr(language, Text::ResetsTitle), cx),
            };
            offer(language, session, id, text)
        }
        (ResetUse::Idle, None) => return None,
        (ResetUse::Confirming(_), _) => confirm(language, session),
        (other, _) => outcome(language, session, other, cx)?,
    };
    Some(body)
}

fn offer(language: Language, session: &Entity<Session>, id: String, line: gpui_kit::Div) -> AnyElement {
    let session = session.clone();
    line.child(
        Button::new("use-reset")
            .xsmall()
            .primary()
            .label(tr(language, Text::ResetUseNow))
            .on_click(move |_, _, cx| session.update(cx, |session, cx| session.ask_to_use_reset(&id, cx))),
    )
    .into_any_element()
}

fn confirm(language: Language, session: &Entity<Session>) -> AnyElement {
    let (yes, no) = (session.clone(), session.clone());
    row(tr(language, Text::ResetConfirm).to_owned())
        .child(
            div()
                .flex()
                .flex_none()
                .gap_1()
                .child(
                    Button::new("use-reset-yes")
                        .xsmall()
                        .danger()
                        .label(tr(language, Text::ResetConfirmYes))
                        .on_click(move |_, _, cx| yes.update(cx, |session, cx| session.confirm_reset_use(cx))),
                )
                .child(
                    Button::new("use-reset-no")
                        .xsmall()
                        .ghost()
                        .label(tr(language, Text::ResetConfirmNo))
                        .on_click(move |_, _, cx| no.update(cx, |session, cx| session.dismiss_reset_use(cx))),
                ),
        )
        .into_any_element()
}

fn outcome(language: Language, session: &Entity<Session>, state: &ResetUse, cx: &App) -> Option<AnyElement> {
    let text = words::reset_outcome(language, state)?;
    let color = match state {
        ResetUse::Used { .. } => cx.theme().success,
        ResetUse::Failed(_) => cx.theme().danger,
        _ => cx.theme().muted_foreground,
    };
    let session = session.clone();
    let element = row(text)
        .text_color(color)
        .child(
            Button::new("use-reset-dismiss")
                .xsmall()
                .ghost()
                .label(tr(language, Text::Dismiss))
                .disabled(state.is_busy())
                .on_click(move |_, _, cx| session.update(cx, |session, cx| session.dismiss_reset_use(cx))),
        )
        .into_any_element();
    Some(element)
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
        .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(text))
}
