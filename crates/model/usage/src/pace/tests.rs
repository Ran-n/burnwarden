/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 20:09:55.051638
+ Revised: 	2026/12/14 20:09:55.051638
*/

use chrono::TimeZone;

use super::*;
use crate::limit::Severity;

fn at(day: u32, hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
}

fn limit(kind: LimitKind, percent: f64, resets_at: DateTime<Utc>) -> Limit {
    Limit { kind, percent, resets_at: Some(resets_at), severity: Severity::Normal }
}

#[test]
fn a_session_used_fast_runs_out_before_it_resets() {
    // Two hours into a five-hour session at 60 %: on course for 150 %, so 100 % comes at 3 h 20 min.
    let session = limit(LimitKind::Session, 60., at(10, 15));
    let pace = pace(&session, at(10, 12)).unwrap();
    assert!((pace.projected - 150.).abs() < 1e-9, "{}", pace.projected);
    assert_eq!(pace.runs_out_at, Some(at(10, 13) + Duration::minutes(20)));
}

#[test]
fn a_limit_on_an_easy_pace_ends_under_its_cap() {
    // Half the week gone at 30 %: ends near 60 %, never runs out.
    let week = limit(LimitKind::Weekly, 30., at(14, 12));
    assert_eq!(pace(&week, at(11, 0)), Some(Pace { projected: 60., runs_out_at: None }));
}

#[test]
fn an_unused_limit_ends_at_zero() {
    let fable = limit(LimitKind::WeeklyModel("Fable".to_owned()), 0., at(14, 0));
    assert_eq!(pace(&fable, at(10, 0)), Some(Pace { projected: 0., runs_out_at: None }));
}

#[test]
fn a_window_too_young_is_not_judged() {
    // Twenty minutes into the session: under a tenth of five hours.
    let session = limit(LimitKind::Session, 30., at(10, 17) - Duration::minutes(20));
    assert_eq!(pace(&session, at(10, 12)), None);
}

#[test]
fn a_full_limit_is_not_judged() {
    assert_eq!(pace(&limit(LimitKind::Session, 100., at(10, 15)), at(10, 12)), None);
}

#[test]
fn unknown_kinds_past_resets_and_missing_times_are_left_out() {
    let now = at(10, 12);
    assert_eq!(pace(&limit(LimitKind::Other("odd".to_owned()), 50., at(10, 15)), now), None);
    assert_eq!(pace(&limit(LimitKind::Session, 50., at(10, 11)), now), None);
    let unknown = Limit { kind: LimitKind::Weekly, percent: 50., resets_at: None, severity: Severity::Normal };
    assert_eq!(pace(&unknown, now), None);
}
