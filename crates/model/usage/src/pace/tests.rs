/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:20:34.339516
+ Revised: 	2026/12/14 19:21:16.320400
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
    // Two hours into a five-hour session at 60 %: 100 % comes at 3 h 20 min, 1 h 40 min early.
    let session = limit(LimitKind::Session, 60., at(10, 15));
    let pace = pace(&[session], at(10, 12)).unwrap();
    let out = at(10, 13) + Duration::minutes(20);
    assert_eq!(pace, Pace::RunsOut { kind: LimitKind::Session, at: out, resets_at: at(10, 15) });
}

#[test]
fn the_limit_that_runs_out_first_is_named() {
    // The week runs out in two days, the session in an hour and a half.
    let session = limit(LimitKind::Session, 60., at(10, 15));
    let week = limit(LimitKind::Weekly, 80., at(14, 12));
    let Some(Pace::RunsOut { kind, .. }) = pace(&[week, session], at(10, 12)) else { panic!("expected a run-out") };
    assert_eq!(kind, LimitKind::Session);
}

#[test]
fn when_every_limit_holds_the_closest_is_named_with_its_end_share() {
    // Half the week gone at 30 % ends near 60 %; three hours into the session at 20 % ends near 33 %.
    let week = limit(LimitKind::Weekly, 30., at(14, 12));
    let session = limit(LimitKind::Session, 20., at(11, 2));
    let Some(Pace::Holds { kind, percent }) = pace(&[session, week], at(11, 0)) else { panic!("expected holds") };
    assert_eq!(kind, LimitKind::Weekly);
    assert!((percent - 60.).abs() < 1e-9, "{percent}");
}

#[test]
fn an_unused_limit_holds_at_zero() {
    let fable = limit(LimitKind::WeeklyModel("Fable".to_owned()), 0., at(14, 0));
    assert_eq!(
        pace(&[fable], at(10, 0)),
        Some(Pace::Holds { kind: LimitKind::WeeklyModel("Fable".to_owned()), percent: 0. })
    );
}

#[test]
fn a_window_too_young_is_not_judged() {
    // Twenty minutes into the session: under a tenth of five hours.
    let session = limit(LimitKind::Session, 30., at(10, 17) - Duration::minutes(20));
    assert_eq!(pace(&[session], at(10, 12)), None);
}

#[test]
fn no_forecast_while_a_limit_is_full() {
    let session = limit(LimitKind::Session, 100., at(10, 15));
    let week = limit(LimitKind::Weekly, 10., at(13, 12));
    assert_eq!(pace(&[session, week], at(10, 12)), None);
}

#[test]
fn unknown_kinds_past_resets_and_missing_times_are_left_out() {
    let other = limit(LimitKind::Other("odd".to_owned()), 50., at(10, 15));
    let past = limit(LimitKind::Session, 50., at(10, 11));
    let unknown = Limit { kind: LimitKind::Weekly, percent: 50., resets_at: None, severity: Severity::Normal };
    assert_eq!(pace(&[other, past, unknown], at(10, 12)), None);
}
