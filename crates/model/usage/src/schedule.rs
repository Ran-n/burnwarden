/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.662669
+ Revised: 	2026/12/27 20:21:30.253149
*/

//! When to ask the usage service again.

use std::ops::RangeInclusive;
use std::time::Duration;

use crate::UsageError;

/// Minutes between refreshes the user may choose. The service allows about one read every two
/// minutes, so anything close to that only collects refusals.
pub const REFRESH_MINUTES_RANGE: RangeInclusive<u32> = 5..=60;
/// The longest wait after the service asked to slow down.
pub const MAX_BACKOFF: Duration = Duration::from_secs(60 * 60);

/// The longest wait after the service couldn't be reached: a refresh made as the computer wakes
/// often comes before its network is back.
pub const MAX_WAIT_UNREACHED: Duration = Duration::from_secs(5 * 60);

/// Doublings past this many add nothing: 2^16 minutes is far past [`MAX_BACKOFF`].
const MAX_DOUBLINGS: u32 = 16;

/// The wait before the next refresh: the chosen interval, doubled for each refusal in a row
/// after the service asked to slow down (capped at [`MAX_BACKOFF`]), or five minutes at most when it
/// couldn't be reached.
pub fn next_refresh_in(minutes: u32, last: Option<&UsageError>, refusals_in_a_row: u32) -> Duration {
    let minutes = minutes.clamp(*REFRESH_MINUTES_RANGE.start(), *REFRESH_MINUTES_RANGE.end());
    let interval = Duration::from_secs(u64::from(minutes) * 60);
    match last {
        Some(UsageError::RateLimited) => {
            let doubling = 2u32.saturating_pow(refusals_in_a_row.min(MAX_DOUBLINGS));
            interval.saturating_mul(doubling).min(MAX_BACKOFF).max(interval)
        }
        Some(UsageError::Unreachable(_)) => interval.min(MAX_WAIT_UNREACHED),
        _ => interval,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIVE_MINUTES: Duration = Duration::from_secs(300);

    #[test]
    fn success_and_other_failures_wait_the_chosen_interval() {
        assert_eq!(next_refresh_in(5, None, 0), FIVE_MINUTES);
        assert_eq!(next_refresh_in(5, Some(&UsageError::SignedOut), 3), FIVE_MINUTES);
    }

    #[test]
    fn a_refusal_doubles_the_wait_up_to_an_hour() {
        let limited = Some(&UsageError::RateLimited);
        assert_eq!(next_refresh_in(5, limited, 1), FIVE_MINUTES * 2);
        assert_eq!(next_refresh_in(5, limited, 2), FIVE_MINUTES * 4);
        assert_eq!(next_refresh_in(5, limited, 40), MAX_BACKOFF);
    }

    #[test]
    fn a_service_not_reached_is_asked_again_within_five_minutes() {
        let unreached = UsageError::Unreachable(network::HttpError::Timeout);
        assert_eq!(next_refresh_in(60, Some(&unreached), 0), FIVE_MINUTES);
        assert_eq!(next_refresh_in(5, Some(&unreached), 0), FIVE_MINUTES);
    }

    #[test]
    fn an_interval_outside_the_range_is_brought_into_it() {
        assert_eq!(next_refresh_in(1, None, 0), FIVE_MINUTES);
        assert_eq!(next_refresh_in(999, None, 0), Duration::from_secs(3600));
    }
}
