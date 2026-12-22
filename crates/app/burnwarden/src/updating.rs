/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.520616
+ Revised: 	2026/12/22 19:55:45.827984
*/

//! The updater's concrete pieces: HTTPS straight out, the program swap (in replacer.rs) or, for an
//! installed copy, its installer (in setup.rs), the administrator's run (in helper.rs), the Windows
//! installed-app record, and the start-up chores (finishing an older version's update in refresh.rs).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use network::{HttpClient, HttpOptions, UreqHttp};
use update::signature::trusted_keys;
use update::{Form, Reopen, Replacer, SourceUrls};
use updates_ui::{HttpFactory, Purpose, UpdateServices};

use crate::cli::StartMode;
use crate::paths::AppPaths;

mod helper;
mod record;
mod refresh;
mod replacer;
mod setup;

pub use helper::replace_installed;

use record::WindowsRecord;
use refresh::Refresh;
use replacer::{MoveOnto, SelfReplace};
use setup::RunSetup;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// A backstop only: the download enforces its own 30-minute and stall limits.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(31 * 60);

/// Whether the updater checks on its own; never under the test driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomaticChecks {
    Allowed,
    Never,
}

/// Which URLs a client accepts: plain HTTP only for the debug override's local test server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Schemes {
    HttpsOnly,
    PlainAllowed,
}

pub fn services(paths: &AppPaths, checks: AutomaticChecks) -> UpdateServices {
    let scratch = update::overrides::value(update::overrides::REPLACE_VAR).map(PathBuf::from);
    let program = scratch.clone().unwrap_or_else(|| {
        std::env::current_exe().unwrap_or_else(|error| {
            tracing::warn!(
                target: "burnwarden::update", %error, "the program's own path is unknown; updates are refused"
            );
            PathBuf::new()
        })
    });
    let download_folder = update::download_folder(&paths.cache);
    let installed = scratch.is_none().then(|| installed_folder(&program)).flatten();
    let form = if installed.is_some() { Form::Setup } else { Form::Portable };
    let replacer: Arc<dyn Replacer> = match (scratch, installed) {
        (Some(target), _) => Arc::new(MoveOnto { target }),
        (None, Some(folder)) => Arc::new(RunSetup::new(folder, download_folder.clone())),
        (None, None) => Arc::new(SelfReplace {
            program: program.clone(),
            run: desktop::run_elevated,
            schedule: desktop::schedule_removal,
        }),
    };
    let sources = SourceUrls::current();
    UpdateServices {
        http_for: http_factory(if sources.overridden { Schemes::PlainAllowed } else { Schemes::HttpsOnly }),
        sources,
        keys: trusted_keys(),
        build: update::build(),
        form,
        failed_setup: setup::failed_setup(
            &download_folder,
            &setup::Now { running: &update::current_version(), record_is_current: &|| record_is_current(&program) },
        ),
        current: update::current_version(),
        download_folder,
        replacer,
        program,
        automatic_checks: checks == AutomaticChecks::Allowed,
    }
}

/// Whether the installed-app record names this program's folder and the running version. A
/// record that can't be read, or that names another folder (this is a portable copy, and the note
/// is the installed copy's), doesn't.
fn record_is_current(program: &Path) -> bool {
    let Some(folder) = program.parent() else { return false };
    let record = WindowsRecord::per_user();
    let answer = update::is_installed_copy(&record, folder).and_then(|installed| {
        Ok(installed && !update::is_behind_its_program(&record, folder, &update::current_version())?)
    });
    answer.unwrap_or_else(|error| {
        tracing::warn!(target: "burnwarden::update", %error, "the installed-app record couldn't be read");
        false
    })
}

/// The program's folder when it is the copy the installer put in place.
fn installed_folder(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    match update::is_installed_copy(&WindowsRecord::per_user(), folder) {
        Ok(installed) => installed.then(|| folder.to_owned()),
        Err(error) => {
            tracing::warn!(target: "burnwarden::update", %error, "the installed-app record couldn't be read; updating as a portable copy");
            None
        }
    }
}

/// A client per purpose, each with its own time limit.
fn http_factory(schemes: Schemes) -> HttpFactory {
    Arc::new(move |purpose: Purpose| {
        let options = HttpOptions {
            user_agent: crate::composition::USER_AGENT.to_owned(),
            connect_timeout: CONNECT_TIMEOUT,
            total_timeout: Some(match purpose {
                Purpose::Check => CHECK_TIMEOUT,
                Purpose::Download => DOWNLOAD_TIMEOUT,
            }),
            https_only: schemes == Schemes::HttpsOnly,
        };
        let http: Arc<dyn HttpClient> = Arc::new(UreqHttp::new(&options));
        Ok(http)
    })
}

/// Clears old downloads and leftover copies beside the program, finishes an update an older
/// version made (once), and corrects the installed-app record, off the UI thread.
pub fn start_up_chores(services: &UpdateServices, start: StartMode, checks: AutomaticChecks) {
    let services = services.clone();
    let spawned = std::thread::Builder::new().name("burnwarden-update-chores".to_owned()).spawn(move || {
        let deleted = update::clean_leftovers(&services.download_folder, std::time::SystemTime::now());
        if deleted > 0 {
            tracing::info!(target: "burnwarden::update", deleted, "old update downloads deleted");
        }
        let Some(program_folder) = services.program.parent() else { return };
        desktop::remove_leftovers(&services.program);
        let record = WindowsRecord::per_user();
        if checks == AutomaticChecks::Allowed
            && let Some(Refresh::Started | Refresh::NotFetched) =
                finish_older_update(&services, &record, program_folder, start)
        {
            return;
        }
        let version = services.current.clone();
        match update::sync_registration(&record, program_folder, &|| Ok(version.clone())) {
            Ok(outcome) => tracing::debug!(target: "burnwarden::update", ?outcome, "installed-app record checked"),
            Err(error) => tracing::warn!(target: "burnwarden::update", %error, "installed-app record not updated"),
        }
    });
    if let Err(error) = spawned {
        tracing::warn!(target: "burnwarden::update", %error, "could not start the update chores");
    }
}

/// When an older version's updater swapped only this installed program, runs this version's
/// setup once, which closes and reopens the app. `None` when there is nothing to finish.
fn finish_older_update(
    services: &UpdateServices,
    record: &WindowsRecord,
    folder: &Path,
    start: StartMode,
) -> Option<Refresh> {
    if services.build == update::Build::Source || refresh::was_tried(&services.download_folder, &services.current) {
        return None;
    }
    match update::is_behind_its_program(record, folder, &services.current) {
        Ok(true) => {}
        Ok(false) => return None,
        Err(error) => {
            tracing::warn!(target: "burnwarden::update", %error, "the installed-app record couldn't be read");
            return None;
        }
    }
    tracing::info!(target: "burnwarden::update", "an older updater replaced only the program; running this version's installer");
    let reopen = if start == StartMode::Tray { Reopen::Tray } else { Reopen::Window };
    let setup = RunSetup::new(folder.to_owned(), services.download_folder.clone());
    Some(refresh::run(services, &setup, reopen))
}

/// Starts the installed update once this copy has closed; hidden again when it was hidden. An
/// installed copy's setup starts the app itself when it ends.
/// Whether it started; a failure is logged here, and is the caller's to tell the user.
pub fn relaunch(replacer: &dyn Replacer, program: &Path, start: StartMode) -> bool {
    match replacer.restart(program, &start.arguments()) {
        Ok(()) => {
            tracing::info!(target: "burnwarden::update", "started the updated program");
            true
        }
        Err(error) => {
            tracing::error!(target: "burnwarden::update", %error, "the updated program couldn't be started");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relaunch_of_a_missing_program_is_reported_not_panicked() {
        struct Program;
        impl Replacer for Program {
            fn replace(&self, _: &dyn update::Staged) -> Result<(), update::InstallError> {
                Ok(())
            }
        }
        assert!(!relaunch(&Program, Path::new("does/not/exist.exe"), StartMode::Window));
    }
}
