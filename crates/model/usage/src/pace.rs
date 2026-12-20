/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:20:34.309757
+ Revised: 	2026/12/20 01:09:48.108076
*/

//! The pace forecast: at the speed used so far in a limit's window, when it runs out, if that
//! comes before it resets. A window is judged only once a tenth of it has gone by: earlier, a few
//! minutes of use would read as a runaway pace.

use chrono::{DateTime, Duration, Utc};

use crate::limit::{Limit, LimitKind};

/// The part of a window that must have gone by before its pace is trusted.
const SETTLED_SHARE: i32 = 10;

/// How long a limit's window lasts; `None` for a limit this version doesn't know.
fn window(kind: &LimitKind) -> Option<Duration> {
    match kind {
        LimitKind::Session => Some(Duration::hours(5)),
        LimitKind::Weekly | LimitKind::WeeklyModel(_) => Some(Duration::days(7)),
        LimitKind::Other(_) => None,
    }
}

/// When `limit` reaches 100 % at the pace used up to `now`, if that comes before it resets; `None`
/// too for an unknown kind, a missing reset time, a window too young or already over, and a limit
/// already full (its gauge says so).
pub fn runs_out_at(limit: &Limit, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let resets_at = limit.resets_at?;
    let window = window(&limit.kind)?;
    let started = resets_at - window;
    let elapsed = now - started;
    if elapsed < window / SETTLED_SHARE || elapsed > window || limit.percent <= 0. || limit.percent >= 100. {
        return None;
    }
    // At this speed 100 % comes after `elapsed · 100 / percent` from the window's start.
    let until_full = elapsed.num_seconds() as f64 * 100. / limit.percent;
    (until_full < window.num_seconds() as f64).then(|| started + Duration::seconds(until_full as i64))
}

#[cfg(test)]
mod tests;
