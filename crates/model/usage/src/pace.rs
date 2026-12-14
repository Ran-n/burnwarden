/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:20:34.309757
+ Revised: 	2026/12/14 20:09:44.994054
*/

//! The pace forecast: at the speed used so far in a limit's window, how full it ends when it
//! resets, and when it runs out if that comes first. A window is judged only once a tenth of it
//! has gone by: earlier, a few minutes of use would read as a runaway pace.

use chrono::{DateTime, Duration, Utc};

use crate::limit::{Limit, LimitKind};

/// The part of a window that must have gone by before its pace is trusted.
const SETTLED_SHARE: i32 = 10;

/// One limit's forecast at the pace used so far.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pace {
    /// The share the limit ends its window at, in percent; over 100 when it runs out first.
    pub projected: f64,
    /// When it reaches 100 %, if that comes before it resets.
    pub runs_out_at: Option<DateTime<Utc>>,
}

/// How long a limit's window lasts; `None` for a limit this version doesn't know.
fn window(kind: &LimitKind) -> Option<Duration> {
    match kind {
        LimitKind::Session => Some(Duration::hours(5)),
        LimitKind::Weekly | LimitKind::WeeklyModel(_) => Some(Duration::days(7)),
        LimitKind::Other(_) => None,
    }
}

/// The forecast for `limit` at `now`; `None` for an unknown kind, a missing reset time, a window
/// too young or already over, and a limit already full (its gauge says so).
pub fn pace(limit: &Limit, now: DateTime<Utc>) -> Option<Pace> {
    let resets_at = limit.resets_at?;
    let window = window(&limit.kind)?;
    let started = resets_at - window;
    let elapsed = now - started;
    if elapsed < window / SETTLED_SHARE || elapsed > window || limit.percent >= 100. {
        return None;
    }
    let share_gone = elapsed.num_seconds() as f64 / window.num_seconds() as f64;
    let percent = limit.percent.max(0.);
    let projected = percent / share_gone;
    let runs_out_at = (projected > 100.).then(|| {
        // At this speed 100 % comes after `elapsed · 100 / percent` from the window's start.
        started + Duration::seconds((elapsed.num_seconds() as f64 * 100. / percent) as i64)
    });
    Some(Pace { projected, runs_out_at })
}

#[cfg(test)]
mod tests;
