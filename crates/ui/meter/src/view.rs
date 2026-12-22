/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.490448
+ Revised: 	2026/12/22 14:29:14.924500
*/

//! The usage tabs' entity: observes the session, and redraws every half minute so the countdowns
//! move (every second while a used-up limit's live one, or a promotion's, shows). While the window is hidden in the
//! tray the tick goes on, but nothing is drawn: Windows sends no paint to a hidden window.

use std::time::Duration;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Disableable, IconName, Sizable};
use gpui_kit::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, div,
};
use session::{ResetUse, Session};
use settings::{Language, Page};
use ui::{Text, empty_state, format_clock, format_moment, problem_bar, tr, tr_with};

use crate::reset_offer::{self, Place};
use crate::tabs::{self, Figures};
use crate::words;

/// How often the countdowns are redrawn; they show minutes, so this is plenty.
const TICK: Duration = Duration::from_secs(30);

/// The usage tabs' screen: the figures, and the refresh footer.
pub struct MeterView {
    session: Entity<Session>,
    /// Goes on for as long as it is held.
    tick: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl MeterView {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let observed = cx.observe(&session, |this: &mut Self, _, cx| {
            // Started anew, since a limit just used up needs its countdown moving at once.
            this.tick = tick(cx);
            cx.notify();
        });
        Self { session, tick: tick(cx), _subscriptions: vec![observed] }
    }

    /// Until the figures next read differently: the live countdown's next whole second, otherwise
    /// [`TICK`].
    fn until_next_tick(&self, cx: &App) -> Duration {
        let session = self.session.read(cx);
        let report = session.meter().report.as_ref().filter(|_| session.settings().shown_page() == Page::Meter);
        let lockout_end = report.and_then(usage::lockout).and_then(|lockout| lockout.ends_at());
        // The footer's promotion line counts down to the second on every usage tab.
        let promotion_end = session.promotions().first().and_then(|promotion| promotion.ends_at(session.now()));
        let left = [lockout_end, promotion_end]
            .into_iter()
            .flatten()
            .map(|at| (at - session.now()).num_milliseconds())
            .filter(|left| *left > 0)
            .min();
        // The countdown rounds up, so it changes as each whole second is passed.
        left.map_or(TICK, |left| Duration::from_millis((left as u64 - 1) % 1000 + 1))
    }

    fn footer(&self, language: Language, page: Page, cx: &mut Context<Self>) -> AnyElement {
        let session = self.session.read(cx);
        let meter = session.meter();
        let is_refreshing = meter.is_refreshing;
        let is_waiting = session.is_waiting_out_a_refusal();
        let now = session.local(session.now());
        let updated = meter
            .updated_at
            .map(|at| format_moment(language, session.local(at), now, (Text::UpdatedAt, Text::UpdatedOn)));
        // While the service's wait runs the button is greyed out: the footer says when it ends.
        let next_try = meter
            .waiting_until
            .filter(|_| is_waiting)
            .map(|at| tr_with(language, Text::NextTryAt, &[&format_clock(session.local(at))]));
        let updated = [updated, next_try].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let updated = words::sentence_case(&updated);
        let note = self.footer_note(page, cx);
        let session = self.session.clone();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(div().flex_none().child(updated))
            .children(note)
            .child(
                Button::new("refresh")
                    .xsmall()
                    .ghost()
                    .icon(IconName::RefreshCw)
                    .label(tr(language, if is_refreshing { Text::Refreshing } else { Text::RefreshNow }))
                    .disabled(is_refreshing || is_waiting)
                    .on_click(move |_, _, cx| session.update(cx, |session, cx| session.refresh_now(cx))),
            )
            .into_any_element()
    }

    /// The footer's middle, cut short to keep one line: a reset being used, used or not, when no
    /// panel on this page shows it (the Usage tab shows it only while a limit is used up), or else a
    /// promotion on now with the time it has left, in gold like the plan's boosted multiple.
    fn footer_note(&self, page: Page, cx: &App) -> Option<gpui_kit::Div> {
        let session = self.session.read(cx);
        let state = session.reset_use();
        let is_shown_above = page == Page::Resets || session.meter().report.as_ref().and_then(usage::lockout).is_some();
        let reset = (!is_shown_above
            && (state.is_busy() || matches!(state, ResetUse::Used { .. } | ResetUse::Failed(_))))
        .then(|| words::reset_outcome(session.language(), state))
        .flatten();
        let (text, color) = match reset {
            Some(text) if state.is_busy() => (text, cx.theme().muted_foreground),
            Some(text) if matches!(state, ResetUse::Failed(_)) => (text, cx.theme().danger),
            Some(text) => (text, cx.theme().success),
            None => {
                let promotion = session.promotions().first()?;
                (words::promotion_line(session.language(), promotion, session.now()), ui::gold_text(cx))
            }
        };
        Some(div().flex_1().min_w_0().truncate().text_center().text_color(color).child(text))
    }

    fn figures(&self, language: Language, page: Page, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let session = self.session.read(cx);
        let meter = session.meter();
        let Some(report) = meter.report.as_ref() else { return Vec::new() };
        let boost = usage::promotion_multiplier(session.promotions());
        let figures = Figures { language, report, account: meter.account.as_ref(), clock: session.clock(), boost };
        // The free reset is offered where it matters: on its own tab, and in the countdown's panel
        // while a limit is used up (`tabs` places it).
        let place = match page {
            Page::Resets => Some(Place::ResetsTitle),
            Page::Meter => Some(Place::Countdown),
            _ => None,
        };
        let offer = place.and_then(|place| reset_offer::render(&self.session, place, cx));
        tabs::content(page, figures, offer, cx)
    }
}

fn tick(cx: &mut Context<MeterView>) -> Task<()> {
    cx.spawn(async move |view, cx| {
        while let Ok(wait) = view.read_with(cx, |view, cx| view.until_next_tick(cx)) {
            cx.background_executor().timer(wait).await;
            if view.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        }
    })
}

/// What went wrong with the usage or the account, as a bar for the top of the window; `None` while
/// all is well. When the figures shown are from stands in the footer.
pub fn problem_banner(session: &Session, cx: &App) -> Option<AnyElement> {
    let (language, meter) = (session.language(), session.meter());
    let problem = meter.shown_problem().or_else(|| meter.shown_account_problem())?;
    Some(problem_bar(cx).child(words::problem_text(language, problem)).into_any_element())
}

impl Render for MeterView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let language = session.language();
        let meter = session.meter();
        let page = session.settings().shown_page();
        let nothing_yet = if meter.problem.is_none() { Text::WaitingForFirst } else { Text::NoFigures };
        let waiting = meter.report.is_none().then(|| empty_state(tr(language, nothing_yet), cx).into_any_element());
        let figures = self.figures(language, page, cx);
        let footer = self.footer(language, page, cx);
        let figures = div().min_h_full().flex().flex_col().gap_2().p_2().children(waiting).children(figures);
        // The footer stays in sight below the scrolling figures.
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().id("meter").flex_1().min_h_0().overflow_y_scroll().child(figures))
            .child(div().px_3().py_1().border_t_1().border_color(cx.theme().border).child(footer))
    }
}
