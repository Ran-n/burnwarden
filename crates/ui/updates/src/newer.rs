/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.039885
+ Revised: 	2026/12/27 17:16:04.875509
*/

//! The watch for newer data. A loader raises `settings::NEWER_DATA` when it meets data from a newer
//! version; this polls the flag and starts a check at once, whatever the automatic setting, the
//! skipped version and the hidden offer. A failure only changes the Settings line, and the check is
//! made again after 1, 2, 4… minutes (`update::Backoff`), also whatever the automatic setting.

use std::time::Duration;

use gpui_kit::{Context, Task};
use settings::NEWER_DATA;
use update::Build;

use crate::checking::{CheckOrigin, CheckSlot, may_start_check};
use crate::model::now;
use crate::{Phase, Updater};

/// How often the flag is looked at.
const POLL: Duration = Duration::from_millis(500);

/// Whether newer data asks for a check, as read at one poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NewerCheck {
    /// The flag is up, or the wait after a failed check is over.
    Wanted,
    NotWanted,
}

/// Whether a check for newer data starts now: one is wanted, and a check could start.
pub(crate) fn newer_check_due(newer: NewerCheck, build: Build, slot: CheckSlot, phase: &Phase) -> bool {
    newer == NewerCheck::Wanted && may_start_check(slot, build, phase)
}

/// Polls the flag every [`POLL`] for as long as the updater lives.
pub(crate) fn watch(cx: &mut Context<Updater>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(POLL).await;
            if this.update(cx, |updater, cx| updater.newer_tick(cx)).is_err() {
                break;
            }
        }
    })
}

impl Updater {
    /// Clears the flag and checks when the check can start. A flag seen, or a wait that ended, while
    /// a check or a download runs stays as it is, so a later poll starts the check.
    fn newer_tick(&mut self, cx: &mut Context<Self>) {
        let slot = if self.checking { CheckSlot::Taken } else { CheckSlot::Free };
        let newer = self.newer_check();
        if newer_check_due(newer, self.services.build, slot, &self.phase) {
            NEWER_DATA.clear();
            tracing::info!(target: "burnwarden::update", "checking for newer data met earlier or just now");
            self.check_now(CheckOrigin::NewerData, cx);
        }
    }

    /// Whether newer data asks for a check now: just met, or its last check failed long enough ago.
    fn newer_check(&mut self) -> NewerCheck {
        let is_retry_due = self.newer_retry.as_mut().is_some_and(|wait| wait.time_left(now()).is_zero());
        if NEWER_DATA.is_raised() || is_retry_due { NewerCheck::Wanted } else { NewerCheck::NotWanted }
    }
}

#[cfg(test)]
mod tests {
    use update::Target;

    use super::*;
    use crate::Stage;

    const RELEASE: Build = Build::Release(Target::WindowsX86_64);

    #[test]
    fn a_raised_flag_checks_when_idle() {
        assert!(newer_check_due(NewerCheck::Wanted, RELEASE, CheckSlot::Free, &Phase::Idle));
    }

    #[test]
    fn no_flag_means_no_check() {
        assert!(!newer_check_due(NewerCheck::NotWanted, RELEASE, CheckSlot::Free, &Phase::Idle));
    }

    #[test]
    fn a_raised_flag_waits_for_a_running_check_or_download() {
        assert!(!newer_check_due(NewerCheck::Wanted, RELEASE, CheckSlot::Taken, &Phase::Idle));
        let downloading =
            Phase::Downloading { version: semver::Version::new(1, 2, 0), progress: None, stage: Stage::Fetching };
        assert!(!newer_check_due(NewerCheck::Wanted, RELEASE, CheckSlot::Free, &downloading));
    }

    #[test]
    fn a_source_build_never_checks_for_newer_data() {
        assert!(!newer_check_due(NewerCheck::Wanted, Build::Source, CheckSlot::Free, &Phase::Idle));
    }
}
