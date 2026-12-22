/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:55:25.225819
+ Revised: 	2026/12/22 19:55:49.738602
*/

//! Extra-usage credits and money amounts: the `spend` fields, the older `extra_usage` fields and
//! the prepaid balance. Amounts are kept in minor units; only the older `used_credits`, which the
//! service sends as a number, is read as floating point and rounded once, and the older
//! `monthly_limit` is taken as a whole number written with or without a decimal point.

use serde_json::Value;

use super::{LOG, flag_or_warn, read_or_warn, text};
use crate::money::MAX_EXPONENT;
use crate::{Credits, Money};

/// From `spend` when present (amounts in minor units); else from the older `extra_usage`.
pub(super) fn credits(root: &Value) -> Option<Credits> {
    let spend = &root["spend"];
    if let Some(used) = money(&spend["used"], "spend used") {
        return Some(Credits {
            is_enabled: flag_or_warn(&spend["enabled"], "spend enabled"),
            monthly_limit: money(&spend["limit"], "spend limit"),
            used,
            disabled_reason: text(&spend["disabled_reason"]),
        });
    }
    legacy_credits(&root["extra_usage"])
}

/// The decimal places an older answer means when it doesn't say: cents.
const DEFAULT_EXPONENT: u32 = 2;
/// 2^53: past it a float no longer holds every whole number.
const MAX_EXACT_WHOLE: f64 = 9_007_199_254_740_992.0;

/// The older `extra_usage` fields. Without a used amount the credits are unknown (`None`), never
/// shown as zero.
fn legacy_credits(extra: &Value) -> Option<Credits> {
    if extra.is_null() {
        return None;
    }
    let Some(currency) = text(&extra["currency"]) else {
        tracing::warn!(target: LOG, "extra usage has no currency; the credits are shown as unknown");
        return None;
    };
    let exponent =
        if extra["decimal_places"].is_null() { DEFAULT_EXPONENT } else { exponent(&extra["decimal_places"])? };
    let Some(used) = extra["used_credits"].as_f64() else {
        tracing::warn!(target: LOG, "extra usage has no used amount; the credits are shown as unknown");
        return None;
    };
    // Past 2^53 a float no longer holds whole minor units: such an amount is refused, not shown.
    if used.abs() >= MAX_EXACT_WHOLE {
        tracing::warn!(target: LOG, "an extra-usage used amount out of range was refused; the credits are shown as unknown");
        return None;
    }
    let amount = |minor: i64| Money { minor, currency: currency.clone(), exponent };
    Some(Credits {
        is_enabled: flag_or_warn(&extra["is_enabled"], "extra usage enabled"),
        monthly_limit: monthly_limit(&extra["monthly_limit"]).map(amount),
        used: amount(used.round() as i64),
        disabled_reason: text(&extra["disabled_reason"]),
    })
}

/// The older monthly cap in minor units: a whole number, written with or without a decimal point.
/// A present cap that isn't one is logged, and the credits show no cap.
fn monthly_limit(value: &Value) -> Option<i64> {
    if value.is_null() {
        return None;
    }
    let whole = value.as_i64().or_else(|| {
        value
            .as_f64()
            .filter(|number| number.fract() == 0. && number.abs() < MAX_EXACT_WHOLE)
            .map(|number| number as i64)
    });
    if whole.is_none() {
        tracing::warn!(target: LOG, "an extra-usage monthly cap that isn't a whole number was refused");
    }
    whole
}

/// An amount in minor units; a present but malformed one is logged and gives `None`.
pub(super) fn money(value: &Value, what: &'static str) -> Option<Money> {
    read_or_warn(value, what, read_money)
}

fn read_money(value: &Value) -> Option<Money> {
    Some(Money {
        minor: value["amount_minor"].as_i64()?,
        currency: text(&value["currency"])?,
        exponent: exponent(&value["exponent"])?,
    })
}

/// Digits after the decimal point, at most [`MAX_EXPONENT`]. A larger one would overflow the
/// scale the amount is shown with, so the amount is refused.
fn exponent(value: &Value) -> Option<u32> {
    // A missing one is the caller's to report; a wrong one is reported here.
    let Some(exponent) = value.as_u64().and_then(|number| u32::try_from(number).ok()) else {
        if !value.is_null() {
            tracing::warn!(target: LOG, "a currency exponent that isn't a small whole number was refused");
        }
        return None;
    };
    if exponent > MAX_EXPONENT {
        tracing::warn!(target: LOG, exponent, "a currency exponent above the limit was refused");
        return None;
    }
    Some(exponent)
}
