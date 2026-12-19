/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.452370
+ Revised: 	2026/12/20 00:23:16.826304
*/

//! One usage limit: how much of it is used and when it starts again.

use chrono::{DateTime, Utc};

/// Which limit a figure belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitKind {
    /// The rolling five-hour session.
    Session,
    /// The weekly limit over every model.
    Weekly,
    /// A weekly limit for one model, by the name the service gives it (e.g. "Fable").
    WeeklyModel(String),
    /// A limit this version doesn't know, by the service's own name for it.
    Other(String),
}

/// How close the service says a limit is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Severity {
    #[default]
    Normal,
    Warning,
    Critical,
}

impl Severity {
    /// The service's word; anything unknown counts as normal so it never raises a false alarm.
    pub fn from_word(word: &str) -> Self {
        match word {
            "warning" => Severity::Warning,
            "critical" | "exceeded" | "limited" => Severity::Critical,
            _ => Severity::Normal,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Limit {
    pub kind: LimitKind,
    /// The share used, in percent, with decimals where the service gives them. Not clamped: past
    /// 100 is past the limit.
    pub percent: f64,
    /// When the limit starts again; `None` when the service didn't say.
    pub resets_at: Option<DateTime<Utc>>,
    pub severity: Severity,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_severity_words_count_as_normal() {
        assert_eq!(Severity::from_word("normal"), Severity::Normal);
        assert_eq!(Severity::from_word("warning"), Severity::Warning);
        assert_eq!(Severity::from_word("critical"), Severity::Critical);
        assert_eq!(Severity::from_word("sparkly"), Severity::Normal);
    }
}
