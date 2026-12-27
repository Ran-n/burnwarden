/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 20:03:05.975200
+ Revised: 	2026/12/27 20:21:31.849270
*/

//! A wait by the computer's clock. GPUI's timers don't count the time the computer sleeps, so one
//! long timer would end late by that much; this looks at the clock often enough that a wait which
//! ended during sleep is over within seconds of waking.

use std::time::Duration;

use chrono::{DateTime, Utc};
use gpui_kit::AsyncApp;

/// The longest between two looks at the clock.
const LOOK_EVERY: Duration = Duration::from_secs(15);

/// Returns once `length` has passed by the clock. Always the system's, never the session's: the test
/// driver's stands still.
pub(crate) async fn wait(length: Duration, cx: &AsyncApp) {
    let mut wait = WallWait { from: Utc::now(), length };
    loop {
        let left = wait.time_left(Utc::now());
        if left.is_zero() {
            return;
        }
        cx.background_executor().timer(left.min(LOOK_EVERY)).await;
    }
}

struct WallWait {
    from: DateTime<Utc>,
    length: Duration,
}

impl WallWait {
    /// What is left of the wait. A clock set back starts it again, so it costs at most one more.
    fn time_left(&mut self, now: DateTime<Utc>) -> Duration {
        self.from = self.from.min(now);
        self.length.saturating_sub((now - self.from).to_std().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    const HOUR: Duration = Duration::from_secs(3600);

    fn hour_from(from: DateTime<Utc>) -> WallWait {
        WallWait { from, length: HOUR }
    }

    #[test]
    fn a_wait_counts_down_and_is_over_after_a_sleep_past_its_end() {
        let start = Utc::now();
        let mut wait = hour_from(start);
        assert_eq!(wait.time_left(start), HOUR);
        assert_eq!(wait.time_left(start + TimeDelta::minutes(45)), HOUR / 4);
        assert_eq!(wait.time_left(start + TimeDelta::hours(8)), Duration::ZERO);
    }

    #[test]
    fn a_clock_set_back_costs_at_most_one_wait() {
        let start = Utc::now();
        let mut wait = hour_from(start);
        let earlier = start - TimeDelta::hours(5);
        assert_eq!(wait.time_left(earlier), HOUR);
        assert_eq!(wait.time_left(earlier + TimeDelta::hours(1)), Duration::ZERO);
    }
}
