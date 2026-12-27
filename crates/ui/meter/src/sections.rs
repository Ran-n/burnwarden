/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/27 20:21:31.154738
*/

//! The blocks of the usage tab, each drawn from data it is handed: the account with its plan, and
//! every limit as the same arc gauge, side by side.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use settings::Language;
use ui::{Text, format_countdown, format_percent, read, reset_line, tr, tr_with};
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

/// One quiet line: the plan first, its name in the app's green and its usage multiple in gold
/// (times a promotion's while one is on: Max 5× shows 10× under 2× usage), then the name, the
/// email and the organisation. What isn't usage stays out of the way.
pub fn account(language: Language, account: &Account, boost: Option<u32>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let name = account
        .name
        .clone()
        .map(|name| div().flex_none().text_color(theme.foreground).child(read("account-name", name)));
    let details = [("email", account.email.clone()), ("organisation", words::organisation(account))];
    let details = details.into_iter().filter_map(|(id, line)| Some(read(id, line?)));
    let who = div()
        .flex()
        .gap_2()
        .min_w_0()
        .overflow_hidden()
        .children(name)
        .children(details.map(|line| div().truncate().child(line)));
    let plan = account.plan.as_ref().map(|plan| {
        let multiple = words::plan_multiple(plan, boost)
            .map(|times| div().text_color(ui::gold_text(cx)).child(read("plan-multiple", format!("{times}×"))));
        div()
            .flex()
            .flex_none()
            .gap_1()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ui::green_text(cx))
            .child(read("plan", words::plan_name(language, plan)))
            .children(multiple)
    });
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_1()
        .text_xs()
        .text_color(theme.muted_foreground)
        .children(plan)
        .child(who)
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
pub fn limit(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> Div {
    let theme = cx.theme();
    let name = words::gauge_label(language, &limit.kind);
    let part = |what: &'static str, text: String| read(what, text);
    let fill = bar::fill(bar_level(limit.percent, limit.severity), cx);
    let colors = GaugeColors { track: theme.muted, fill };
    let runs_out = usage::runs_out_at(limit, now).and_then(|at| format_countdown(language, now, at)).map(|left| {
        div().text_xs().text_color(theme.warning).child(part("pace", tr_with(language, Text::PaceRunsOutIn, &[&left])))
    });
    let inside = Inside {
        figure: div()
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .child(part("figure", format_percent(language, limit.percent)))
            .into_any_element(),
        caption: div()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(part("used", tr(language, Text::UsedWord).to_owned()))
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
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(part("name", name.to_string())))
        .child(div().text_xs().text_color(theme.muted_foreground).child(part("reset", when)))
        .children(runs_out)
}
