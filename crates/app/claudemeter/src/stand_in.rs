/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.480322
+ Revised: 	2026/12/15 18:30:16.360332
*/

//! The usage the test driver's app shows: fixed figures from the repository's fixtures, with a
//! made-up account, so rendered tests never reach the internet or show a real person.

use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{DateTime, Utc};
use usage::{
    Account, LinkedOrg, UsageError, UsageReport, UsageSource, parse_linked_org, parse_prepaid_balance, parse_profile,
    parse_usage,
};

const USAGE: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/usage.json");
const PROFILE: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/profile.json");
const ACCOUNT: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/account.json");
const PREPAID: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/prepaid.json");

/// The moment the fixture was taken: 1 h 48 min before the session resets.
const NOW: &str = "2026-12-09T15:11:33Z";
/// Another fixed time for a case that needs one (RFC 3339), e.g. early in the session, where its
/// pace runs out before the reset.
pub const NOW_VARIABLE: &str = "CLAUDEMETER_UI_TEST_NOW";

/// The driver's fixed time: [`NOW_VARIABLE`] when it is set, otherwise the fixture's.
pub fn now() -> DateTime<Utc> {
    let wanted = std::env::var(NOW_VARIABLE).ok();
    let parsed = wanted.as_deref().map(DateTime::parse_from_rfc3339);
    if let Some(Err(error)) = &parsed {
        tracing::error!(target: "claudemeter::driver", %error, "the test clock isn't RFC 3339; the fixture's time is used");
    }
    let fixed = parsed.and_then(Result::ok).unwrap_or_else(|| DateTime::parse_from_rfc3339(NOW).expect("a fixed time"));
    fixed.with_timezone(&Utc)
}

/// How many usage reads the stand-in answers before it refuses every later one as a service asking
/// to slow down would (a count), for the cases about a refusal. Unset: it never refuses.
pub const REFUSE_AFTER_VARIABLE: &str = "CLAUDEMETER_UI_TEST_REFUSE_AFTER";

#[derive(Default)]
pub struct StandInUsage {
    refuse_after: Option<u32>,
    reads: AtomicU32,
}

impl StandInUsage {
    /// The stand-in, refusing after [`REFUSE_AFTER_VARIABLE`]'s count of reads when it is set.
    pub fn from_env() -> Self {
        let wanted = std::env::var(REFUSE_AFTER_VARIABLE).ok();
        let refuse_after = wanted.as_deref().and_then(|count| {
            let parsed = count.parse().ok();
            if parsed.is_none() {
                tracing::error!(target: "claudemeter::driver", "the refusal count isn't a number; the stand-in never refuses");
            }
            parsed
        });
        Self { refuse_after, ..Self::default() }
    }
}

impl UsageSource for StandInUsage {
    fn usage(&self) -> Result<UsageReport, UsageError> {
        let read = self.reads.fetch_add(1, Ordering::SeqCst);
        if self.refuse_after.is_some_and(|after| read >= after) {
            return Err(UsageError::RateLimited);
        }
        parse_usage(USAGE)
    }

    fn account(&self) -> Result<Account, UsageError> {
        let balance = parse_prepaid_balance(PREPAID)?;
        let api_org = parse_linked_org(ACCOUNT)?.map(|org| LinkedOrg { balance, ..org });
        Ok(Account { api_org, ..parse_profile(PROFILE)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_in_shows_figures_and_a_made_up_account() {
        assert_eq!(StandInUsage::default().usage().unwrap().limits.len(), 3);
        assert_eq!(StandInUsage::default().account().unwrap().email.as_deref(), Some("ada@example.com"));
    }

    #[test]
    fn the_stand_in_refuses_after_its_count() {
        let stand_in = StandInUsage { refuse_after: Some(1), ..StandInUsage::default() };
        assert!(stand_in.usage().is_ok());
        assert_eq!(stand_in.usage().unwrap_err(), UsageError::RateLimited);
        assert_eq!(stand_in.usage().unwrap_err(), UsageError::RateLimited);
    }
}
