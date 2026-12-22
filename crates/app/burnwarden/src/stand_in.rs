/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.480322
+ Revised: 	2026/12/22 18:25:09.613464
*/

//! The usage the test driver's app shows: fixed figures from the repository's fixtures, with a
//! made-up account, so rendered tests never reach the internet or show a real person.

use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{DateTime, Utc};
use usage::{
    Account, LimitKind, LinkedOrg, Promotion, ReadPromotions, UsageError, UsageReport, UsageSource, parse_linked_org,
    parse_prepaid_balance, parse_profile, parse_promotions, parse_usage,
};

const USAGE: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/usage.json");
const PROFILE: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/profile.json");
const ACCOUNT: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/account.json");
const PREPAID: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/prepaid.json");
const FLAGS: &[u8] = include_bytes!("../../../model/usage/tests/fixtures/flags.json");

/// Set to `on`, the stand-in reports the holiday 2× promotion; unset, none.
pub const PROMOTION_VARIABLE: &str = "BURNWARDEN_UI_TEST_PROMOTION";

/// The moment the fixture was taken: 1 h 48 min before the session resets.
const NOW: &str = "2026-12-09T15:11:33Z";
/// Another fixed time for a case that needs one (RFC 3339), e.g. early in the session, where its
/// pace runs out before the reset.
pub const NOW_VARIABLE: &str = "BURNWARDEN_UI_TEST_NOW";

/// The driver's fixed time: [`NOW_VARIABLE`] when it is set, otherwise the fixture's.
pub fn now() -> DateTime<Utc> {
    let wanted = std::env::var(NOW_VARIABLE).ok();
    let parsed = wanted.as_deref().map(DateTime::parse_from_rfc3339);
    if let Some(Err(error)) = &parsed {
        tracing::error!(target: "burnwarden::driver", %error, "the test clock isn't RFC 3339; the fixture's time is used");
    }
    let fixed = parsed.and_then(Result::ok).unwrap_or_else(|| DateTime::parse_from_rfc3339(NOW).expect("a fixed time"));
    fixed.with_timezone(&Utc)
}

/// How many usage reads the stand-in answers before it refuses every later one as a service asking
/// to slow down would (a count), for the cases about a refusal. Unset: it never refuses.
pub const REFUSE_AFTER_VARIABLE: &str = "BURNWARDEN_UI_TEST_REFUSE_AFTER";

/// Which limit the stand-in shows used up, `session` or `weekly`, for the cases about the
/// countdown; `session-on-credits` also turns the extra-usage credits on. Unset: none.
pub const USED_UP_VARIABLE: &str = "BURNWARDEN_UI_TEST_USED_UP";

const ON_CREDITS: &str = "session-on-credits";

/// How many usage reads the stand-in answers before every later one finds Claude Code signed out (a
/// count), for the cases about a problem to show. Unset: never.
pub const SIGN_OUT_AFTER_VARIABLE: &str = "BURNWARDEN_UI_TEST_SIGN_OUT_AFTER";

#[derive(Default)]
pub struct StandInUsage {
    refuse_after: Option<u32>,
    sign_out_after: Option<u32>,
    used_up: Option<LimitKind>,
    has_credits: bool,
    reads: AtomicU32,
}

impl StandInUsage {
    /// The stand-in, behaving as the variables above say.
    pub fn from_env() -> Self {
        Self {
            refuse_after: count(REFUSE_AFTER_VARIABLE),
            sign_out_after: count(SIGN_OUT_AFTER_VARIABLE),
            used_up: used_up(),
            has_credits: std::env::var(USED_UP_VARIABLE).is_ok_and(|wanted| wanted == ON_CREDITS),
            ..Self::default()
        }
    }
}

/// The count `variable` holds; `None` when unset, or when it isn't one, which is logged.
fn count(variable: &str) -> Option<u32> {
    let wanted = std::env::var(variable).ok()?;
    let parsed = wanted.parse().ok();
    if parsed.is_none() {
        tracing::error!(target: "burnwarden::driver", variable, "not a number: the stand-in goes on without it");
    }
    parsed
}

fn used_up() -> Option<LimitKind> {
    match std::env::var(USED_UP_VARIABLE).ok()?.as_str() {
        "session" | ON_CREDITS => Some(LimitKind::Session),
        "weekly" => Some(LimitKind::Weekly),
        _ => {
            tracing::error!(target: "burnwarden::driver", "not a limit the stand-in knows: none is shown used up");
            None
        }
    }
}

impl UsageSource for StandInUsage {
    fn usage(&self) -> Result<UsageReport, UsageError> {
        let read = self.reads.fetch_add(1, Ordering::SeqCst);
        if self.refuse_after.is_some_and(|after| read >= after) {
            return Err(UsageError::RateLimited);
        }
        if self.sign_out_after.is_some_and(|after| read >= after) {
            return Err(UsageError::SignedOut);
        }
        let mut report = parse_usage(USAGE)?;
        for limit in report.limits.iter_mut().filter(|limit| Some(&limit.kind) == self.used_up.as_ref()) {
            limit.percent = 100.;
        }
        if let Some(credits) = report.credits.as_mut() {
            credits.is_enabled |= self.has_credits;
        }
        Ok(report)
    }

    fn account(&self) -> Result<Account, UsageError> {
        let balance = parse_prepaid_balance(PREPAID)?;
        let api_org = parse_linked_org(ACCOUNT)?.map(|org| LinkedOrg { balance, ..org });
        Ok(Account { api_org, ..parse_profile(PROFILE)? })
    }
}

impl ReadPromotions for StandInUsage {
    fn promotions(&self) -> Result<Vec<Promotion>, UsageError> {
        let is_on = std::env::var(PROMOTION_VARIABLE).is_ok_and(|wanted| wanted == "on");
        if is_on { parse_promotions(FLAGS) } else { Ok(Vec::new()) }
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

    #[test]
    fn the_stand_in_uses_up_the_limit_it_is_told_and_signs_out() {
        let stand_in = StandInUsage { used_up: Some(LimitKind::Weekly), ..StandInUsage::default() };
        let report = stand_in.usage().unwrap();
        assert_eq!(usage::lockout(&report).map(|lockout| lockout.limit.kind.clone()), Some(LimitKind::Weekly));
        let signed_out = StandInUsage { sign_out_after: Some(0), ..StandInUsage::default() };
        assert_eq!(signed_out.usage().unwrap_err(), UsageError::SignedOut);
    }
}
