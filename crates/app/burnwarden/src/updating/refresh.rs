/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:48.947728
+ Revised: 	2026/12/24 21:30:04.835222
*/

//! Finishing an update an older version made. Up to 0.5.0 the updater swapped only the program,
//! so an installed copy it updated still has the old version's shortcuts and uninstaller. On the
//! first start after such an update, the app fetches its own version's setup, verified like any
//! update, and runs it once: the setup closes the app, renews everything, and reopens it.

use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use update::{DownloadJob, Form, Limits, Reopen, Replacer, RunningCopy, Want, Watch};
use updates_ui::{Purpose, UpdateServices};

use super::setup::RunSetup;

const LOG: &str = "burnwarden::update";
/// Says which version's refresh was tried, so a setup that fails isn't retried at every start.
const TRIED_NOTE: &str = "burnwarden-refresh-tried.txt";

/// Whether this version's refresh was already tried.
pub fn was_tried(updates: &Path, version: &semver::Version) -> bool {
    std::fs::read_to_string(updates.join(TRIED_NOTE)).is_ok_and(|text| text.trim() == version.to_string())
}

/// How a refresh went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refresh {
    /// The setup runs; it closes and reopens the app and writes the record.
    Started,
    /// The setup couldn't be fetched (offline, a forge down, the latest release is another
    /// version): the record is left behind, so the next start tries again.
    NotFetched,
    /// The setup was fetched but couldn't be started; it isn't tried again for this version.
    NotStarted,
}

/// Fetches this version's setup and starts it; every failure is logged.
pub fn run(services: &UpdateServices, setup: &RunSetup, reopen: Reopen) -> Refresh {
    if let Err(error) = fetch_and_keep(services, setup) {
        tracing::warn!(target: LOG, %error, "this version's installer couldn't be fetched; tried again at the next start");
        return Refresh::NotFetched;
    }
    // Before the setup runs: one that fails then isn't run again at every start.
    let note = services.download_folder.join(TRIED_NOTE);
    let written = desktop::create_fresh(&note).and_then(|mut file| write!(file, "{}", services.current));
    if let Err(error) = written {
        tracing::warn!(target: LOG, %error, "the refresh's note couldn't be written; the installer isn't started");
        return Refresh::NotStarted;
    }
    match setup.start(reopen, RunningCopy::CloseIt, &services.program) {
        Ok(()) => Refresh::Started,
        Err(error) => {
            tracing::warn!(target: LOG, %error, "the installer couldn't be started");
            Refresh::NotStarted
        }
    }
}

fn fetch_and_keep(services: &UpdateServices, setup: &RunSetup) -> Result<(), String> {
    let want = Want { build: services.build, form: Form::Setup };
    let check = (services.http_for)(Purpose::Check).map_err(|error| error.to_string())?;
    let sources = update::forge_sources(check, &services.sources);
    let offer = update::own_release(want, &services.current, &sources)
        .ok_or_else(|| "no source has this version's installer".to_owned())?;
    let http = (services.http_for)(Purpose::Download).map_err(|error| error.to_string())?;
    let job = DownloadJob { http: &*http, offer: &offer, keys: &services.keys, folder: &services.download_folder };
    let never = AtomicBool::new(false);
    let file = update::download(job, Watch { limits: Limits::default(), cancel: &never }, &mut |_| {})
        .map_err(|error| error.to_string())?;
    setup.replace(&file).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refresh_is_tried_once_per_version() {
        let updates = tempfile::tempdir().unwrap();
        let version = semver::Version::new(0, 5, 1);
        assert!(!was_tried(updates.path(), &version));
        std::fs::write(updates.path().join(TRIED_NOTE), "0.5.1\n").unwrap();
        assert!(was_tried(updates.path(), &version));
        assert!(!was_tried(updates.path(), &semver::Version::new(0, 5, 2)), "a later version tries again");
    }
}
