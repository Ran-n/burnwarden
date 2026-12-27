/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.836397
+ Revised: 	2026/12/27 13:48:44.588562
*/

//! When the next automatic check is due. Every start checks, however recent the last one was, so a
//! new version shows as soon as the app opens; the waits count only this run's own checks.

use std::time::Duration;

/// The check at the start waits this long, so the window is drawn before it.
pub const FIRST_CHECK_DELAY: Duration = Duration::from_secs(2);
/// After an answer, while the app stays open.
pub const CHECK_INTERVAL: Duration = Duration::from_hours(1);
/// After a check that failed, or found a release that is still going up.
pub const RETRY_INTERVAL: Duration = Duration::from_mins(15);

/// How a check ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// With an answer.
    Answered,
    /// Failed, or found a newer release without this system's files yet.
    Unsettled,
}

/// The automatic checks of one run. Times are seconds since the epoch by the computer's clock, which
/// goes on while it sleeps, so a check that came due meanwhile is made as soon as it wakes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {
    /// When the wait began: the start, then the end of each check.
    from: i64,
    wait: Duration,
}

impl Schedule {
    /// The schedule of a run that starts `now`.
    pub fn starting(now: i64) -> Self {
        Self { from: now, wait: FIRST_CHECK_DELAY }
    }

    /// Counts the next wait from a check that ended `now`.
    pub fn check_ended(&mut self, outcome: Outcome, now: i64) {
        let wait = match outcome {
            Outcome::Answered => CHECK_INTERVAL,
            Outcome::Unsettled => RETRY_INTERVAL,
        };
        *self = Self { from: now, wait };
    }

    /// How long until the next check is due; zero once it is. A clock set back starts the wait
    /// again, so it never costs more than one.
    pub fn time_left(&mut self, now: i64) -> Duration {
        self.from = self.from.min(now);
        let passed = Duration::from_secs(now.abs_diff(self.from));
        self.wait.saturating_sub(passed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000_000;
    const HOUR: i64 = 60 * 60;

    #[test]
    fn a_start_checks_two_seconds_later() {
        let mut schedule = Schedule::starting(NOW);
        assert_eq!(schedule.time_left(NOW), Duration::from_secs(2));
        assert_eq!(schedule.time_left(NOW + 1), Duration::from_secs(1));
        assert_eq!(schedule.time_left(NOW + 2), Duration::ZERO);
    }

    #[test]
    fn an_open_app_checks_again_an_hour_after_an_answer() {
        let mut schedule = Schedule::starting(NOW - 9);
        schedule.check_ended(Outcome::Answered, NOW);
        assert_eq!(schedule.time_left(NOW), Duration::from_hours(1));
        assert_eq!(schedule.time_left(NOW + HOUR), Duration::ZERO);
    }

    #[test]
    fn an_unsettled_check_is_made_again_after_fifteen_minutes() {
        let mut schedule = Schedule::starting(NOW - 9);
        schedule.check_ended(Outcome::Unsettled, NOW);
        assert_eq!(schedule.time_left(NOW), Duration::from_mins(15));
        assert_eq!(schedule.time_left(NOW + HOUR / 4), Duration::ZERO);
    }

    #[test]
    fn a_check_that_came_due_during_sleep_is_due_at_once() {
        let mut schedule = Schedule::starting(NOW);
        schedule.check_ended(Outcome::Answered, NOW);
        assert_eq!(schedule.time_left(NOW + 9 * HOUR), Duration::ZERO);
    }

    #[test]
    fn a_clock_set_back_costs_at_most_one_wait() {
        let mut schedule = Schedule::starting(NOW);
        schedule.check_ended(Outcome::Answered, NOW);
        let earlier = NOW - 9 * HOUR;
        assert_eq!(schedule.time_left(earlier), Duration::from_hours(1));
        assert_eq!(schedule.time_left(earlier + HOUR), Duration::ZERO);
    }
}
