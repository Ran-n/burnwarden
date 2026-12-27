/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 22:48:02.692516
+ Revised: 	2026/12/27 20:21:31.220418
*/

//! What each usage tab shows: the limits, the credits, the resets, or where the week went. A
//! tab with nothing to show says so instead of standing empty.

use gpui_kit::{AnyElement, App, InteractiveElement, IntoElement, ParentElement, Styled, div};
use session::Clock;
use settings::{Language, Page};
use ui::{Text, empty_state, side_by_side, tr};
use usage::{Account, UsageReport};

use crate::{extras, locked, sections};

/// Narrowest a credits or API panel gets before the next one wraps under it.
const PANEL_BASIS: f32 = 200.;

/// What a usage tab is drawn from.
#[derive(Clone, Copy)]
pub struct Figures<'a> {
    pub language: Language,
    pub report: &'a UsageReport,
    pub account: Option<&'a Account>,
    pub clock: Clock,
    /// The usage multiple of a promotion on now (2 for 2× usage), if one is.
    pub boost: Option<u32>,
}

/// The blocks of `page`, top to bottom. `offer` is the free reset's line, shown on the Resets tab
/// and while a limit is used up.
pub fn content(page: Page, figures: Figures, offer: Option<AnyElement>, cx: &App) -> Vec<AnyElement> {
    match page {
        Page::Credits => credits(figures, cx),
        Page::Resets => resets(figures, offer, cx),
        Page::Activity => activity(figures, cx),
        Page::Meter | Page::Settings => usage(figures, offer, cx),
    }
}

/// The account in a line, then every limit's gauge in one row that wraps when the window is
/// narrow; while a limit is used up, the countdown to its reset instead. A report with neither
/// limits nor an account says so.
fn usage(figures: Figures, offer: Option<AnyElement>, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, account, clock, boost } = figures;
    let mut blocks: Vec<AnyElement> =
        account.map(|account| sections::account(language, account, boost, cx)).into_iter().collect();
    if let Some(lockout) = usage::lockout(report) {
        blocks.push(locked::render(figures, lockout, offer, cx));
    } else if !report.limits.is_empty() {
        let gauges = report.limits.iter().enumerate().map(|(tile, limit)| {
            // Named, so the same text in two tiles is two texts for a screen reader.
            sections::limit(language, limit, clock.now(), cx).id(("limit", tile))
        });
        let row = div().flex().flex_wrap().gap_2().children(gauges);
        blocks.push(sections::group(cx).flex_1().justify_center().child(row).into_any_element());
    } else if account.is_none() {
        blocks.push(nothing(language, Text::NoLimits, cx));
    }
    blocks
}

/// Extra-usage credits and the linked API organisation, side by side.
fn credits(figures: Figures, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, account, clock, .. } = figures;
    let api_org = account.and_then(|account| account.api_org.as_ref());
    let panels: Vec<AnyElement> = report
        .credits
        .as_ref()
        .map(|credits| extras::credits(language, credits, cx))
        .into_iter()
        .chain(api_org.map(|org| extras::api_org(language, org, clock, cx)))
        .collect();
    if panels.is_empty() {
        return vec![nothing(language, Text::NoCredits, cx)];
    }
    vec![side_by_side(panels, PANEL_BASIS)]
}

/// The grants; the free reset's line takes the title's place, so it costs no height.
fn resets(figures: Figures, offer: Option<AnyElement>, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, .. } = figures;
    if report.resets.is_empty() {
        return vec![nothing(language, Text::NoResets, cx)];
    }
    vec![extras::resets(figures, offer, cx)]
}

fn activity(figures: Figures, cx: &App) -> Vec<AnyElement> {
    let Figures { language, report, .. } = figures;
    if report.shares.is_empty() {
        return vec![nothing(language, Text::NoActivity, cx)];
    }
    vec![extras::breakdown(language, &report.shares, cx)]
}

fn nothing(language: Language, text: Text, cx: &App) -> AnyElement {
    empty_state(tr(language, text), cx).into_any_element()
}
