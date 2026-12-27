/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 01:00:20.493476
+ Revised: 	2026/12/27 20:21:31.037229
*/

//! The Usage tab while a plan limit is used up: one live countdown to when work can go on takes
//! the gauges' place, with the other limits under it, faded when they don't matter until then.

use chrono::{DateTime, FixedOffset};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use settings::Language;
use ui::{Text, format_live, format_moment, format_money, format_percent, read, tr, tr_with};
use usage::{Credits, Limit, LimitKind, Lockout};

use crate::tabs::Figures;
use crate::{sections, words};

/// The countdown's size: the one thing to read from across the room.
const COUNTDOWN_SIZE: f32 = 46.;
/// The same when the credits or the free reset take a line of their own, so the page still fits
/// the smallest window.
const COUNTDOWN_SIZE_WITH_CREDITS: f32 = 34.;
/// The same when both do.
const COUNTDOWN_SIZE_WITH_BOTH: f32 = 26.;

/// Between the panel's lines; less when both the credits line and the free reset share it, so its
/// foot still shows in the smallest window.
const GAP: f32 = 4.;
const GAP_WITH_BOTH: f32 = 1.;

/// The countdown's panel; `offer`, the free reset's line, goes at its foot.
pub fn render(figures: Figures, lockout: Lockout, offer: Option<AnyElement>, cx: &App) -> AnyElement {
    let Figures { language, report, clock, .. } = figures;
    let theme = cx.theme();
    let others = report.limits.iter().filter(|limit| !std::ptr::eq(*limit, lockout.limit));
    let others = others.enumerate().map(|(place, limit)| {
        let line = other(language, limit, place);
        // Faded in the muted text colour, not see-through: still readable (4.5:1) on the panel.
        if lockout.leaves_relevant(limit) { line } else { line.text_color(theme.muted_foreground) }
    });
    let credits = report.credits.as_ref().filter(|credits| credits.can_be_spent());
    let size = match (credits.is_some(), offer.is_some()) {
        (false, false) => COUNTDOWN_SIZE,
        (true, true) => COUNTDOWN_SIZE_WITH_BOTH,
        _ => COUNTDOWN_SIZE_WITH_CREDITS,
    };
    let back = lockout.ends_at().map(|at| back_at(language, clock.local(at), clock.local(clock.now())));
    sections::group(cx)
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(if credits.is_some() && offer.is_some() { GAP_WITH_BOTH } else { GAP }))
        .text_center()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.danger)
                .child(read("locked-title", tr(language, title(&lockout.limit.kind)))),
        )
        .children(lockout.ends_at().map(|at| countdown(format_live(language, clock.now(), at), size)))
        .children(back.map(|back| div().text_xs().text_color(theme.muted_foreground).child(read("locked-back", back))))
        .children(credits.map(|credits| {
            div().text_xs().text_color(theme.success).child(read("locked-credits", on_credits(language, credits)))
        }))
        .child(div().flex().flex_wrap().justify_center().gap_x_4().pt_1().text_xs().children(others))
        .children(offer.map(|offer| div().w_full().text_left().child(offer)))
        .into_any_element()
}

fn title(kind: &LimitKind) -> Text {
    match kind {
        LimitKind::Session => Text::LockedSession,
        _ => Text::LockedWeek,
    }
}

/// The time left, large.
fn countdown(left: String, size: f32) -> Div {
    div().text_size(px(size)).line_height(px(size * 1.15)).font_weight(FontWeight::BOLD).child(read("countdown", left))
}

/// When work can go on; once that has passed, that the new figures are awaited.
fn back_at(language: Language, at: DateTime<FixedOffset>, now: DateTime<FixedOffset>) -> String {
    if at <= now {
        return tr(language, Text::ResetsSoon).to_owned();
    }
    format_moment(language, at, now, (Text::BackAt, Text::BackOn))
}

/// What is being used meanwhile: the extra-usage credits, with how much of them.
fn on_credits(language: Language, credits: &Credits) -> String {
    let used = format_money(language, &credits.used);
    let amount = match &credits.monthly_limit {
        Some(limit) => tr_with(language, Text::CreditsUsed, &[&used, &format_money(language, limit)]),
        None => tr_with(language, Text::CreditsUsedNoCap, &[&used]),
    };
    tr_with(language, Text::LockedOnCredits, &[&amount])
}

fn other(language: Language, limit: &Limit, place: usize) -> Div {
    let label = words::gauge_label(language, &limit.kind);
    let text = format!("{label} {}", format_percent(language, limit.percent));
    div().child(read(format!("other {place}"), text))
}
