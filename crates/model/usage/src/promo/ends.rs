/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 11:23:17.534315
+ Revised: 	2026/12/22 19:55:50.015539
*/

//! When a promotion ends, read from its notice ("… until Jan 3, 4pm PT …"), and when to check for
//! promotions again: rarely while one is on, since another won't start meanwhile.

use std::time::Duration;

use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeZone, Utc, Weekday};

use super::Promotion;

/// How often promotions are checked while none is on.
pub const CHECK_WHILE_NONE: Duration = Duration::from_secs(3 * 60 * 60);
/// While one is on and its end can't be read from the notice.
pub const CHECK_WHILE_ON: Duration = Duration::from_secs(12 * 60 * 60);
/// While one is on, checks are at most this far apart, so a promotion extended or changed shows.
const LONGEST_WAIT: Duration = Duration::from_secs(24 * 60 * 60);
/// And at least this far apart, so an end read wrongly early can't make checks follow each other.
const SHORTEST_WAIT: Duration = Duration::from_secs(30 * 60);
/// Waited past the end the notice gives, for a summer-time guess that is an hour out and for the
/// service to drop the notice.
const AFTER_END: Duration = Duration::from_secs(60 * 60);
/// A notice still there this long past its end won't go soon: it is asked about as one with no end.
const LEFT_ON: chrono::TimeDelta = chrono::TimeDelta::days(1);

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/// When to check for promotions next.
pub fn next_promotion_check(promotions: &[Promotion], now: DateTime<Utc>) -> Duration {
    if promotions.is_empty() {
        return CHECK_WHILE_NONE;
    }
    let ends = promotions.iter().map(|promotion| promotion.ends_at(now)).collect::<Option<Vec<_>>>();
    let Some(last_end) = ends.and_then(|ends| ends.into_iter().max()) else { return CHECK_WHILE_ON };
    match (last_end + AFTER_END - now).to_std() {
        Ok(until) => until.clamp(SHORTEST_WAIT, LONGEST_WAIT),
        // Just past it with the notice still there, it is asked again soon, until it goes; a notice
        // left on a day past its end won't go soon, so it is asked about as one with no end.
        Err(_) if now - last_end > LEFT_ON => CHECK_WHILE_ON,
        Err(_) => SHORTEST_WAIT,
    }
}

impl Promotion {
    /// The end the notice names ("until Jan 3, 4pm PT"), in the year that puts it nearest to `now`
    /// (so an end long past stays past, not a year ahead); `None` when it names none this can read.
    pub fn ends_at(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let lower = self.headline().to_ascii_lowercase();
        let after = &lower[lower.find("until ")? + "until ".len()..];
        let mut words = after.split([' ', ',']).filter(|word| !word.is_empty());
        let first = words.next()?;
        let month = MONTHS.iter().position(|name| first.starts_with(name))?;
        let day: u32 = words.next()?.parse().ok()?;
        let time = clock_time(words.next()?)?;
        let zone = words.next()?;
        let month = u32::try_from(month).ok()? + 1;
        [now.year() - 1, now.year(), now.year() + 1]
            .into_iter()
            .filter_map(|year| in_zone(NaiveDate::from_ymd_opt(year, month, day)?.and_time(time), zone))
            .min_by_key(|end| (*end - now).num_seconds().unsigned_abs())
    }
}

/// "4pm", "11:59pm", "16:00".
fn clock_time(word: &str) -> Option<NaiveTime> {
    let (digits, half) = match (word.strip_suffix("pm"), word.strip_suffix("am")) {
        (Some(digits), _) => (digits, Some(12)),
        (_, Some(digits)) => (digits, Some(0)),
        _ => (word, None),
    };
    let (hour, minute) = digits.split_once(':').unwrap_or((digits, "0"));
    let hour: u32 = hour.parse().ok()?;
    // "13pm" and "0am" aren't times.
    if half.is_some() && !(1..=12).contains(&hour) {
        return None;
    }
    let hour = half.map_or(hour, |add| hour % 12 + add);
    NaiveTime::from_hms_opt(hour, minute.parse().ok()?, 0)
}

/// A wall-clock time in a US zone the notices use (PT, ET), or UTC. PST/PDT and EST/EDT are read
/// as the region's clock on that date, whichever was written: notices often write "PST" in summer
/// meaning Pacific time, and an hour late is worse than one early for a promotion's end.
fn in_zone(local: chrono::NaiveDateTime, zone: &str) -> Option<DateTime<Utc>> {
    let standard_hours: i64 = match zone {
        "pt" | "pst" | "pdt" => 8,
        "et" | "est" | "edt" => 5,
        "utc" | "gmt" => 0,
        _ => return None,
    };
    let summer = i64::from(standard_hours > 0 && is_us_summer_time(local.date()));
    Some(Utc.from_utc_datetime(&(local + chrono::Duration::hours(standard_hours - summer))))
}

/// US summer time: from the second Sunday of March to the first Sunday of November (by date).
fn is_us_summer_time(date: NaiveDate) -> bool {
    let sunday = |month, nth| NaiveDate::from_weekday_of_month_opt(date.year(), month, Weekday::Sun, nth);
    match (sunday(3, 2), sunday(11, 1)) {
        (Some(start), Some(end)) => date >= start && date < end,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(text: &str) -> Promotion {
        Promotion { bar: None, text: text.to_owned() }
    }

    /// A UTC moment from "2026-12-22 10:00".
    fn at(text: &str) -> DateTime<Utc> {
        Utc.from_utc_datetime(&chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").unwrap())
    }

    const HOLIDAY: &str = "Up to 2x usage until Jan 3, 4pm PT · Terms apply: clau.de/2x-terms";

    #[test]
    fn the_holiday_end_is_read_in_the_coming_year() {
        // 4pm PST is midnight UTC.
        assert_eq!(notice(HOLIDAY).ends_at(at("2026-12-22 10:00")), Some(at("2027-01-04 00:00")));
    }

    #[test]
    fn an_end_long_past_stays_past_rather_than_a_year_ahead() {
        let notice = notice("2x usage until Feb 1, 4pm PT");
        // Four months after it ended, the notice still on: this February's, not next year's.
        assert_eq!(notice.ends_at(at("2026-06-01 00:00")), Some(at("2026-02-02 00:00")));
        // Seen in December, a February end is the coming one.
        assert_eq!(notice.ends_at(at("2026-12-01 00:00")), Some(at("2027-02-02 00:00")));
    }

    #[test]
    fn a_standard_zone_named_in_summer_is_read_as_the_regions_clock() {
        let local = NaiveDate::from_ymd_opt(2026, 7, 1).unwrap().and_hms_opt(16, 0, 0).unwrap();
        assert_eq!(in_zone(local, "pst"), in_zone(local, "pdt"));
        assert_eq!(in_zone(local, "est"), in_zone(local, "et"));
        assert_eq!(chrono::Timelike::hour(&in_zone(local, "pst").unwrap()), 23);
    }

    #[test]
    fn summer_time_and_minutes_are_read() {
        let end = notice("2x until Jul 4, 11:30am ET").ends_at(at("2026-06-01 00:00"));
        assert_eq!(end, Some(at("2026-07-04 15:30")));
        assert_eq!(notice("until March 27 12am UTC").ends_at(at("2026-03-20 00:00")), Some(at("2026-03-27 00:00")));
    }

    #[test]
    fn a_notice_without_a_readable_end_has_none() {
        let now = at("2026-12-22 00:00");
        for text in [
            "Double usage this week",
            "until Jan 3",
            "until Smarch 3, 4pm PT",
            "until Jan 3, 4pm CET",
            "until Jan 3, 13pm PT",
            "until Jan 3, 0am PT",
        ] {
            assert_eq!(notice(text).ends_at(now), None, "{text}");
        }
    }

    #[test]
    fn with_no_promotion_the_check_comes_every_three_hours() {
        assert_eq!(next_promotion_check(&[], at("2026-12-22 00:00")), CHECK_WHILE_NONE);
    }

    #[test]
    fn while_one_is_on_the_check_waits_for_its_end_at_most_a_day_at_a_time() {
        let promotions = [notice(HOLIDAY)];
        assert_eq!(next_promotion_check(&promotions, at("2026-12-22 00:00")), LONGEST_WAIT);
        // Ten hours before the end: an hour after it.
        assert_eq!(next_promotion_check(&promotions, at("2027-01-03 14:00")), Duration::from_secs(11 * 3600));
        // Past the end with the notice still there: not straight away again.
        assert_eq!(next_promotion_check(&promotions, at("2027-01-04 03:00")), SHORTEST_WAIT);
        // A day and more past it: left on, so no sooner than one with no end.
        assert_eq!(next_promotion_check(&promotions, at("2027-01-06 00:00")), CHECK_WHILE_ON);
    }

    #[test]
    fn an_end_that_cant_be_read_waits_twelve_hours() {
        let promotions = [notice(HOLIDAY), notice("Double usage this week")];
        assert_eq!(next_promotion_check(&promotions, at("2026-12-22 00:00")), CHECK_WHILE_ON);
    }
}
