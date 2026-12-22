/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:47:12.040032
+ Revised: 	2026/12/22 18:25:10.241792
*/

//! Limit resets the plan grants (`cedar_ember` in the usage answer): each wipes the usage of some
//! limits once, on request, until it ends. BurnWarden shows them and says when
//! one can be used ([`next_usable`]); using it is done on claude.ai (design decision D21).

use chrono::{DateTime, Utc};

/// One grant of resets, as the service names and counts it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResetGrant {
    /// The service's id for the grant, sent back to use it; `None` from an answer without one.
    pub id: Option<String>,
    /// The service's English description ("One full limit reset (November 2026)").
    pub label: String,
    pub left: u32,
    /// How many the grant gave; `None` when the answer doesn't say, or says fewer than are left.
    pub total: Option<u32>,
    /// When unused resets of this grant lapse.
    pub ends_at: Option<DateTime<Utc>>,
    /// Whether the service says it can be used right now.
    pub usable_now: bool,
}

impl ResetGrant {
    pub fn is_used_up(&self) -> bool {
        self.left == 0
    }
}

/// The grant a reset can be used from now: the one the service names as next, while it says it is
/// usable and has one left. The service takes them in its own order (it refuses any other), so
/// no other is offered.
pub fn next_usable<'a>(grants: &'a [ResetGrant], next_id: Option<&str>) -> Option<&'a ResetGrant> {
    let next_id = next_id?;
    grants.iter().find(|grant| grant.id.as_deref() == Some(next_id) && grant.usable_now && grant.left > 0)
}

/// Every reset still usable across the grants. Saturates rather than overflowing: the service
/// counts are untrusted input, and a display total must never panic or wrap.
pub fn resets_left(grants: &[ResetGrant]) -> u32 {
    grants.iter().fold(0u32, |sum, grant| sum.saturating_add(grant.left))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant(left: u32) -> ResetGrant {
        ResetGrant { label: "Reset".to_owned(), left, total: Some(1), ..ResetGrant::default() }
    }

    fn usable(id: &str, left: u32) -> ResetGrant {
        ResetGrant { id: Some(id.to_owned()), usable_now: true, ..grant(left) }
    }

    #[test]
    fn only_the_next_grant_is_offered_while_usable() {
        let grants = [usable("a", 1), usable("b", 1)];
        assert_eq!(next_usable(&grants, Some("b")).and_then(|grant| grant.id.as_deref()), Some("b"));
        assert_eq!(next_usable(&grants, None), None);
        assert_eq!(next_usable(&grants, Some("c")), None);
    }

    #[test]
    fn a_next_grant_not_usable_or_used_up_is_not_offered() {
        let not_now = ResetGrant { usable_now: false, ..usable("a", 1) };
        assert_eq!(next_usable(&[not_now], Some("a")), None);
        assert_eq!(next_usable(&[usable("a", 0)], Some("a")), None);
    }

    #[test]
    fn two_grants_at_the_maximum_saturate_instead_of_overflowing() {
        let grants = [grant(u32::MAX), grant(u32::MAX)];
        assert_eq!(resets_left(&grants), u32::MAX);
    }

    #[test]
    fn resets_left_add_up_and_used_grants_say_so() {
        let grants = [grant(0), grant(1), grant(1)];
        assert_eq!(resets_left(&grants), 2);
        assert!(grants[0].is_used_up());
        assert!(!grants[1].is_used_up());
    }
}
