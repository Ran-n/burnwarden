/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.941098
+ Revised: 	2026/12/27 20:21:32.897372
*/

//! Settings › Updates: the version, the status line, and the controls (none on a source build).

use chrono::DateTime;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Disableable};
use gpui_kit::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};
use session::Session;
use settings::Language;
use ui::{Text, page_button, tr, tr_with};
use update::Status;

use crate::stages::cancel_applies;
use crate::words::{checked_when, status_line};
use crate::{AutoCheck, CheckOrigin, Phase, Updater};

pub fn render(updater: &Entity<Updater>, language: Language, cx: &App) -> AnyElement {
    let state = updater.read(cx);
    let muted = cx.theme().muted_foreground;
    let version = div().text_sm().child(ui::read("version", state.version_line(language)));
    let column = div().flex().flex_col().gap_2().child(version);
    if state.is_source_build() {
        let line = status_line(language, Some(&Status::SourceBuild), "");
        return column.child(div().text_sm().text_color(muted).child(ui::read("update-line", line))).into_any_element();
    }
    let session = state.session.read(cx);
    let preferences = session.settings().updates.clone();
    let checked = local_check_time(session, preferences.last_check);
    let is_unchecked = checked.is_none() && state.status().is_none() && !state.is_checking();
    let checked = checked_when(language, checked, session.local(session.now()));
    let line =
        if is_unchecked { tr(language, Text::UpdateNotChecked).to_owned() } else { line(state, language, &checked) };
    let toggler = updater.clone();
    column
        .child(div().text_sm().text_color(muted).child(ui::read("update-line", line)))
        .child(
            Switch::new("update-auto")
                .checked(preferences.check_automatically)
                .label(tr(language, Text::UpdateCheckAutomatically))
                .on_click(move |&on, _, cx| {
                    let choice = if on { AutoCheck::On } else { AutoCheck::Off };
                    toggler.update(cx, |u, cx| u.set_check_automatically(choice, cx));
                }),
        )
        .child(div().flex().flex_wrap().gap_2().children(controls(updater, language, preferences.skipped(), cx)))
        .into_any_element()
}

/// The last successful check as the session's clock shows it; `None` before any.
fn local_check_time(session: &Session, last_check: Option<i64>) -> Option<chrono::DateTime<chrono::FixedOffset>> {
    last_check.and_then(|at| DateTime::from_timestamp(at, 0)).map(|at| session.local(at))
}

/// "Checking…" or what the last check found, with the time it was made (`checked`).
fn line(state: &Updater, language: Language, checked: &str) -> String {
    if state.is_checking() {
        return tr(language, Text::UpdateChecking).to_owned();
    }
    status_line(language, state.status(), checked)
}

fn controls(updater: &Entity<Updater>, language: Language, skipped: Option<&str>, cx: &App) -> Vec<AnyElement> {
    let state = updater.read(cx);
    // A download, or an update waiting for its restart, owns the updater: a check started now
    // would be refused, so the button waits.
    let is_busy = *state.phase() != Phase::Idle;
    let check = check_now(updater, language).disabled(state.is_checking() || is_busy);
    let mut controls = vec![check.into_any_element()];
    // One this copy has caught up with can't be offered again.
    let skipped = skipped.filter(|skipped| is_ahead(skipped, &state.services.current));
    controls.extend(skipped.map(|skipped| stop_skipping(updater, language, skipped)));
    if cancel_applies(state.phase()) {
        controls.push(crate::banner::cancel(updater, language));
    } else if matches!((state.phase(), state.status()), (Phase::Idle, Some(Status::Available(_)))) {
        controls.push(install(updater, language));
    }
    controls
}

/// Whether the skipped version is newer than the running one; one that isn't a version counts, so it
/// can be cleared.
fn is_ahead(skipped: &str, current: &semver::Version) -> bool {
    semver::Version::parse(skipped).map_or(true, |skipped| skipped > *current)
}

fn check_now(updater: &Entity<Updater>, language: Language) -> Button {
    let updater = updater.clone();
    page_button("update-check", tr(language, Text::UpdateCheckNow))
        .outline()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.check_now(CheckOrigin::User, cx)))
}

fn stop_skipping(updater: &Entity<Updater>, language: Language, skipped: &str) -> AnyElement {
    let updater = updater.clone();
    page_button("update-unskip", tr_with(language, Text::UpdateStopSkipping, &[skipped]))
        .ghost()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.stop_skipping(cx)))
        .into_any_element()
}

fn install(updater: &Entity<Updater>, language: Language) -> AnyElement {
    let updater = updater.clone();
    page_button("update-install-settings", tr(language, Text::UpdateAndRestart))
        .primary()
        .on_click(move |_, _, cx| updater.update(cx, |u, cx| u.update_and_restart(cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skipped_version_is_left_behind_once_this_one_reaches_it() {
        let current = semver::Version::new(1, 3, 0);
        assert!(is_ahead("1.4.0", &current) && is_ahead("odd", &current));
        assert!(!is_ahead("1.3.0", &current) && !is_ahead("1.2.0", &current));
    }
}
