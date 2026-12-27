/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 11:11:23.805227
+ Revised: 	2026/12/27 20:21:30.202211
*/

//! Usage promotions (such as 2× usage over the holidays): the notice Claude Code shows under its
//! usage bars, read from its remote feature flags, since the usage answer doesn't carry it.

mod ends;

use chrono::{DateTime, Utc};
use serde_json::Value;

pub use ends::{CHECK_WHILE_NONE, CHECK_WHILE_ON, next_promotion_check};

use crate::UsageError;
use crate::client::AnthropicUsage;

const LOG: &str = "burnwarden::promotions";

/// Claude Code's feature flags, evaluated for the signed-in account (GrowthBook's remote
/// evaluation behind Anthropic's API; POST, read-only). Without the sign-in the notice is off.
pub const FLAGS_PATH: &str = "/api/eval-authed/sdk-zAZezfDKGoZuXXKe";
/// The flag that holds the notices.
const NOTICES_FLAG: &str = "tengu_rate_limit_promo_notices";
/// The answer holds every flag (about 320 KB); anything past this is refused.
const FLAGS_LIMIT: u64 = 4 * 1024 * 1024;
/// The longest notice kept; anything longer is cut, since it is shown in one line.
const MAX_TEXT: usize = 200;
/// The multiples believed: 1× is no boost, and past 100× is a misreading.
const BELIEVED_MULTIPLES: std::ops::RangeInclusive<u32> = 2..=100;

/// One promotion notice, in Anthropic's own (English) words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Promotion {
    /// The usage answer's name for the limit it is about (`seven_day`), when it says.
    pub bar: Option<String>,
    /// "Up to 2x usage until Jan 3, 4pm PT · Terms apply: clau.de/2x-terms".
    pub text: String,
}

impl Promotion {
    /// The notice's first part, before any "·" (the terms link), for a short line.
    pub fn headline(&self) -> &str {
        self.text.split('·').next().map_or(self.text.as_str(), str::trim)
    }

    /// How many times the usage it gives ("Up to 2x usage" → 2), when the headline says: the first
    /// whole number from 2 to 100 followed by x or ×, punctuation around it aside. 1x or less is no
    /// boost, and past 100 isn't believed.
    pub fn multiplier(&self) -> Option<u32> {
        self.headline()
            .split_whitespace()
            .map(|word| word.trim_matches(['(', ',', '.', ';', ':', '!', ')']))
            .filter_map(|word| word.strip_suffix(['x', 'X', '×']))
            .filter_map(|digits| digits.parse::<u32>().ok())
            .find(|times| BELIEVED_MULTIPLES.contains(times))
    }
}

/// The largest usage multiple among the promotions on `now`: a notice can outlive the end it names,
/// and one that names none counts for as long as it is there.
pub fn promotion_multiplier(promotions: &[Promotion], now: DateTime<Utc>) -> Option<u32> {
    let is_on = |promotion: &&Promotion| promotion.ends_at(now).is_none_or(|end| now < end);
    promotions.iter().filter(is_on).filter_map(Promotion::multiplier).max()
}

/// Reads the promotions on now (Strategy, so the session and the tests can use a fake); blocks,
/// so it runs off the UI thread.
pub trait ReadPromotions: Send + Sync {
    fn promotions(&self) -> Result<Vec<Promotion>, UsageError>;
}

impl ReadPromotions for AnthropicUsage {
    fn promotions(&self) -> Result<Vec<Promotion>, UsageError> {
        let bytes = self.post_reading(FLAGS_PATH, br#"{"attributes":{}}"#, FLAGS_LIMIT)?;
        let promotions = parse_promotions(&bytes)?;
        tracing::info!(target: LOG, count = promotions.len(), "promotions read");
        Ok(promotions)
    }
}

/// The notices in a flags answer: none when the flag is off or missing; a malformed notice is
/// skipped and logged.
pub fn parse_promotions(bytes: &[u8]) -> Result<Vec<Promotion>, UsageError> {
    let root: Value = serde_json::from_slice(bytes).map_err(|error| UsageError::Unreadable(error.to_string()))?;
    let Some(features) = root["features"].as_object() else {
        return Err(UsageError::Unreadable("the flags answer has no features".to_owned()));
    };
    let flag = features.get(NOTICES_FLAG).unwrap_or(&Value::Null);
    if flag["on"].as_bool() != Some(true) {
        return Ok(Vec::new());
    }
    let Some(notices) = flag["value"].as_array() else {
        tracing::warn!(target: LOG, "the promotions flag is on but holds no list; none is shown");
        return Ok(Vec::new());
    };
    Ok(notices.iter().filter_map(promotion).collect())
}

fn promotion(notice: &Value) -> Option<Promotion> {
    let text = notice["text"].as_str().map(clean).filter(|text| !text.is_empty());
    if text.is_none() {
        tracing::warn!(target: LOG, "a promotion notice without text was skipped");
    }
    let bar = notice["bar"].as_str().filter(|bar| crate::parse::is_grant_id(bar)).map(str::to_owned);
    Some(Promotion { bar, text: text? })
}

/// One line of plain text: control characters dropped, spaces collapsed, cut to [`MAX_TEXT`].
fn clean(text: &str) -> String {
    let words: Vec<&str> =
        text.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect();
    words.join(" ").chars().take(MAX_TEXT).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLIDAY: &[u8] = include_bytes!("../tests/fixtures/flags.json");

    #[test]
    fn the_holiday_notice_is_read() {
        let promotions = parse_promotions(HOLIDAY).unwrap();
        assert_eq!(promotions.len(), 1);
        assert_eq!(promotions[0].bar.as_deref(), Some("seven_day"));
        assert_eq!(promotions[0].headline(), "Up to 2x usage until Jan 3, 4pm PT");
        assert!(promotions[0].text.ends_with("clau.de/2x-terms"));
    }

    #[test]
    fn a_flag_that_is_off_or_missing_means_no_promotion() {
        let off = br#"{"features":{"tengu_rate_limit_promo_notices":{"value":[{"text":"x"}],"on":false}}}"#;
        assert_eq!(parse_promotions(off), Ok(Vec::new()));
        assert_eq!(parse_promotions(br#"{"features":{}}"#), Ok(Vec::new()));
    }

    #[test]
    fn an_answer_without_features_is_unreadable() {
        assert!(matches!(parse_promotions(b"{}"), Err(UsageError::Unreadable(_))));
        assert!(matches!(parse_promotions(b"<html>"), Err(UsageError::Unreadable(_))));
    }

    #[test]
    fn notices_are_one_short_plain_line_and_empty_ones_are_skipped() {
        let long = "a ".repeat(300);
        let json = format!(
            r#"{{"features":{{"tengu_rate_limit_promo_notices":{{"on":true,"value":[
            {{"text":"  Two\nlines\u0007 here "}},{{"text":"   "}},{{"bar":"../x","text":"{long}"}}]}}}}}}"#
        );
        let promotions = parse_promotions(json.as_bytes()).unwrap();
        assert_eq!(promotions[0].text, "Two lines here");
        assert_eq!(promotions.len(), 2);
        assert_eq!((promotions[1].bar.as_deref(), promotions[1].text.chars().count()), (None, MAX_TEXT));
    }

    #[test]
    fn the_multiple_is_read_from_the_headline() {
        let notice = |text: &str| Promotion { bar: None, text: text.to_owned() };
        assert_eq!(notice("Up to 2x usage until Jan 3, 4pm PT · Terms: clau.de/2x-terms").multiplier(), Some(2));
        assert_eq!(notice("3× usage this weekend").multiplier(), Some(3));
        // The first real boost counts, past a 1x; a fraction isn't read.
        assert_eq!(notice("Up to 1x usage, 2x on weekends").multiplier(), Some(2));
        assert_eq!(notice("Up to 2x, 3x on weekends").multiplier(), Some(2));
        assert_eq!(notice("Extra usage (3x) this week").multiplier(), Some(3));
        assert_eq!(notice("150x usage").multiplier(), None);
        for text in ["Double usage today", "1x usage", "x usage", "0x", "Terms apply", "2.5x usage"] {
            assert_eq!(notice(text).multiplier(), None, "{text}");
        }
        let now = Utc::now();
        assert_eq!(promotion_multiplier(&[notice("2x usage"), notice("3x usage"), notice("more")], now), Some(3));
        assert_eq!(promotion_multiplier(&[], now), None);
    }

    #[test]
    fn the_multiple_stops_at_the_end_the_notice_names() {
        let promotions = parse_promotions(HOLIDAY).unwrap();
        let end = promotions[0].ends_at("2026-12-27T12:00:00Z".parse().unwrap()).unwrap();
        assert_eq!(promotion_multiplier(&promotions, end - chrono::TimeDelta::seconds(1)), Some(2));
        assert_eq!(promotion_multiplier(&promotions, end), None);
    }

    #[test]
    fn a_notice_without_a_dot_is_its_own_headline() {
        let promotion = Promotion { bar: None, text: "Double usage today".to_owned() };
        assert_eq!(promotion.headline(), "Double usage today");
    }
}
