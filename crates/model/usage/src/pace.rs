/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:20:34.309757
+ Revised: 	2026/12/14 19:20:34.309757
*/

//! The pace forecast: at the speed used so far in each limit's window, which limit runs out
//! before it starts again, or how close the closest one ends. A window is judged only once a tenth
//! of it has gone by: earlier, a few minutes of use would read as a runaway pace.

use chrono::{DateTime, Duration, Utc};

use crate::limit::{Limit, LimitKind};

/// The part of a window that must have gone by before its pace is trusted.
const SETTLED_SHARE: i32 = 10;

/// What the pace says, for the limits whose pace can be judged.
#[derive(Debug, Clone, PartialEq)]
pub enum Pace {
    /// At this pace, `kind` reaches 100 % at `at`, before it starts again at `resets_at`. The one
    /// that runs out first is named.
    RunsOut { kind: LimitKind, at: DateTime<Utc>, resets_at: DateTime<Utc> },
    /// Every judged limit stays under; the closest ends near `percent` of `kind`.
    Holds { kind: LimitKind, percent: f64 },
}

/// How long a limit's window lasts; `None` for a limit this version doesn't know.
fn window(kind: &LimitKind) -> Option<Duration> {
    match kind {
        LimitKind::Session => Some(Duration::hours(5)),
        LimitKind::Weekly | LimitKind::WeeklyModel(_) => Some(Duration::days(7)),
        LimitKind::Other(_) => None,
    }
}

/// One limit's forecast: the share it ends its window at, and when it hits 100 % if it does.
struct Forecast<'a> {
    limit: &'a Limit,
    resets_at: DateTime<Utc>,
    projected: f64,
    runs_out_at: Option<DateTime<Utc>>,
}

fn forecast(limit: &Limit, now: DateTime<Utc>) -> Option<Forecast<'_>> {
    let resets_at = limit.resets_at?;
    let window = window(&limit.kind)?;
    let elapsed = now - (resets_at - window);
    // Not settled yet, past its reset (the next refresh brings the new window), or already full.
    if elapsed < window / SETTLED_SHARE || elapsed > window || limit.percent >= 100. {
        return None;
    }
    let share_gone = elapsed.num_seconds() as f64 / window.num_seconds() as f64;
    let projected = limit.percent.max(0.) / share_gone;
    let runs_out_at = (projected > 100.).then(|| {
        let seconds = elapsed.num_seconds() as f64 * 100. / limit.percent;
        (resets_at - window) + Duration::seconds(seconds as i64)
    });
    Some(Forecast { limit, resets_at, projected, runs_out_at })
}

/// The forecast over every limit: the first to run out, or the closest to its cap. `None` when no
/// pace can be judged yet, or when a limit is already full (its gauge says so).
pub fn pace(limits: &[Limit], now: DateTime<Utc>) -> Option<Pace> {
    if limits.iter().any(|limit| limit.percent >= 100.) {
        return None;
    }
    let forecasts: Vec<Forecast> = limits.iter().filter_map(|limit| forecast(limit, now)).collect();
    let first_out = forecasts.iter().filter_map(|f| f.runs_out_at.map(|at| (f, at))).min_by_key(|(_, at)| *at);
    if let Some((f, at)) = first_out {
        return Some(Pace::RunsOut { kind: f.limit.kind.clone(), at, resets_at: f.resets_at });
    }
    let closest = forecasts.iter().max_by(|a, b| a.projected.total_cmp(&b.projected))?;
    Some(Pace::Holds { kind: closest.limit.kind.clone(), percent: closest.projected })
}

#[cfg(test)]
mod tests;
