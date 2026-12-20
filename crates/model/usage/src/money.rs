/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.500084
+ Revised: 	2026/12/20 01:09:48.075791
*/

//! Extra-usage credits: money in the service's minor units (cents), never floating point until shown.

/// The largest exponent an amount may carry. Real currencies use 0 to 3; 18 keeps every scale
/// (`10^exponent`) well inside the integer range the amounts are computed in.
pub const MAX_EXPONENT: u32 = 18;

/// An amount in minor units: 1700 with exponent 2 is 17.00.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    pub minor: i64,
    /// ISO 4217 code, e.g. "EUR".
    pub currency: String,
    /// Digits after the decimal point.
    pub exponent: u32,
}

/// How a language groups an amount's thousands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grouping {
    pub separator: char,
    /// Shorter whole parts are left ungrouped.
    pub from_digits: usize,
}

impl Grouping {
    /// The whole part with its thousands set apart.
    fn apply(self, whole: u64) -> String {
        let digits = whole.to_string();
        if digits.len() < self.from_digits {
            return digits;
        }
        let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
        for (at, digit) in digits.chars().enumerate() {
            if at > 0 && (digits.len() - at).is_multiple_of(3) {
                grouped.push(self.separator);
            }
            grouped.push(digit);
        }
        grouped
    }
}

impl Money {
    /// `1,234.00 EUR` style text with `separator` between units and cents.
    pub fn formatted(&self, separator: char, grouping: Grouping) -> String {
        let sign = if self.minor < 0 { "-" } else { "" };
        let absolute = self.minor.unsigned_abs();
        if self.exponent == 0 {
            return format!("{sign}{} {}", grouping.apply(absolute), self.currency);
        }
        let scale = 10u64.saturating_pow(self.exponent);
        let width = self.exponent as usize;
        let whole = grouping.apply(absolute / scale);
        format!("{sign}{whole}{separator}{:0width$} {}", absolute % scale, self.currency)
    }
}

/// The monthly extra-usage allowance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credits {
    pub is_enabled: bool,
    /// The monthly cap; `None` when the service gives none.
    pub monthly_limit: Option<Money>,
    pub used: Money,
    /// The service's reason when credits are off (e.g. `out_of_credits`).
    pub disabled_reason: Option<String>,
}

impl Credits {
    /// Whether requests go on being answered from the credits once a plan limit is used up.
    pub fn can_be_spent(&self) -> bool {
        self.is_enabled && self.monthly_limit.as_ref().is_none_or(|limit| self.used.minor < limit.minor)
    }

    /// Share of the cap used, 0–100; `None` without a cap.
    pub fn percent_used(&self) -> Option<f64> {
        let limit = self.monthly_limit.as_ref().filter(|limit| limit.minor > 0)?;
        Some((self.used.minor as f64 / limit.minor as f64 * 100.).clamp(0., 100.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn euros(minor: i64) -> Money {
        Money { minor, currency: "EUR".to_owned(), exponent: 2 }
    }

    const COMMA: Grouping = Grouping { separator: ',', from_digits: 4 };

    #[test]
    fn minor_units_are_shown_as_units_and_cents() {
        assert_eq!(euros(1700).formatted('.', COMMA), "17.00 EUR");
        assert_eq!(euros(5).formatted(',', COMMA), "0,05 EUR");
        assert_eq!(euros(-250).formatted('.', COMMA), "-2.50 EUR");
        assert_eq!(Money { minor: 300, currency: "JPY".to_owned(), exponent: 0 }.formatted('.', COMMA), "300 JPY");
        assert_eq!(Money { minor: 3000, currency: "JPY".to_owned(), exponent: 0 }.formatted('.', COMMA), "3,000 JPY");
    }

    #[test]
    fn credits_are_spent_only_while_on_and_under_the_cap() {
        let credits =
            Credits { is_enabled: true, monthly_limit: Some(euros(1700)), used: euros(425), disabled_reason: None };
        assert!(credits.can_be_spent());
        assert!(Credits { monthly_limit: None, ..credits.clone() }.can_be_spent());
        assert!(!Credits { used: euros(1700), ..credits.clone() }.can_be_spent());
        assert!(!Credits { is_enabled: false, ..credits }.can_be_spent());
    }

    #[test]
    fn the_share_used_needs_a_cap() {
        let credits =
            Credits { is_enabled: true, monthly_limit: Some(euros(1700)), used: euros(425), disabled_reason: None };
        assert_eq!(credits.percent_used(), Some(25.));
        let uncapped = Credits { monthly_limit: None, ..credits.clone() };
        assert_eq!(uncapped.percent_used(), None);
        let zero = Credits { monthly_limit: Some(euros(0)), ..credits };
        assert_eq!(zero.percent_used(), None);
    }
}
