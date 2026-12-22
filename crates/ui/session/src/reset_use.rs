/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 10:24:40.846899
+ Revised: 	2026/12/22 11:58:21.401521
*/

//! Using a limit reset from the app: asked for, then confirmed, then sent once off the UI thread.
//! Whether it was used is then read from figures asked for after the request, never from an answer
//! whose shape isn't known yet, nor from a report that set out before it.

use gpui_kit::{AppContext, Context};
use usage::{ResetError, ResetGrant, UsageReport};

use crate::Session;

const LOG: &str = "burnwarden::resets";

/// Refreshes in a row that may fail after a reset's request before it is given up as unknown, so
/// the offer doesn't stay greyed for as long as the service is unreachable.
const CHECK_MISSES: u32 = 3;

/// Where using a reset stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ResetUse {
    #[default]
    Idle,
    /// The user asked to use this grant's reset and is asked to confirm.
    Confirming(String),
    /// The request is out.
    Using(String),
    /// The request came back; figures asked for after it will say whether it was used.
    Checking(Check),
    /// The figures show it used. Cleared by the refresh after the one that showed it.
    Used { shown_at_refresh: u64 },
    /// It wasn't used, or it isn't known whether it was.
    Failed(ResetError),
}

/// What a reset is checked against once its request has come back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub grant_id: String,
    /// The grant's resets left before the request.
    pub left_before: u32,
    /// What the request's answer said, kept for when the figures don't show it used.
    pub answer: Result<(), ResetError>,
    /// The first refresh (by count of finished ones) that set out after the request came back:
    /// only it and later ones can tell.
    pub fresh_from: u64,
    /// Refreshes since then that failed.
    pub misses: u32,
}

impl ResetUse {
    /// While a request is out or being checked, nothing else may be sent or offered.
    pub fn is_busy(&self) -> bool {
        matches!(self, ResetUse::Using(_) | ResetUse::Checking(_))
    }
}

/// What a report says about a reset being checked; `None` when the report set out before the
/// request came back, so it can't tell.
pub fn settle(check: &Check, report: &UsageReport, refreshes: u64) -> Option<ResetUse> {
    if refreshes < check.fresh_from {
        return None;
    }
    let grant = report.resets.iter().find(|grant| grant.id.as_deref() == Some(check.grant_id.as_str()));
    // A grant gone from a list that still has others was used up; with none listed at all, the
    // list itself may be missing, so only a plain success says it was used.
    let used = match grant {
        Some(grant) => grant.left < check.left_before,
        None => !report.resets.is_empty() || check.answer.is_ok(),
    };
    let settled = match (&check.answer, used) {
        (_, true) => ResetUse::Used { shown_at_refresh: refreshes },
        (Err(error @ (ResetError::Refused(_) | ResetError::NotSent(_))), false) => ResetUse::Failed(error.clone()),
        (Ok(()) | Err(ResetError::Unconfirmed(_)), false) => {
            ResetUse::Failed(ResetError::Unconfirmed("the figures don't show it used".to_owned()))
        }
    };
    Some(settled)
}

/// Counts a failed refresh against a reset being checked, if it set out after the request; after
/// [`CHECK_MISSES`] of them the reset is given up as unknown.
fn miss(check: &mut Check, refreshes: u64) -> Option<ResetUse> {
    if refreshes < check.fresh_from {
        return None;
    }
    check.misses += 1;
    (check.misses >= CHECK_MISSES).then(|| ResetUse::Failed(ResetError::Unconfirmed("no fresh figures".to_owned())))
}

impl Session {
    pub fn reset_use(&self) -> &ResetUse {
        &self.reset_use
    }

    /// The grant a reset can be used from now, as the last figures say; none while one is being
    /// used or checked, since those figures may be from before it.
    pub fn usable_reset(&self) -> Option<&ResetGrant> {
        if self.reset_use.is_busy() {
            return None;
        }
        let report = self.meter.report.as_ref()?;
        usage::next_usable(&report.resets, report.next_reset.as_deref())
    }

    /// First step: asks to confirm using the reset of `grant_id`.
    pub fn ask_to_use_reset(&mut self, grant_id: &str, cx: &mut Context<Self>) {
        if self.reset_use.is_busy() {
            return;
        }
        self.reset_use = ResetUse::Confirming(grant_id.to_owned());
        cx.notify();
    }

    /// Leaves the confirmation, or a finished attempt's message.
    pub fn dismiss_reset_use(&mut self, cx: &mut Context<Self>) {
        if self.reset_use.is_busy() {
            return;
        }
        self.reset_use = ResetUse::Idle;
        cx.notify();
    }

    /// Second step: sends the request for the grant being confirmed, if it is still the one the
    /// service offers. Sent once, never again by itself.
    pub fn confirm_reset_use(&mut self, cx: &mut Context<Self>) {
        let ResetUse::Confirming(grant_id) = &self.reset_use else { return };
        let grant_id = grant_id.clone();
        let Some(left_before) =
            self.usable_reset().filter(|grant| grant.id.as_deref() == Some(grant_id.as_str())).map(|grant| grant.left)
        else {
            tracing::info!(target: LOG, "the reset asked for is no longer the one offered; not sent");
            self.reset_use = ResetUse::Idle;
            cx.notify();
            return;
        };
        self.reset_use = ResetUse::Using(grant_id.clone());
        cx.notify();
        let resets = self.services.resets.clone();
        let task = cx.spawn(async move |this, cx| {
            let id = grant_id.clone();
            let answer = cx.background_spawn(async move { resets.use_reset(&id) }).await;
            let check = |fresh_from| Check { grant_id, left_before, answer, fresh_from, misses: 0 };
            if this.update(cx, |session, cx| session.check_reset_use(check(session.next_fresh_refresh()), cx)).is_err()
            {
                tracing::debug!(target: LOG, "session closed before the reset's answer");
            }
        });
        self.keep(task);
    }

    /// The request came back: anything but a refusal sent before it reached a reset is checked
    /// against fresh figures. A refresh already under way set out before it, so another follows.
    fn check_reset_use(&mut self, check: Check, cx: &mut Context<Self>) {
        self.reset_use = match &check.answer {
            Err(error @ ResetError::NotSent(_)) => ResetUse::Failed(error.clone()),
            _ => ResetUse::Checking(check),
        };
        self.refresh_soon(cx);
        cx.notify();
    }

    /// Called with every refresh that failed: a reset being checked is given up as unknown after
    /// [`CHECK_MISSES`] failures that set out after its request.
    pub(crate) fn miss_reset_check(&mut self) {
        let refreshes = self.meter.refreshes;
        let ResetUse::Checking(check) = &mut self.reset_use else { return };
        if let Some(given_up) = miss(check, refreshes) {
            tracing::warn!(target: LOG, "no fresh figures to tell whether the reset was used");
            self.reset_use = given_up;
        }
    }

    /// The count the next refresh to set out from now will finish as: a refresh under way set out
    /// before now, so it is the one after that.
    fn next_fresh_refresh(&self) -> u64 {
        self.meter.refreshes + 1 + u64::from(self.meter.is_refreshing)
    }

    /// Called with every report that arrives: settles a reset being checked, and clears a used
    /// one's message after it has been shown for one refresh.
    pub(crate) fn follow_reset_use(&mut self) {
        let (Some(report), refreshes) = (self.meter.report.as_ref(), self.meter.refreshes) else { return };
        match &self.reset_use {
            ResetUse::Checking(check) => {
                if let Some(settled) = settle(check, report, refreshes) {
                    tracing::info!(target: LOG, outcome = ?settled, "the figures settled the reset");
                    self.reset_use = settled;
                } else {
                    self.wants_refresh_again = true;
                }
            }
            ResetUse::Used { shown_at_refresh } if refreshes > *shown_at_refresh => self.reset_use = ResetUse::Idle,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(left: Option<u32>) -> UsageReport {
        let resets = left.map(|left| ResetGrant { id: Some("g".to_owned()), left, total: 1, ..ResetGrant::default() });
        UsageReport { resets: resets.into_iter().collect(), ..UsageReport::default() }
    }

    fn check(answer: Result<(), ResetError>) -> Check {
        Check { grant_id: "g".to_owned(), left_before: 1, answer, fresh_from: 5, misses: 0 }
    }

    #[test]
    fn a_report_that_set_out_before_the_answer_settles_nothing() {
        assert_eq!(settle(&check(Ok(())), &report(Some(0)), 4), None);
    }

    #[test]
    fn fewer_resets_left_afterwards_means_used_whatever_the_answer() {
        let unclear = Err(ResetError::Unconfirmed("timed out".to_owned()));
        assert_eq!(settle(&check(unclear), &report(Some(0)), 5), Some(ResetUse::Used { shown_at_refresh: 5 }));
        assert_eq!(settle(&check(Ok(())), &report(None), 5), Some(ResetUse::Used { shown_at_refresh: 5 }));
    }

    #[test]
    fn a_grant_missing_from_an_empty_list_counts_as_used_only_after_a_plain_success() {
        let unclear = Err(ResetError::Unconfirmed("timed out".to_owned()));
        let empty = UsageReport::default();
        assert!(matches!(settle(&check(unclear), &empty, 5), Some(ResetUse::Failed(ResetError::Unconfirmed(_)))));
        assert_eq!(settle(&check(Ok(())), &empty, 5), Some(ResetUse::Used { shown_at_refresh: 5 }));
        let other = ResetGrant { id: Some("other".to_owned()), left: 1, total: 1, ..ResetGrant::default() };
        let listed = UsageReport { resets: vec![other], ..UsageReport::default() };
        let refused = Err(ResetError::Refused("x".to_owned()));
        assert_eq!(settle(&check(refused), &listed, 5), Some(ResetUse::Used { shown_at_refresh: 5 }));
    }

    #[test]
    fn a_success_the_figures_dont_show_is_unconfirmed() {
        let settled = settle(&check(Ok(())), &report(Some(1)), 5);
        assert!(matches!(settled, Some(ResetUse::Failed(ResetError::Unconfirmed(_)))));
    }

    #[test]
    fn a_refusal_the_figures_confirm_stays_a_refusal() {
        let refused = ResetError::Refused("not_next_grant".to_owned());
        assert_eq!(settle(&check(Err(refused.clone())), &report(Some(1)), 5), Some(ResetUse::Failed(refused)));
    }

    #[test]
    fn failed_refreshes_after_the_request_give_the_check_up_at_the_third() {
        let mut checking = check(Ok(()));
        assert_eq!(miss(&mut checking, 4), None, "set out before the answer");
        assert_eq!(miss(&mut checking, 5), None);
        assert_eq!(miss(&mut checking, 6), None);
        assert!(matches!(miss(&mut checking, 7), Some(ResetUse::Failed(ResetError::Unconfirmed(_)))));
    }

    #[test]
    fn nothing_is_offered_or_sent_while_one_is_out() {
        assert!(ResetUse::Using("g".to_owned()).is_busy());
        assert!(ResetUse::Checking(check(Ok(()))).is_busy());
        assert!(!ResetUse::Confirming("g".to_owned()).is_busy());
        assert!(!ResetUse::Used { shown_at_refresh: 1 }.is_busy());
    }
}
