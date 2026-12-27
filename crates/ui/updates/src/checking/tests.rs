/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 08:19:51.122320
+ Revised: 	2026/12/27 17:16:04.819143
*/

use semver::Version;
use update::Target;

use super::*;
use crate::Stage;

#[test]
fn a_check_starts_when_idle() {
    assert!(may_start_check(CheckSlot::Free, Build::Release(Target::WindowsX86_64), &Phase::Idle));
}

#[test]
fn a_check_waits_for_a_download() {
    let phase = Phase::Downloading { version: Version::new(1, 2, 0), progress: None, stage: Stage::Fetching };
    assert!(!may_start_check(CheckSlot::Free, Build::Release(Target::WindowsX86_64), &phase));
}

#[test]
fn a_check_waits_for_an_installed_update_to_restart() {
    let phase = Phase::Installed { version: Version::new(1, 2, 0) };
    assert!(!may_start_check(CheckSlot::Free, Build::Release(Target::WindowsX86_64), &phase));
}

#[test]
fn a_second_check_waits_for_the_first() {
    assert!(!may_start_check(CheckSlot::Taken, Build::Release(Target::WindowsX86_64), &Phase::Idle));
}

#[test]
fn a_source_build_never_checks() {
    assert!(!may_start_check(CheckSlot::Free, Build::Source, &Phase::Idle));
}

#[test]
fn a_failure_and_a_release_still_going_up_are_asked_about_sooner() {
    let version = Version::new(1, 2, 0);
    assert_eq!(outcome(&all_sources_failed(&ReleaseError::Crashed)), Outcome::Unsettled);
    assert_eq!(outcome(&Status::NoBuild(version.clone())), Outcome::Unsettled);
    assert_eq!(outcome(&Status::UpToDate), Outcome::Answered);
    assert_eq!(outcome(&Status::Skipped(version)), Outcome::Answered);
}

#[test]
fn a_check_for_newer_data_is_made_again_until_a_source_answers() {
    let failed = all_sources_failed(&ReleaseError::Crashed);
    let first = newer_retry(&failed, None, 1_000);
    assert_eq!(first, Some(Backoff::after_failure(None, 1_000)));
    assert_eq!(newer_retry(&failed, first, 1_060), Some(Backoff::after_failure(first, 1_060)));
    assert_eq!(newer_retry(&Status::UpToDate, first, 1_060), None);
    assert_eq!(newer_retry(&Status::NoBuild(Version::new(1, 2, 0)), first, 1_060), None);
}

#[test]
fn a_check_that_cannot_start_names_every_source() {
    let status = all_sources_failed(&ReleaseError::Crashed);
    let Status::Failed(reasons) = status else { panic!("not a failure") };
    let names: Vec<&str> = reasons.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["GitHub", "GitLab"]);
}

#[test]
fn an_answer_is_stale_when_skip_or_stop_skipping_came_while_it_ran() {
    let version = Version::new(1, 2, 0);
    // Skip pressed during the check, and Stop skipping pressed during one.
    assert!(is_stale(None, Some(&version)));
    assert!(is_stale(Some(&version), None));
    assert!(!is_stale(Some(&version), Some(&version)));
    assert!(!is_stale(None, None));
}
