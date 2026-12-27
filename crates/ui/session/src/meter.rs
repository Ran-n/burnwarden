/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.823169
+ Revised: 	2026/12/27 20:21:31.641346
*/

//! The latest usage and the timer that asks for the next. A refresh runs off the UI thread and
//! asks for the account too, so the plan and the API balance follow the service.

use std::time::Duration;

use chrono::{DateTime, Utc};
use gpui_kit::{AppContext, Context};
use usage::{Account, UsageError, UsageReport};

use crate::{Session, wall_timer};

const LOG: &str = "burnwarden::meter";

/// How long after a limit's reset time the next refresh waits, so the service has already
/// moved the figures on.
pub const RESET_GRACE: Duration = Duration::from_secs(5);

/// What the meter shows: the last figures that arrived, and the last problem if the latest
/// refresh failed (the old figures stay, marked by their time).
#[derive(Debug, Clone, Default)]
pub struct MeterState {
    pub report: Option<UsageReport>,
    pub account: Option<Account>,
    pub problem: Option<UsageError>,
    /// Why the last account read failed; the last account read stays shown.
    pub account_problem: Option<UsageError>,
    /// When the shown figures arrived.
    pub updated_at: Option<DateTime<Utc>>,
    pub is_refreshing: bool,
    /// Refreshes finished since start, failed ones included.
    pub refreshes: u64,
    /// Refusals in a row from a service asking to slow down, for the back-off.
    pub refusals_in_a_row: u32,
    /// After the service asked to slow down: no refresh, asked for or not, before this time.
    pub waiting_until: Option<DateTime<Utc>>,
    /// Account reads in a row that failed or left a part unread.
    pub account_misses_in_a_row: u32,
}

/// Refusals in a row from a service asking to slow down that pass without a word while figures
/// are shown. The service counts Claude Code's own reads too, so one is refused now and then; the
/// back-off catches up by itself, and a warning each time would only be noise.
const QUIET_REFUSALS: u32 = 1;

impl MeterState {
    /// Before another sign-in's account is taken: its reads start their own count of misses, and when
    /// its account wasn't read the one shown goes, since it may be another person's.
    fn meet_new_sign_in(&mut self, account: Option<&Result<Account, UsageError>>) {
        self.account_misses_in_a_row = 0;
        if !matches!(account, Some(Ok(_))) {
            self.account = None;
        }
    }

    /// Keeps a fresh account read, filled from the last one where it missed a part; a failed one
    /// leaves the last shown.
    fn take_account(&mut self, account: Option<Result<Account, UsageError>>) {
        match account {
            Some(Ok(account)) => {
                if account.is_partial {
                    tracing::info!(target: LOG, "part of the account not read; the last values stay for it");
                }
                let account = account.with_missing_parts_from(self.account.take());
                self.account_misses_in_a_row = if account.is_partial { self.account_misses_in_a_row + 1 } else { 0 };
                self.account = Some(account);
                self.account_problem = None;
            }
            Some(Err(error)) => {
                tracing::warn!(target: LOG, %error, "account not read; the last one stays shown");
                // A service asking to slow down gets no quick retry while an account is shown: only the
                // regular reads ask.
                self.account_misses_in_a_row = if error == UsageError::RateLimited && self.account.is_some() {
                    ACCOUNT_RETRIES
                } else {
                    self.account_misses_in_a_row + 1
                };
                self.account_problem = Some(error);
            }
            None => {}
        }
    }

    /// The usage problem worth showing: every one but a lone refusal while figures are shown.
    pub fn shown_problem(&self) -> Option<&UsageError> {
        let is_lone_refusal = self.problem == Some(UsageError::RateLimited)
            && self.refusals_in_a_row <= QUIET_REFUSALS
            && self.report.is_some();
        self.problem.as_ref().filter(|_| !is_lone_refusal)
    }

    /// The account problem worth showing: not a request to slow down while an account is shown
    /// (the next reads catch up by themselves), nor what the usage problem says already.
    pub fn shown_account_problem(&self) -> Option<&UsageError> {
        let is_refusal_with_account = self.account_problem == Some(UsageError::RateLimited) && self.account.is_some();
        let is_said = self.account_problem.as_ref() == self.shown_problem();
        self.account_problem.as_ref().filter(|_| !is_refusal_with_account && !is_said)
    }
}

/// The account (plan, linked API organisation and its balance: up to three requests) is asked on
/// every this-many refreshes: it changes rarely, and the service is undocumented, so it isn't
/// asked more than needed.
const ACCOUNT_EVERY: u64 = 6;

/// Account reads in a row that may fail or come back partial and still be tried again on the next
/// refresh; after that only the regular reads ask, so a part that always fails costs no more.
const ACCOUNT_RETRIES: u32 = 2;

/// Whether this refresh also reads the account.
fn needs_account(meter: &MeterState) -> bool {
    let is_unfilled = meter.account.as_ref().is_none_or(|account| account.is_partial);
    let wants_retry = is_unfilled || meter.account_problem.is_some();
    (wants_retry && meter.account_misses_in_a_row < ACCOUNT_RETRIES) || meter.refreshes.is_multiple_of(ACCOUNT_EVERY)
}

/// One refresh's results, carried back to the UI thread.
struct Fetched {
    /// The usage came with another sign-in than the account shown, which may be another person's.
    is_new_sign_in: bool,
    report: Result<UsageReport, UsageError>,
    account: Option<Result<Account, UsageError>>,
}

impl Session {
    /// The usage, account and refresh state the meter screen draws.
    pub fn meter(&self) -> &MeterState {
        &self.meter
    }

    /// Asks for usage now, unless a refresh is already under way or the service asked to wait;
    /// the timer restarts after it.
    pub fn refresh_now(&mut self, cx: &mut Context<Self>) {
        if self.is_waiting_out_a_refusal() {
            tracing::info!(target: LOG, "refresh not asked: the service asked to wait");
            return;
        }
        self.refresh(cx);
    }

    /// Whether the service asked to slow down and its wait isn't over.
    pub fn is_waiting_out_a_refusal(&self) -> bool {
        self.meter.waiting_until.is_some_and(|until| self.now() < until)
    }

    /// Asks for usage, unless a refresh is already under way: the timer's own refresh, which comes
    /// when the wait is over.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.meter.is_refreshing {
            return;
        }
        self.meter.is_refreshing = true;
        self.refresh_timer = None;
        cx.notify();
        let source = self.services.usage.clone();
        let wants_account = needs_account(&self.meter);
        let task = cx.spawn(async move |this, cx| {
            let fetched = cx
                .background_spawn(async move {
                    let report = source.usage();
                    let is_new_sign_in = report.is_ok() && source.has_new_sign_in();
                    let account = (report.is_ok() && (wants_account || is_new_sign_in)).then(|| source.account());
                    Fetched { is_new_sign_in, report, account }
                })
                .await;
            if this.update(cx, |session, cx| session.finish_refresh(fetched, cx)).is_err() {
                tracing::debug!(target: LOG, "session closed before the usage arrived");
            }
        });
        self.keep(task);
    }

    fn finish_refresh(&mut self, fetched: Fetched, cx: &mut Context<Self>) {
        self.meter.is_refreshing = false;
        self.meter.refreshes += 1;
        match fetched.report {
            Ok(report) => {
                let credits_off = report.credits.as_ref().and_then(|credits| credits.disabled_reason.as_deref());
                tracing::info!(target: LOG, limits = report.limits.len(), credits_off, "usage updated");
                self.meter.report = Some(report);
                self.meter.updated_at = Some(self.now());
                self.meter.problem = None;
                self.meter.refusals_in_a_row = 0;
            }
            Err(error) => {
                tracing::warn!(target: LOG, %error, "usage not updated");
                let is_refusal = error == UsageError::RateLimited;
                self.meter.refusals_in_a_row = if is_refusal { self.meter.refusals_in_a_row + 1 } else { 0 };
                self.meter.problem = Some(error);
            }
        }
        if fetched.is_new_sign_in {
            self.meter.meet_new_sign_in(fetched.account.as_ref());
        }
        self.meter.take_account(fetched.account);
        self.schedule_refresh(cx);
        cx.notify();
    }

    /// Sets the next automatic refresh from the chosen interval and the back-off.
    pub(crate) fn schedule_refresh(&mut self, cx: &mut Context<Self>) {
        if self.meter.is_refreshing {
            return;
        }
        let base = usage::next_refresh_in(
            self.settings.meter.refresh_minutes,
            self.meter.problem.as_ref(),
            self.meter.refusals_in_a_row,
        );
        let wait = wait_for_next(base, self.now(), self.meter.report.as_ref(), self.meter.problem.as_ref());
        self.meter.waiting_until = refusal_wait_ends(self.meter.problem.as_ref(), self.now(), wait);
        tracing::debug!(target: LOG, seconds = wait.as_secs(), "next refresh scheduled");
        self.refresh_timer = Some(cx.spawn(async move |this, cx| {
            wall_timer::wait(wait, cx).await;
            if this.update(cx, |session, cx| session.refresh(cx)).is_err() {
                tracing::debug!(target: LOG, "session closed before its refresh");
            }
        }));
    }

    /// Stops the timer; called when quitting.
    pub fn stop(&mut self) {
        self.refresh_timer = None;
        self.promotions.checker = None;
        self.background.clear();
    }
}

/// When a refusal's wait ends: only a service asking to slow down holds back a refresh asked for.
pub(crate) fn refusal_wait_ends(
    problem: Option<&UsageError>,
    now: DateTime<Utc>,
    wait: Duration,
) -> Option<DateTime<Utc>> {
    (problem == Some(&UsageError::RateLimited)).then(|| now + wait)
}

/// The wait until the next refresh: the normal one, or sooner when a limit's reset time comes
/// first (plus [`RESET_GRACE`]). After a failure the normal wait stands, so the back-off is kept.
pub(crate) fn wait_for_next(
    base: Duration,
    now: DateTime<Utc>,
    report: Option<&UsageReport>,
    problem: Option<&UsageError>,
) -> Duration {
    if problem.is_some() {
        return base;
    }
    let next_reset = report
        .into_iter()
        .flat_map(|report| report.limits.iter())
        .filter_map(|limit| limit.resets_at)
        .filter(|at| *at > now)
        .min();
    match next_reset.and_then(|at| (at - now).to_std().ok()) {
        Some(until) => base.min(until + RESET_GRACE),
        None => base,
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use usage::{Limit, LimitKind, Severity, UsageError};

    use super::*;

    const BASE: Duration = Duration::from_secs(3600);

    fn with_account(refreshes: u64) -> MeterState {
        let account = usage::Account::default();
        MeterState { account: Some(account), refreshes, ..MeterState::default() }
    }

    #[test]
    fn the_account_is_read_first_then_every_sixth_refresh() {
        assert!(needs_account(&MeterState::default()));
        assert!(!needs_account(&with_account(1)));
        assert!(!needs_account(&with_account(5)));
        assert!(needs_account(&with_account(ACCOUNT_EVERY)));
    }

    #[test]
    fn a_failed_account_read_is_tried_again_on_the_next_refresh() {
        let failed = MeterState { account_problem: Some(UsageError::RateLimited), ..with_account(1) };
        assert!(needs_account(&failed));
    }

    #[test]
    fn a_partial_account_left_unfilled_is_asked_again_on_the_next_refresh() {
        let mut meter = with_account(1);
        meter.account = meter.account.map(|account| usage::Account { is_partial: true, ..account });
        assert!(needs_account(&meter));
    }

    #[test]
    fn another_sign_in_never_leaves_the_last_persons_account_shown() {
        let mut meter = MeterState { account_misses_in_a_row: ACCOUNT_RETRIES, ..with_account(3) };
        let refused = Some(Err(UsageError::RateLimited));
        meter.meet_new_sign_in(refused.as_ref());
        meter.take_account(refused);
        assert_eq!(meter.account, None);
        assert!(needs_account(&meter), "its own account is asked again on the next refresh");
        assert_eq!(meter.shown_account_problem(), Some(&UsageError::RateLimited));
    }

    #[test]
    fn an_account_read_that_keeps_failing_falls_back_to_the_regular_reads() {
        let failing = |misses| MeterState {
            account_problem: Some(UsageError::RateLimited),
            account_misses_in_a_row: misses,
            ..with_account(1)
        };
        assert!(needs_account(&failing(1)));
        assert!(!needs_account(&failing(ACCOUNT_RETRIES)));
        assert!(needs_account(&MeterState { refreshes: ACCOUNT_EVERY, ..failing(ACCOUNT_RETRIES) }));
        let never_read = MeterState { account_misses_in_a_row: ACCOUNT_RETRIES, refreshes: 1, ..MeterState::default() };
        assert!(!needs_account(&never_read));
    }

    fn at(minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, 12, minute, 0).unwrap()
    }

    fn report(resets_at: Option<DateTime<Utc>>) -> UsageReport {
        let limit = Limit { kind: LimitKind::Session, percent: 50., resets_at, severity: Severity::Normal };
        UsageReport { limits: vec![limit], ..UsageReport::default() }
    }

    #[test]
    fn the_normal_wait_stands_without_a_reset_ahead() {
        assert_eq!(wait_for_next(BASE, at(0), Some(&report(None)), None), BASE);
    }

    #[test]
    fn a_reset_that_already_passed_is_not_waited_for() {
        assert_eq!(wait_for_next(BASE, at(30), Some(&report(Some(at(20)))), None), BASE);
    }

    #[test]
    fn the_refresh_comes_just_after_the_next_reset() {
        let wait = wait_for_next(BASE, at(0), Some(&report(Some(at(10)))), None);
        assert_eq!(wait, Duration::from_secs(600) + RESET_GRACE);
    }

    #[test]
    fn the_earliest_future_reset_wins() {
        let mut usage = report(Some(at(40)));
        usage.limits.push(Limit {
            kind: LimitKind::Weekly,
            percent: 1.,
            resets_at: Some(at(5)),
            severity: Severity::Normal,
        });
        assert_eq!(wait_for_next(BASE, at(0), Some(&usage), None), Duration::from_secs(300) + RESET_GRACE);
    }

    #[test]
    fn a_failed_refresh_keeps_its_back_off() {
        let problem = UsageError::Unreachable(network::HttpError::Timeout);
        assert_eq!(wait_for_next(BASE, at(0), Some(&report(Some(at(10)))), Some(&problem)), BASE);
    }

    fn refused(refusals_in_a_row: u32, report: Option<UsageReport>) -> MeterState {
        MeterState { problem: Some(UsageError::RateLimited), refusals_in_a_row, report, ..MeterState::default() }
    }

    #[test]
    fn a_lone_refusal_with_figures_shown_passes_without_a_word() {
        assert_eq!(refused(1, Some(report(None))).shown_problem(), None);
    }

    #[test]
    fn refusals_in_a_row_are_shown() {
        assert_eq!(refused(2, Some(report(None))).shown_problem(), Some(&UsageError::RateLimited));
    }

    #[test]
    fn a_refusal_before_any_figures_is_shown() {
        assert_eq!(refused(1, None).shown_problem(), Some(&UsageError::RateLimited));
    }

    #[test]
    fn other_problems_are_always_shown() {
        let state = MeterState {
            problem: Some(UsageError::SignInExpired),
            report: Some(report(None)),
            ..MeterState::default()
        };
        assert_eq!(state.shown_problem(), Some(&UsageError::SignInExpired));
    }

    #[test]
    fn an_account_refusal_is_quiet_while_an_account_is_shown() {
        let refused = |state| MeterState { account_problem: Some(UsageError::RateLimited), ..state };
        assert_eq!(refused(with_account(1)).shown_account_problem(), None);
        assert_eq!(refused(MeterState::default()).shown_account_problem(), Some(&UsageError::RateLimited));
    }

    #[test]
    fn the_same_problem_is_said_once() {
        let expired = || Some(UsageError::SignInExpired);
        let both = MeterState { problem: expired(), account_problem: expired(), ..MeterState::default() };
        assert_eq!((both.shown_problem(), both.shown_account_problem()), (Some(&UsageError::SignInExpired), None));
        let account_only = MeterState { account_problem: expired(), ..MeterState::default() };
        assert_eq!(account_only.shown_account_problem(), Some(&UsageError::SignInExpired));
    }

    #[test]
    fn only_a_refusal_holds_back_a_refresh_asked_for() {
        let now = Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap();
        let hour = Duration::from_secs(3600);
        assert_eq!(refusal_wait_ends(Some(&UsageError::RateLimited), now, hour), Some(now + hour));
        assert_eq!(refusal_wait_ends(Some(&UsageError::SignInExpired), now, hour), None);
        assert_eq!(refusal_wait_ends(None, now, hour), None);
    }
}
