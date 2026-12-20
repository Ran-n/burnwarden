/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 00:25:58.533789
+ Revised: 	2026/12/20 01:09:49.376468
*/

//! Locked out: a plan limit is all used, so nothing more can be asked until it resets.

use chrono::{DateTime, Utc};

use crate::limit::{Limit, LimitKind};
use crate::report::UsageReport;

/// From this share a limit reads as 100 % on screen, and the service takes no more.
const FULL_FROM: f64 = 99.95;

impl Limit {
    pub fn is_full(&self) -> bool {
        self.percent >= FULL_FROM
    }
}

/// What keeps the person out, and for how long.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lockout<'a> {
    /// The full limit that resets last: until it does, the others don't matter.
    pub limit: &'a Limit,
}

impl Lockout<'_> {
    /// When work can go on; `None` when the service didn't say.
    pub fn ends_at(&self) -> Option<DateTime<Utc>> {
        self.limit.resets_at
    }

    /// Whether `other` still says something while locked out: one that starts anew before the
    /// lockout ends doesn't, whatever it stands at now.
    pub fn leaves_relevant(&self, other: &Limit) -> bool {
        match (other.resets_at, self.ends_at()) {
            (Some(resets), Some(ends)) => resets > ends,
            // A session not started, or a time not given: nothing to look at before the end.
            _ => false,
        }
    }
}

/// The lockout `report` shows, if any. Only the session and the week lock everything; a model's
/// own full week leaves the other models.
pub fn lockout(report: &UsageReport) -> Option<Lockout<'_>> {
    report
        .limits
        .iter()
        .filter(|limit| matches!(limit.kind, LimitKind::Session | LimitKind::Weekly) && limit.is_full())
        // One with no time given counts as the last: no countdown may promise an earlier end.
        .max_by_key(|limit| (limit.resets_at.is_none(), limit.resets_at))
        .map(|limit| Lockout { limit })
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::limit::Severity;

    fn limit(kind: LimitKind, percent: f64, day: u32) -> Limit {
        let resets_at = Utc.with_ymd_and_hms(2026, 12, day, 17, 0, 0).single();
        Limit { kind, percent, resets_at, severity: Severity::Normal }
    }

    fn report(limits: Vec<Limit>) -> UsageReport {
        UsageReport { limits, ..UsageReport::default() }
    }

    #[test]
    fn room_left_is_no_lockout() {
        let usage = report(vec![limit(LimitKind::Session, 99.9, 9), limit(LimitKind::Weekly, 44., 12)]);
        assert_eq!(lockout(&usage), None);
        assert_eq!(lockout(&report(Vec::new())), None);
    }

    #[test]
    fn a_full_models_week_leaves_the_other_models() {
        let usage = report(vec![limit(LimitKind::WeeklyModel("Fable".to_owned()), 100., 12)]);
        assert_eq!(lockout(&usage), None);
    }

    #[test]
    fn a_full_session_locks_until_it_resets_and_the_week_still_matters() {
        let usage = report(vec![limit(LimitKind::Session, 100., 9), limit(LimitKind::Weekly, 44., 12)]);
        let lockout = lockout(&usage).unwrap();
        assert_eq!(lockout.limit.kind, LimitKind::Session);
        assert_eq!(lockout.ends_at(), usage.limits[0].resets_at);
        assert!(lockout.leaves_relevant(&usage.limits[1]));
    }

    #[test]
    fn with_both_full_the_later_reset_counts_and_the_session_does_not_matter() {
        let usage = report(vec![limit(LimitKind::Session, 100., 9), limit(LimitKind::Weekly, 100., 12)]);
        let lockout = lockout(&usage).unwrap();
        assert_eq!(lockout.limit.kind, LimitKind::Weekly);
        assert!(!lockout.leaves_relevant(&usage.limits[0]));
    }

    #[test]
    fn a_full_limit_with_no_time_given_promises_no_end() {
        let week = Limit { resets_at: None, ..limit(LimitKind::Weekly, 100., 12) };
        let usage = report(vec![limit(LimitKind::Session, 100., 9), week]);
        assert_eq!(lockout(&usage).unwrap().ends_at(), None);
    }

    #[test]
    fn a_session_not_started_does_not_matter_in_a_full_week() {
        let session = Limit { resets_at: None, ..limit(LimitKind::Session, 0., 9) };
        let usage = report(vec![session, limit(LimitKind::Weekly, 100., 12)]);
        assert!(!lockout(&usage).unwrap().leaves_relevant(&usage.limits[0]));
    }

    #[test]
    fn a_share_shown_as_100_is_full() {
        assert!(limit(LimitKind::Session, 99.96, 9).is_full());
        assert!(limit(LimitKind::Session, 104., 9).is_full());
        assert!(!limit(LimitKind::Session, 99.9, 9).is_full());
    }
}
