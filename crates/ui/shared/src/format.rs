/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.398150
+ Revised: 	2026/12/22 23:27:07.489660
*/

//! Percentages, countdowns, times and money the way each language writes them.

use chrono::{DateTime, Datelike, Duration, FixedOffset, Utc};
use settings::Language;
use usage::{Grouping, Money};

use crate::{Text, tr, tr_with};

fn decimal_separator(language: Language) -> char {
    match language {
        Language::English => '.',
        Language::Spanish | Language::Galician => ',',
    }
}

/// A number with one decimal at most (none when there is none), in the language's separator.
/// Negative values read as zero: a share is never below nothing, and "-0" would look like a fault.
pub fn format_decimal(language: Language, value: f64) -> String {
    let value = if value > 0. { value } else { 0. };
    let rounded = (value * 10.).round() / 10.;
    let text = if rounded.fract() == 0. { format!("{rounded:.0}") } else { format!("{rounded:.1}") };
    text.replace('.', &decimal_separator(language).to_string())
}

/// `24.7%` in English, `24,7 %` in Spanish and Galician, `45%` (no decimal when there is none).
pub fn format_percent(language: Language, percent: f64) -> String {
    let number = format_decimal(language, percent);
    match language {
        Language::English => format!("{number}%"),
        Language::Spanish | Language::Galician => format!("{number} %"),
    }
}

/// How long until `at`, to the minute: `2 d 1 h`, `3 h 5 min`, `12 min`; `None` once it has passed.
pub fn format_countdown(language: Language, now: DateTime<Utc>, at: DateTime<Utc>) -> Option<String> {
    let remaining = at - now;
    if remaining <= Duration::zero() {
        return None;
    }
    // Rounded up: "0 min" left would read as already reset.
    let minutes = ((remaining.num_milliseconds() + 59_999) / 60_000).max(1);
    let (days, hours, minutes) = (minutes / (24 * 60), minutes / 60 % 24, minutes % 60);
    let text = if days > 0 {
        tr_with(language, Text::DurationDaysHours, &[&days.to_string(), &hours.to_string()])
    } else if hours > 0 {
        tr_with(language, Text::DurationHoursMinutes, &[&hours.to_string(), &minutes.to_string()])
    } else {
        tr_with(language, Text::DurationMinutes, &[&minutes.to_string()])
    };
    Some(text)
}

/// The time left until `at` in every unit, to the second, leaving out the larger units that are
/// zero, in short units to fit one line: `12d 4h 0m 33s`, `5m 2s`; `None` once it has passed.
pub fn format_left(language: Language, now: DateTime<Utc>, at: DateTime<Utc>) -> Option<String> {
    let remaining = (at - now).num_milliseconds();
    if remaining <= 0 {
        return None;
    }
    // Rounded up, so "0 s" never shows while time is left.
    let seconds = (remaining + 999) / 1000;
    let units = [
        (seconds / 86_400, Text::UnitDays),
        (seconds / 3600 % 24, Text::UnitHours),
        (seconds / 60 % 60, Text::UnitMinutes),
        (seconds % 60, Text::UnitSeconds),
    ];
    let first = units.iter().position(|(value, _)| *value > 0).unwrap_or(units.len() - 1);
    let parts = units[first..].iter().map(|(value, unit)| tr_with(language, *unit, &[&value.to_string()]));
    Some(parts.collect::<Vec<_>>().join(" "))
}

/// The time left until `at` to the second: `3 d 04:12:33`, `04:12:33`; zeros once it has passed.
pub fn format_live(language: Language, now: DateTime<Utc>, at: DateTime<Utc>) -> String {
    // Rounded up, so zeros show only once the time has come.
    let seconds = ((at - now).num_milliseconds().max(0) + 999) / 1000;
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    let clock = format!("{hours:02}:{minutes:02}:{:02}", seconds % 60);
    if days > 0 { tr_with(language, Text::DurationLive, &[&days.to_string(), &clock]) } else { clock }
}

/// The reset line under a bar: a countdown, or "any moment" once the time has passed.
pub fn reset_line(language: Language, now: DateTime<Utc>, at: DateTime<Utc>) -> String {
    match format_countdown(language, now, at) {
        Some(countdown) => tr_with(language, Text::ResetsIn, &[&countdown]),
        None => tr(language, Text::ResetsSoon).to_owned(),
    }
}

/// A day as people write it: `Mar 9, 2027` in English, `9 mar 2027` in Spanish and Galician.
pub fn format_date(language: Language, at: DateTime<FixedOffset>) -> String {
    const ENGLISH: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    const SPANISH: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];
    const GALICIAN: [&str; 12] = ["xan", "feb", "mar", "abr", "mai", "xuñ", "xul", "ago", "set", "out", "nov", "dec"];
    let month = at.month0() as usize;
    match language {
        Language::English => format!("{} {}, {}", ENGLISH[month], at.day(), at.year()),
        Language::Spanish => format!("{} {} {}", at.day(), SPANISH[month], at.year()),
        Language::Galician => format!("{} {} {}", at.day(), GALICIAN[month], at.year()),
    }
}

/// The local time of day, `HH:MM`, written the same in every language.
pub fn format_clock(at: DateTime<FixedOffset>) -> String {
    at.format("%H:%M").to_string()
}

/// When something happened, for a sentence that reads differently for a time today and for a day:
/// `at_time` takes `14:02`, `on_day` takes `Dec 18, 2026 at 14:02`.
pub fn format_moment(
    language: Language,
    at: DateTime<FixedOffset>,
    now: DateTime<FixedOffset>,
    (at_time, on_day): (Text, Text),
) -> String {
    let clock = format_clock(at);
    if at.date_naive() == now.date_naive() {
        return tr_with(language, at_time, &[&clock]);
    }
    let day = tr_with(language, Text::DayAndTime, &[&format_date(language, at), &clock]);
    tr_with(language, on_day, &[&day])
}

/// `1,234.00 EUR` in English, `1234,00 EUR` and `12.345,00 EUR` in Spanish and Galician.
pub fn format_money(language: Language, money: &Money) -> String {
    // Spanish and Galician group the thousands only from five digits on.
    let grouping = match language {
        Language::English => Grouping { separator: ',', from_digits: 4 },
        Language::Spanish | Language::Galician => Grouping { separator: '.', from_digits: 5 },
    };
    money.formatted(decimal_separator(language), grouping)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 9, hour, minute, 0).unwrap()
    }

    #[test]
    fn english_percentages_have_no_space_before_the_sign() {
        assert_eq!(format_percent(Language::English, 24.7), "24.7%");
        assert_eq!(format_percent(Language::English, 45.0), "45%");
        assert_eq!(format_percent(Language::English, 44.96), "45%");
    }

    #[test]
    fn spanish_percentages_use_a_comma_and_a_space() {
        assert_eq!(format_percent(Language::Spanish, 24.7), "24,7 %");
        assert_eq!(format_percent(Language::Spanish, 45.0), "45 %");
    }

    #[test]
    fn a_negative_share_reads_as_zero_not_minus_zero() {
        assert_eq!(format_percent(Language::English, -0.04), "0%");
        assert_eq!(format_percent(Language::English, -0.0), "0%");
        assert_eq!(format_percent(Language::Spanish, -3.0), "0 %");
    }

    #[test]
    fn decimals_follow_the_language() {
        assert_eq!(format_decimal(Language::English, 1.25), "1.3");
        assert_eq!(format_decimal(Language::Spanish, 1.25), "1,3");
    }

    #[test]
    fn dates_follow_the_language() {
        let day = Utc.with_ymd_and_hms(2027, 3, 9, 7, 59, 0).unwrap().fixed_offset();
        assert_eq!(format_date(Language::English, day), "Mar 9, 2027");
        assert_eq!(format_date(Language::Spanish, day), "9 mar 2027");
        assert_eq!(format_date(Language::Galician, day), "9 mar 2027");
        assert_eq!(format_percent(Language::Galician, 24.7), "24,7 %");
    }

    #[test]
    fn the_clock_reads_in_the_given_offset() {
        let madrid = FixedOffset::east_opt(3600).unwrap();
        assert_eq!(format_clock(at(15, 11).with_timezone(&madrid)), "16:11");
        assert_eq!(format_clock(at(9, 5).fixed_offset()), "09:05");
    }

    #[test]
    fn countdowns_pick_the_two_largest_units() {
        assert_eq!(format_countdown(Language::English, at(15, 0), at(15, 12)).unwrap(), "12 min");
        assert_eq!(format_countdown(Language::English, at(13, 55), at(17, 0)).unwrap(), "3 h 5 min");
        let in_three_days = at(17, 0) + Duration::days(3);
        assert_eq!(format_countdown(Language::English, at(15, 0), in_three_days).unwrap(), "3 d 2 h");
    }

    #[test]
    fn the_live_countdown_runs_to_the_second() {
        let live = |left: Duration| format_live(Language::English, at(15, 0), at(15, 0) + left);
        assert_eq!(live(Duration::seconds(3 * 86_400 + 4 * 3600 + 12 * 60 + 33)), "3 d 04:12:33");
        assert_eq!(live(Duration::seconds(86_399)), "23:59:59");
        assert_eq!(live(Duration::milliseconds(400)), "00:00:01");
        assert_eq!((live(Duration::zero()), live(Duration::hours(-2))), ("00:00:00".to_owned(), "00:00:00".to_owned()));
    }

    #[test]
    fn the_full_countdown_shows_every_unit_from_the_largest_on() {
        let left = |seconds: i64| format_left(Language::English, at(15, 0), at(15, 0) + Duration::seconds(seconds));
        assert_eq!(left(12 * 86_400 + 4 * 3600 + 33).unwrap(), "12d 4h 0m 33s");
        assert_eq!(left(5 * 60 + 2).unwrap(), "5m 2s");
        assert_eq!(left(1).unwrap(), "1s");
        assert_eq!(format_left(Language::English, at(15, 0), at(15, 0) + Duration::milliseconds(1)).unwrap(), "1s");
        assert_eq!(left(0), None);
    }

    #[test]
    fn the_last_seconds_still_show_a_minute() {
        let now = at(16, 59) + Duration::seconds(30);
        assert_eq!(format_countdown(Language::English, now, at(17, 0)).unwrap(), "1 min");
        let last_moment = at(17, 0) - Duration::milliseconds(400);
        assert_eq!(format_countdown(Language::English, last_moment, at(17, 0)).unwrap(), "1 min");
        let last_instant = at(17, 0) - Duration::microseconds(400);
        assert_eq!(format_countdown(Language::English, last_instant, at(17, 0)).unwrap(), "1 min");
    }

    #[test]
    fn a_passed_reset_reads_any_moment() {
        assert_eq!(format_countdown(Language::English, at(17, 1), at(17, 0)), None);
        assert_eq!(reset_line(Language::English, at(17, 1), at(17, 0)), "Resets any moment");
        assert_eq!(reset_line(Language::Spanish, at(16, 0), at(17, 0)), "Reinicio en 1 h 0 min");
    }

    #[test]
    fn money_uses_the_languages_separator() {
        let money = Money { minor: 1700, currency: "EUR".to_owned(), exponent: 2 };
        assert_eq!(format_money(Language::English, &money), "17.00 EUR");
        assert_eq!(format_money(Language::Spanish, &money), "17,00 EUR");
        let thousands = |minor| Money { minor, currency: "EUR".to_owned(), exponent: 2 };
        assert_eq!(format_money(Language::English, &thousands(123_456)), "1,234.56 EUR");
        assert_eq!(format_money(Language::Spanish, &thousands(123_456)), "1234,56 EUR");
        assert_eq!(format_money(Language::English, &thousands(123_456_789)), "1,234,567.89 EUR");
        assert_eq!(format_money(Language::Spanish, &thousands(1_234_567)), "12.345,67 EUR");
    }

    #[test]
    fn a_moment_of_another_day_says_the_day() {
        let texts = (Text::UpdatedAt, Text::UpdatedOn);
        let moment = |language, now| format_moment(language, at(15, 11).fixed_offset(), now, texts);
        let (today, tomorrow) = (at(16, 0).fixed_offset(), at(16, 0).fixed_offset() + Duration::days(1));
        assert_eq!(moment(Language::English, today), "Updated 15:11");
        assert_eq!(moment(Language::English, tomorrow), "Updated Dec 9, 2026 at 15:11");
        assert_eq!(moment(Language::Spanish, today), "Actualizado a las 15:11");
        assert_eq!(moment(Language::Spanish, tomorrow), "Actualizado el 9 dic 2026 a las 15:11");
    }
}
