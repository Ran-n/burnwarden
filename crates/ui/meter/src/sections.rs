/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/20 01:09:48.532511
*/

//! The blocks of the usage tab, each drawn from data it is handed: the account with its plan, and
//! every limit as the same arc gauge, side by side.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use settings::Language;
use ui::{Text, format_countdown, format_percent, reset_line, tr, tr_with};
use usage::{Account, Limit};

use crate::bar;
use crate::gauge::{self, GaugeColors, Inside};
use crate::{bar_level, words};

/// How wide each limit's gauge is.
const GAUGE_SIZE: f32 = 84.;
/// A group of the page: the shared panel.
pub fn group(cx: &App) -> Div {
    ui::panel(cx)
}

/// One quiet line: the name, the email and the organisation; the plan at the right, in the app's
/// green. What isn't usage stays out of the way.
pub fn account(language: Language, account: &Account, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let name = account.name.clone().map(|name| div().flex_none().text_color(theme.foreground).child(name));
    let details = [account.email.clone(), words::organisation(account)].into_iter().flatten();
    let who = div()
        .flex()
        .gap_2()
        .min_w_0()
        .overflow_hidden()
        .children(name)
        .children(details.map(|line| div().truncate().child(line)));
    let plan = account.plan.as_ref().map(|plan| {
        div()
            .flex_none()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.success)
            .child(words::plan_name(language, plan))
    });
    div()
        .flex()
        .justify_between()
        .gap_3()
        .px_1()
        .text_xs()
        .text_color(theme.muted_foreground)
        .child(who)
        .children(plan)
        .into_any_element()
}

/// When `limit` starts again, or that it hasn't started.
fn when(language: Language, limit: &Limit, now: DateTime<Utc>) -> String {
    match limit.resets_at {
        Some(at) => reset_line(language, now, at),
        None => tr(language, Text::NotStarted).to_owned(),
    }
}

/// Every limit, drawn the same: the gauge with its share inside, its name, when it resets, and
/// when it runs out if that comes first.
pub fn limit(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let fill = bar::fill(bar_level(limit.percent, limit.severity), cx);
    let colors = GaugeColors { track: theme.muted, fill };
    let runs_out = usage::runs_out_at(limit, now)
        .and_then(|at| format_countdown(language, now, at))
        .map(|left| div().text_xs().text_color(theme.warning).child(tr_with(language, Text::PaceRunsOutIn, &[&left])));
    let inside = Inside {
        figure: div()
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .child(format_percent(language, limit.percent))
            .into_any_element(),
        caption: div()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(tr(language, Text::UsedWord))
            .into_any_element(),
    };
    let when = when(language, limit, now);
    // Each tile starts at the gauge's width and grows to an equal share of its row, so each gauge
    // sits in the middle of its share whatever the length of the text under it; the row wraps when
    // full.
    div()
        .flex_grow(1.)
        .flex_basis(px(GAUGE_SIZE))
        .min_w(px(GAUGE_SIZE))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(gauge::render(limit.percent, colors, GAUGE_SIZE, inside))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(words::gauge_label(language, &limit.kind)))
        .child(div().text_xs().text_color(theme.muted_foreground).child(when))
        .children(runs_out)
        .into_any_element()
}
