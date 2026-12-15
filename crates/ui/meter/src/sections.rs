/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.451024
+ Revised: 	2026/12/15 11:00:24.989205
*/

//! The blocks of the usage tab, each drawn from data it is handed: the account with its plan, the
//! key to the pace's faint arcs, and every limit as the same arc gauge, the app icon's, side by side.

use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, Div, FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px};
use settings::Language;
use ui::{Text, format_countdown, format_percent, reset_line, tr, tr_with};
use usage::{Account, Limit, Pace, Plan};

use crate::bar;
use crate::gauge::{self, GaugeColors, Inside, Reading};
use crate::{bar_level, words};

/// How wide each limit's gauge is.
const GAUGE_SIZE: f32 = 84.;
/// The pace's faint arc, as a share of the fill colour's opacity: enough for 3:1 against the panel
/// (WCAG's least for graphics) in each scheme, while still lighter than the fill.
const PROJECTION_OPACITY_LIGHT: f32 = 0.7;
const PROJECTION_OPACITY_DARK: f32 = 0.45;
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

/// How faint the pace's arc is in the current scheme.
fn projection_opacity(cx: &App) -> f32 {
    if cx.theme().mode.is_dark() { PROJECTION_OPACITY_DARK } else { PROJECTION_OPACITY_LIGHT }
}

/// `color` at `opacity` over the track, as one solid colour. An arc drawn translucent darkens where
/// its round ends overlap its stroke (a blot at each end, plain on the light track).
fn on_track(track: Hsla, color: Hsla, opacity: f32) -> Hsla {
    track.blend(color.opacity(opacity))
}

/// The pace a gauge shows: only one ending past the fill (an unused limit, or one at its reset, has
/// nothing to show). Its arc may still lack the room to be drawn: see `pace_arc_shows`.
pub fn visible_pace(limit: &Limit, now: DateTime<Utc>) -> Option<Pace> {
    usage::pace(limit, now).filter(|pace| pace.projected.min(100.) > limit.percent.clamp(0., 100.))
}

/// Whether `limit`'s gauge draws a pace arc, so the key has something to explain.
pub fn pace_arc_shows(limit: &Limit, now: DateTime<Utc>) -> bool {
    visible_pace(limit, now).is_some_and(|pace| gauge::pace_arc_drawn(limit.percent, pace.projected, GAUGE_SIZE))
}

/// The key to the gauges' faint arcs and what they mean. Each arc takes its own gauge's colour, so
/// the sample is in the text's neutral colour, as faint as the arcs, rather than one gauge's.
pub fn pace_legend(language: Language, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let sample = on_track(theme.muted, theme.muted_foreground, projection_opacity(cx));
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_xs()
        .text_color(theme.muted_foreground)
        // On the track's colour, as the arcs are.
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
        projection: on_track(theme.muted, fill, projection_opacity(cx)),
        overrun: on_track(theme.muted, theme.warning, OVERRUN_OPACITY),
    };
    let pace = visible_pace(limit, now);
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
        .child(gauge::render(reading, colors, GAUGE_SIZE, inside))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(words::gauge_label(language, &limit.kind)))
        .child(div().text_xs().text_color(theme.muted_foreground).child(when))
        .children(runs_out)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use usage::{LimitKind, Severity};

    use super::*;

    fn session(percent: f64) -> Limit {
        let resets_at = Utc.with_ymd_and_hms(2026, 12, 10, 15, 0, 0).single();
        Limit { kind: LimitKind::Session, percent, resets_at, severity: Severity::Normal }
    }

    fn at(hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, hour, 0, 0).unwrap()
    }

    #[test]
    fn an_unused_limit_has_no_arc_to_show() {
        assert_eq!(visible_pace(&session(0.), at(12)), None);
    }

    #[test]
    fn a_limit_that_will_grow_shows_its_arc() {
        // Two hours into five at 20 %: on course for 50 %.
        assert!(visible_pace(&session(20.), at(12)).is_some_and(|pace| pace.runs_out_at.is_none()));
    }

    #[test]
    fn a_limit_running_out_shows_its_arc() {
        assert!(visible_pace(&session(60.), at(12)).is_some_and(|pace| pace.runs_out_at.is_some()));
    }

    #[test]
    fn a_pace_too_close_to_the_fill_or_the_end_draws_no_arc() {
        let late = Utc.with_ymd_and_hms(2026, 12, 10, 14, 30, 0).unwrap();
        // Nine tenths gone at 45 %: on course for 50 %, too close to the fill for an arc.
        assert!(visible_pace(&session(45.), late).is_some());
        assert!(!pace_arc_shows(&session(45.), late));
        // At 95 % it runs out, said in words, with no track left for the arc.
        assert!(visible_pace(&session(95.), at(12)).is_some_and(|pace| pace.runs_out_at.is_some()));
        assert!(!pace_arc_shows(&session(95.), at(12)));
        assert!(pace_arc_shows(&session(20.), at(12)));
    }

    #[test]
    fn at_the_reset_the_pace_adds_nothing_to_show() {
        assert_eq!(visible_pace(&session(40.), at(15)), None);
    }
}
