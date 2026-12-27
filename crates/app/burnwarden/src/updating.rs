/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.520616
+ Revised: 	2026/12/27 20:21:29.062308
*/

//! The updater's concrete pieces: HTTPS straight out, the program swap (in replacer.rs) or, for an
//! installed copy, its installer (in setup.rs), the administrator's run (in helper.rs), the Windows
//! installed-app record, and the start-up chores (finishing an older version's update in refresh.rs).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use network::{HttpClient, HttpOptions, UreqHttp};
use update::signature::trusted_keys;
use update::{Form, InstalledFor, Reopen, Replacer, SourceUrls};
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
/// A backstop only: the download enforces its own 30-minute and stall limits, and gives up a request
/// that isn't answered.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(31 * 60);

/// Whether the updater checks on its own; under the test driver only when a test asks for it.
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
    let installed = scratch.is_none().then(|| installed_copy(&program)).flatten();
    // The scratch program tests update stands for one user's installed copy where a setup's note is read.
    let whom = if scratch.is_some() { Some(InstalledFor::OneUser) } else { installed };
    let form = if installed.is_some() { Form::Setup } else { Form::Portable };
    let replacer = replacer(scratch, installed, &program, &download_folder);
    let sources = SourceUrls::current();
    UpdateServices {
        http_for: http_factory(if sources.overridden { Schemes::PlainAllowed } else { Schemes::HttpsOnly }),
        sources,
        keys: trusted_keys(),
        build: update::build(),
        form,
        failed_setup: setup::failed_setup(
            &download_folder,
            &setup::Now {
                running: &update::current_version(),
                record_is_current: &|| record_is_current(&program),
                installed: program.parent().zip(whom),
            },
        ),
        current: update::current_version(),
        shown_version: if crate::driver::is_active() {
            "0.0.0".to_owned()
        } else {
            update::current_version().to_string()
        },
        download_folder,
        replacer,
        program,
        automatic_checks: checks == AutomaticChecks::Allowed,
    }
}

/// The scratch file in tests, the installer for an installed copy, else the program's own swap.
fn replacer(
    scratch: Option<PathBuf>,
    installed: Option<InstalledFor>,
    program: &Path,
    downloads: &Path,
) -> Arc<dyn Replacer> {
    let program = program.to_owned();
    match (scratch, installed) {
        (Some(target), _) => Arc::new(MoveOnto { target }),
        (None, Some(whom)) => Arc::new(RunSetup::new(program, whom, downloads.to_owned())),
        (None, None) => {
            Arc::new(SelfReplace { program, run: desktop::run_elevated, schedule: desktop::schedule_removal })
        }
    }
}

/// Whether the installed-app record names this program's folder and the running version. A
/// record that can't be read, or that names another folder (this is a portable copy, and the note
/// is the installed copy's), doesn't.
fn record_is_current(program: &Path) -> bool {
    let Some(folder) = program.parent() else { return false };
    let record = match installed_copy(program) {
        Some(InstalledFor::AllUsers) => WindowsRecord::all_users(),
        _ => WindowsRecord::per_user(),
    };
    let answer = update::is_installed_copy(&record, folder).and_then(|installed| {
        Ok(installed && !update::is_behind_its_program(&record, folder, &update::current_version())?)
    });
    answer.unwrap_or_else(|error| {
        tracing::warn!(target: "burnwarden::update", %error, "the installed-app record couldn't be read");
        false
    })
}

/// Whom the program is installed for, when it is the copy the installer put in place. This, not whether its folder
/// can be written, decides how it updates: an all-users copy always through the administrator's run.
fn installed_copy(program: &Path) -> Option<InstalledFor> {
    update::installed_for(program.parent()?, &WindowsRecord::per_user(), &WindowsRecord::all_users())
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
/// setup once, which closes and reopens the app. `None` when there is nothing to finish. Only a
/// per-user copy can need it: the versions whose updater did that had no all-users installer.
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
    let setup = RunSetup::new(services.program.clone(), InstalledFor::OneUser, services.download_folder.clone());
    Some(refresh::run(services, &setup, reopen))
}

/// How starting an installed update went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relaunch {
    Started,
    /// The setup couldn't start, so nothing was updated: this copy was opened again instead.
    Reopened,
    /// Nothing runs: the user has to start the app.
    Failed,
}

/// Starts the installed update once this copy has closed; hidden again when it was hidden. An
/// installed copy's setup starts the app itself when it ends. One that can't start installed nothing, so this copy
/// opens again. (An all-users copy's setup was started before this copy began to close.)
/// A failure is logged here, and is the caller's to tell the user.
pub fn relaunch(replacer: &dyn Replacer, program: &Path, start: StartMode) -> Relaunch {
    let arguments = start.arguments();
    let Err(error) = replacer.restart(program, &arguments) else {
        tracing::info!(target: "burnwarden::update", "started the updated program");
        return Relaunch::Started;
    };
    tracing::error!(target: "burnwarden::update", %error, "the updated program couldn't be started");
    if !replacer.installs_on_restart() {
        return Relaunch::Failed;
    }
    match replacer.reopen(program, &arguments) {
        Ok(()) => Relaunch::Reopened,
        Err(error) => {
            tracing::error!(target: "burnwarden::update", %error, "this copy couldn't be opened again");
            Relaunch::Failed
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
        assert_eq!(relaunch(&Program, Path::new("does/not/exist.exe"), StartMode::Window), Relaunch::Failed);
    }

    /// An installed copy whose setup never starts.
    struct SetupRefused {
        reopens: bool,
        reopened: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl Replacer for SetupRefused {
        fn replace(&self, _: &dyn update::Staged) -> Result<(), update::InstallError> {
            Ok(())
        }

        fn restart(&self, _: &Path, _: &[String]) -> std::io::Result<()> {
            Err(std::io::Error::other("the setup is gone"))
        }

        fn installs_on_restart(&self) -> bool {
            true
        }

        fn reopen(&self, _: &Path, arguments: &[String]) -> std::io::Result<()> {
            self.reopened.lock().unwrap().push(arguments.to_vec());
            if self.reopens { Ok(()) } else { Err(std::io::Error::other("gone")) }
        }
    }

    #[test]
    fn a_setup_that_cannot_start_opens_this_copy_again_as_it_was() {
        for (reopens, outcome) in [(true, Relaunch::Reopened), (false, Relaunch::Failed)] {
            let refused = SetupRefused { reopens, reopened: std::sync::Mutex::default() };
            assert_eq!(relaunch(&refused, Path::new("burnwarden.exe"), StartMode::Tray), outcome);
            assert_eq!(*refused.reopened.lock().unwrap(), [StartMode::Tray.arguments()]);
        }
    }
}
