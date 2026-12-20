/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 20:09:55.051638
+ Revised: 	2026/12/20 01:09:48.139332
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
    // Two hours into a five-hour session at 60 %: 100 % comes at 3 h 20 min.
    let session = limit(LimitKind::Session, 60., at(10, 15));
    assert_eq!(runs_out_at(&session, at(10, 12)), Some(at(10, 13) + Duration::minutes(20)));
}

#[test]
fn a_limit_on_an_easy_pace_never_runs_out() {
    // Half the week gone at 30 %: it ends near 60 %.
    assert_eq!(runs_out_at(&limit(LimitKind::Weekly, 30., at(14, 12)), at(11, 0)), None);
    let model = LimitKind::WeeklyModel("Fable".to_owned());
    assert_eq!(runs_out_at(&limit(model, 30., at(14, 12)), at(11, 0)), None);
}

#[test]
fn an_unused_limit_never_runs_out() {
    assert_eq!(runs_out_at(&limit(LimitKind::Weekly, 0., at(14, 0)), at(10, 0)), None);
    assert_eq!(runs_out_at(&limit(LimitKind::Weekly, -3., at(14, 0)), at(10, 0)), None);
}

#[test]
fn a_full_limit_is_not_judged() {
    assert_eq!(runs_out_at(&limit(LimitKind::Session, 100., at(10, 15)), at(10, 12)), None);
}

#[test]
fn unknown_kinds_past_resets_and_missing_times_are_left_out() {
    let now = at(10, 12);
    assert_eq!(runs_out_at(&limit(LimitKind::Other("odd".to_owned()), 90., at(10, 15)), now), None);
    assert_eq!(runs_out_at(&limit(LimitKind::Session, 90., at(10, 11)), now), None);
    let unknown = Limit { kind: LimitKind::Weekly, percent: 90., resets_at: None, severity: Severity::Normal };
    assert_eq!(runs_out_at(&unknown, now), None);
}

#[test]
fn a_clock_before_the_window_starts_is_not_judged() {
    // Resets in eight hours: the five-hour window hasn't begun.
    assert_eq!(runs_out_at(&limit(LimitKind::Session, 90., at(10, 20)), at(10, 12)), None);
}

#[test]
fn a_window_is_judged_from_its_tenth_on() {
    let session = limit(LimitKind::Session, 50., at(10, 15));
    // Thirty minutes in: exactly a tenth of five hours.
    assert!(runs_out_at(&session, at(10, 10) + Duration::minutes(30)).is_some());
    assert!(runs_out_at(&session, at(10, 10) + Duration::minutes(29)).is_none());
}

#[test]
fn a_run_out_comes_inside_the_window() {
    let out = runs_out_at(&limit(LimitKind::Session, 99., at(10, 15)), at(10, 14)).unwrap();
    assert!(out > at(10, 14) && out < at(10, 15), "{out}");
}
