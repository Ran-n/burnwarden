/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.745534
+ Revised: 	2026/12/27 17:16:04.791661
*/

//! The schedule and the check itself.

use std::time::Duration;

use gpui_kit::{App, Context};
use semver::Version;
use update::{Backoff, Build, Outcome, ReleaseError, Status, Want, check, forge_sources};

use crate::model::now;
use crate::{Phase, Problem, Purpose, Updater, worker};

const LOG: &str = "burnwarden::update";
/// The longest the timer sleeps before it reads the clock again: a computer's sleep doesn't count in
/// a timer, so one long wait would end late by as much.
const CLOCK_LOOK: Duration = Duration::from_secs(15);

/// The status when no source could be asked: every source is named with the same reason.
fn all_sources_failed(reason: &ReleaseError) -> Status {
    Status::Failed(["GitHub", "GitLab"].map(|name| (name.to_owned(), reason.clone())).to_vec())
}

/// A check starts only when none is running and the phase is idle: a download owns the updater's
/// work until it ends, and a check started then would be refused by the user's own button anyway.
pub(crate) fn may_start_check(slot: CheckSlot, build: Build, phase: &Phase) -> bool {
    slot == CheckSlot::Free && build != Build::Source && *phase == Phase::Idle
}

/// Whether a check is already running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckSlot {
    Free,
    Taken,
}

/// Who asked for a check: only a check the user asked for shows its failure in the banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckOrigin {
    User,
    Timer,
    /// Newer data was met: checks at once, ignoring the skipped and the hidden version.
    NewerData,
}

/// The "Check for updates automatically" switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoCheck {
    On,
    Off,
}

impl Updater {
    /// The automatic check, unless the schedule changed since its timer was armed.
    fn check_if_current(&mut self, generation: u64, cx: &mut Context<Self>) {
        if self.generation == generation {
            self.check_now(CheckOrigin::Timer, cx);
        }
    }

    /// Arms the next automatic check; any earlier timer stops counting. None is armed while a failed
    /// check for newer data waits to be made again: that one goes by its own waits (`newer`).
    pub(crate) fn schedule(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let is_wanted = self.session.read(cx).settings().updates.check_automatically;
        if !self.services.automatic_checks || !is_wanted || self.is_source_build() || self.newer_retry.is_some() {
            self.timer = None;
            return;
        }
        self.timer = Some(cx.spawn(async move |this, cx| {
            while let Ok(Some(left)) = this.update(cx, |updater, _| updater.wait_left()) {
                cx.background_executor().timer(left.min(CLOCK_LOOK)).await;
            }
            if this.update(cx, |updater, cx| updater.check_if_current(generation, cx)).is_err() {
                tracing::debug!(target: LOG, "window closed before the check was due");
            }
        }));
    }

    /// How long the automatic check still waits; `None` once it is due.
    fn wait_left(&mut self) -> Option<Duration> {
        Some(self.next_check.time_left(now())).filter(|left| !left.is_zero())
    }

    pub fn set_check_automatically(&mut self, choice: AutoCheck, cx: &mut Context<Self>) {
        let on = choice == AutoCheck::On;
        self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.check_automatically = on, cx));
        self.schedule(cx);
    }

    /// Asks every source on the updater's own thread. Refused while a check or a download is
    /// under way, so the one a user sees is never replaced.
    pub fn check_now(&mut self, origin: CheckOrigin, cx: &mut Context<Self>) {
        let slot = if self.checking { CheckSlot::Taken } else { CheckSlot::Free };
        if !may_start_check(slot, self.services.build, &self.phase) {
            tracing::info!(target: LOG, ?origin, "a check was asked while another or a download ran; not started");
            return;
        }
        let skipped = self.skipped_for(origin, cx);
        let http = match (self.services.http_for)(Purpose::Check) {
            Ok(http) => http,
            Err(error) => return self.finish_check(all_sources_failed(&ReleaseError::Http(error)), origin, cx),
        };
        let sources = forge_sources(http, &self.services.sources);
        let want = Want { build: self.services.build, form: self.services.form };
        let current = self.services.current.clone();
        let spawned = worker::spawn("burnwarden-update", move |sender| {
            worker::tell(&sender, check(want, &current, skipped.as_ref(), &sources));
        });
        let receiver = match spawned {
            Ok((_, receiver)) => receiver,
            Err(error) => {
                tracing::error!(target: LOG, %error, "could not start the check");
                return self.finish_check(all_sources_failed(&ReleaseError::Crashed), origin, cx);
            }
        };
        self.checking = true;
        cx.notify();
        // A check still running at quit is abandoned with the window: it only reads.
        self.check_work = Some(cx.spawn(async move |this, cx| {
            let status = worker::next_batch(&receiver, cx).await.and_then(|mut batch| batch.pop());
            let status = status.unwrap_or_else(|| all_sources_failed(&ReleaseError::Crashed));
            let applied = this.update(cx, |updater, cx| updater.finish_check(status, origin, cx));
            if applied.is_err() {
                tracing::debug!(target: LOG, "window closed before the check finished");
            }
        }));
    }

    fn finish_check(&mut self, status: Status, origin: CheckOrigin, cx: &mut Context<Self>) {
        self.checking = false;
        // Newer data ignores the skipped version, so its answer holds whatever was pressed.
        if origin != CheckOrigin::NewerData && is_stale(self.asked_skipping.as_ref(), self.skipped_now(cx).as_ref()) {
            // Skip or Stop skipping was pressed while it ran, whatever came of it: its answer was
            // made with the old choice, so it is asked again at once, by the same asker. The timer
            // is armed first, in case that check is refused.
            tracing::info!(target: LOG, "the skipped version changed during the check; checking again");
            self.schedule(cx);
            return self.check_now(origin, cx);
        }
        // Only a newer-data check that answered settles it; any other check leaves it pending.
        if origin == CheckOrigin::NewerData {
            self.newer_retry = newer_retry(&status, self.newer_retry, now());
        }
        self.next_check.check_ended(outcome(&status), now());
        match status {
            Status::Failed(reasons) => {
                tracing::warn!(target: LOG, ?reasons, "update check failed");
                if origin == CheckOrigin::User {
                    self.problem = Some(Problem::CheckFailed(reasons.clone()));
                }
                // A failed check never removes an offer already known.
                if !matches!(self.status, Some(Status::Available(_) | Status::Skipped(_) | Status::NoBuild(_))) {
                    self.status = Some(Status::Failed(reasons));
                }
            }
            status => {
                tracing::info!(target: LOG, ?status, "update check finished");
                if matches!(self.problem, Some(Problem::CheckFailed(_))) {
                    self.problem = None;
                }
                self.status = Some(status);
                // The session's clock, as the line that shows it reads (the same as `now` but in tests).
                let at = self.session.read(cx).now().timestamp();
                self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.last_check = Some(at), cx));
            }
        }
        self.schedule(cx);
        cx.notify();
    }

    /// The skipped version a check asks with, noted to tell whether it changes while the check runs.
    /// Newer data ignores a skipped version, and un-hides a dismissed offer, so it is shown.
    fn skipped_for(&mut self, origin: CheckOrigin, cx: &App) -> Option<Version> {
        self.asked_skipping = self.skipped_now(cx);
        if origin == CheckOrigin::NewerData {
            self.dismissed = None;
            return None;
        }
        self.asked_skipping.clone()
    }

    /// The version the settings say is skipped now.
    fn skipped_now(&self, cx: &App) -> Option<Version> {
        self.session.read(cx).settings().updates.skipped().and_then(|text| Version::parse(text).ok())
    }

    /// Quiet about this version (and older ones) until a newer one comes out.
    pub fn skip(&mut self, version: Version, cx: &mut Context<Self>) {
        let text = version.to_string();
        self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.skipped_version = Some(text), cx));
        if matches!(&self.status, Some(Status::Available(offer)) if offer.release.version == version) {
            self.status = Some(Status::Skipped(version));
        }
        cx.notify();
    }

    /// Offers the skipped version again and checks at once. The line that it is skipped goes now:
    /// a check that fails would leave it there, with no button to undo it.
    pub fn stop_skipping(&mut self, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| session.update_settings(|s| s.updates.skipped_version = None, cx));
        if matches!(self.status, Some(Status::Skipped(_))) {
            self.status = None;
        }
        self.check_now(CheckOrigin::User, cx);
    }
}

/// What a check's status means for the next one: a failure, or a release still going up, is asked
/// about again sooner.
fn outcome(status: &Status) -> Outcome {
    match status {
        Status::Failed(_) | Status::NoBuild(_) => Outcome::Unsettled,
        _ => Outcome::Answered,
    }
}

/// The wait before a check for newer data is made again, `previous` being the one before it; `None`
/// once a source answered.
fn newer_retry(status: &Status, previous: Option<Backoff>, now: i64) -> Option<Backoff> {
    matches!(status, Status::Failed(_)).then(|| Backoff::after_failure(previous, now))
}

/// Whether a check's answer was made while the skipped version was another than it is now.
fn is_stale(asked: Option<&Version>, now: Option<&Version>) -> bool {
    asked != now
}

#[cfg(test)]
mod tests;
