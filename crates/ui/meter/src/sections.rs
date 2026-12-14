/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/14 20:21:51.459378
*/

//! The blocks of the usage tab, each drawn from data it is handed: the account with its plan, the
//! key to the pace's faint arcs, and every limit as the same arc gauge, the app icon's, side by side.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use settings::Language;
use ui::{Text, format_countdown, format_percent, reset_line, tr, tr_with};
use usage::{Account, Limit, Plan};

use crate::bar;
use crate::gauge::{self, GaugeColors, Inside, Reading};
use crate::{bar_level, words};

/// How wide each limit's gauge is.
const GAUGE_SIZE: f32 = 84.;
/// The pace's faint arc, as a share of the fill colour's opacity.
const PROJECTION_OPACITY: f32 = 0.35;
/// The faint arc of a pace that runs out first, in the warning colour.
const OVERRUN_OPACITY: f32 = 0.8;

/// A group of the page: the shared panel.
pub fn group(cx: &App) -> Div {
    ui::panel(cx)
}

/// The name over the email and organisation; the plan on the right, its name large and its
/// multiple under it.
pub fn account(language: Language, account: &Account, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    let details = [account.email.clone(), words::organisation(account)].into_iter().flatten();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .children(
                    account.name.clone().map(|name| div().text_base().font_weight(FontWeight::SEMIBOLD).child(name)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x_3()
                        .text_xs()
                        .text_color(muted)
                        .children(details.map(|line| div().child(line))),
                ),
        )
        .children(account.plan.as_ref().map(|plan| plan_mark(language, plan, cx)))
        .into_any_element()
}

/// The plan's name set large in the app's green, with the multiple small under it.
fn plan_mark(language: Language, plan: &Plan, cx: &App) -> Div {
    let theme = cx.theme();
    let (name, times) = words::plan_name(language, plan);
    div()
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .child(div().text_xl().font_weight(FontWeight::BOLD).text_color(theme.success).child(name))
        .children(times.map(|times| div().text_xs().text_color(theme.muted_foreground).child(times)))
}

/// The key to the gauges' faint arcs: a sample of one, and what it means.
pub fn pace_legend(language: Language, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let sample = bar::fill(bar_level(0., usage::Severity::Normal), cx).opacity(PROJECTION_OPACITY);
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_xs()
        .text_color(theme.muted_foreground)
        // On the track's colour, as the arcs are, so the sample matches them.
        .child(
            div()
                .flex_none()
                .w(px(14.))
                .h(px(6.))
                .rounded_full()
                .bg(theme.muted)
                .child(div().size_full().rounded_full().bg(sample)),
        )
        .child(tr(language, Text::PaceLegend))
        .into_any_element()
}

/// When `limit` starts again, or that it hasn't started.
fn when(language: Language, limit: &Limit, now: DateTime<Utc>) -> String {
    match limit.resets_at {
        Some(at) => reset_line(language, now, at),
        None => tr(language, Text::NotStarted).to_owned(),
    }
}

/// Every limit, drawn the same: the gauge with its share inside, its name, and when it resets.
pub fn limit(language: Language, limit: &Limit, now: DateTime<Utc>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let fill = bar::fill(bar_level(limit.percent, limit.severity), cx);
    let colors = GaugeColors {
        track: theme.muted,
        fill,
        projection: fill.opacity(PROJECTION_OPACITY),
        overrun: theme.warning.opacity(OVERRUN_OPACITY),
    };
    let pace = usage::pace(limit, now);
    let reading = Reading { percent: limit.percent, projected: pace.map(|pace| pace.projected) };
    let runs_out = pace
        .and_then(|pace| pace.runs_out_at)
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
    // Every tile takes an equal share of the row, so each gauge sits in the middle of its share
    // whatever the length of the text under it.
    // Each tile starts at the gauge's width and grows to share its row; the row wraps when full.
    div()
        .flex_grow(1.)
        .flex_basis(px(GAUGE_SIZE))
        .min_w(px(GAUGE_SIZE))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(gauge::render(reading, colors, GAUGE_SIZE, inside))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(words::gauge_label(language, &limit.kind)))
        .child(div().text_xs().text_color(theme.muted_foreground).child(when))
        .children(runs_out)
        .into_any_element()
}
