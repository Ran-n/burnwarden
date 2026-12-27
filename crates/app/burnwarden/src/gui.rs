/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:41.473873
+ Revised: 	2026/12/27 20:21:28.867822
*/

//! Starts the app's entities, opens the window, and closes everything cleanly on every way out.

use std::process::ExitCode;
use std::sync::{Arc, OnceLock};

use gpui_kit::{App, AppContext, Entity, QuitMode, WeakEntity};
use session::{Notice, Session};
use settings::Language;
use single_instance::Listener;
use ui::Text;
use updates_ui::{QuitPlan, Updater};

use crate::app_tray::TrayEvents;
use crate::app_window::AppWindow;
use crate::cli::StartMode;
use crate::instance::take_instance;
use crate::logging::LogFile;
use crate::start_error::{tell_user, tell_user_in};
use crate::updating::{AutomaticChecks, Relaunch};
use crate::{composition, driver, paths::AppPaths, updating};

pub fn run(paths: &AppPaths, start: StartMode, log_file: Arc<LogFile>) -> ExitCode {
    let events = TrayEvents::new();
    let listener = match take_instance(paths, &events, start) {
        Ok(listener) => listener,
        Err(code) => {
            tracing::info!(target: "burnwarden", "stopped");
            return code;
        }
    };
    // Kept until the process ends, so the installer asks the user to quit first.
    let _running = desktop::RunningMark::hold()
        .inspect_err(
            |error| tracing::warn!(target: "burnwarden", %error, "the installer can't tell the app is running"),
        )
        .ok();
    let wiring = match composition::wire(paths) {
        Ok(wiring) => wiring,
        Err(error) => {
            tracing::error!(target: "burnwarden", %error, "could not start");
            tell_user(Text::StartFailed);
            tracing::info!(target: "burnwarden", "stopped");
            return ExitCode::FAILURE;
        }
    };
    let unless_driven = if driver::is_active() { AutomaticChecks::Never } else { AutomaticChecks::Allowed };
    let checks = if driver::checks_for_updates() { AutomaticChecks::Allowed } else { unless_driven };
    let update_services = updating::services(paths, checks);
    // Driven, never: these would finish an older version's update with this computer's own record.
    updating::start_up_chores(&update_services, start, unless_driven);
    let told = Told::default();
    let launch = Launch { wiring, update_services, listener, events, start, told: told.clone(), log_file };
    gpui_kit::application().with_assets(ui::AppAssets).run(move |cx| launch.open(cx));
    told.tell()
}

/// What the user is told once GPUI has ended, each noted with the app's language.
#[derive(Clone, Default)]
struct Told {
    /// The updated program, or the setup that installs the update, couldn't be started on quit:
    /// the sentence to show, in the app's language.
    relaunch_failed: Arc<OnceLock<(Language, Text)>>,
    /// The window couldn't be opened, and with no tray the app had to quit.
    window_failed: Arc<OnceLock<Language>>,
    /// The settings couldn't be saved on the way out: the last changes are lost.
    unsaved: Arc<OnceLock<Language>>,
}

impl Told {
    /// Told only now: a dialog inside GPUI's quit would run a message loop while the app is busy.
    /// A window that never opened ends the run as a failure.
    fn tell(&self) -> ExitCode {
        if let Some((language, text)) = self.relaunch_failed.get() {
            tell_user_in(*language, *text);
        }
        if let Some(language) = self.unsaved.get() {
            tell_user_in(*language, Text::SettingsLostOnQuit);
        }
        match self.window_failed.get() {
            Some(language) => {
                tell_user_in(*language, Text::StartFailed);
                ExitCode::FAILURE
            }
            None => ExitCode::SUCCESS,
        }
    }
}

/// What the UI thread starts from.
struct Launch {
    wiring: composition::Wiring,
    update_services: updates_ui::UpdateServices,
    listener: Option<Listener>,
    events: TrayEvents,
    start: StartMode,
    told: Told,
    log_file: Arc<LogFile>,
}

impl Launch {
    fn open(self, cx: &mut App) {
        gpui_kit::init(cx);
        // The app outlives its window while hidden in the tray.
        cx.set_quit_mode(QuitMode::Explicit);
        // GPUI doesn't read Windows' animation setting itself: About's pictures play only with it on.
        cx.set_reduce_motion(!driver::shows_animations());
        let composition::Wiring { services, settings, notice } = self.wiring;
        let logs_missing = matches!(*self.log_file, LogFile::TerminalOnly).then_some(Notice::LogsUnavailable);
        let notices = notice.into_iter().chain(logs_missing).collect();
        let session = cx.new(|cx| Session::new(services, settings, notices, cx));
        let updater = cx.new(|cx| Updater::new(self.update_services, session.clone(), cx));
        let window_failed = self.told.window_failed.clone();
        let window = cx.new(|cx| AppWindow::new(session.clone(), updater.clone(), window_failed, cx));
        let mut quitting = Quitting {
            session: session.clone(),
            updater: updater.clone(),
            window: window.clone(),
            listener: self.listener,
            relaunch_failed: self.told.relaunch_failed,
            unsaved: self.told.unsaved,
            log_file: self.log_file,
        };
        // Done before returning: GPUI gives quit futures only a moment.
        cx.on_app_quit(move |cx| {
            quitting.run(cx);
            async {}
        })
        .detach();
        follow_window_closed(&window, cx);
        let sink = self.events.sink();
        self.events.follow(&window, cx);
        let start = self.start;
        window.update(cx, |window, cx| {
            window.start_with_tray(sink, start, cx);
        });
        if driver::is_active() {
            driver::start(driver::Driver { session, updater, window }, cx);
        }
    }
}

fn follow_window_closed(window: &Entity<AppWindow>, cx: &mut App) {
    let closed = window.downgrade();
    // Deferred: GPUI calls this while it is still taking the window down.
    cx.on_window_closed(move |cx, _| {
        cx.defer({
            let closed = closed.clone();
            move |cx| forward_closed(&closed, cx)
        })
    })
    .detach();
}

fn forward_closed(window: &WeakEntity<AppWindow>, cx: &mut App) {
    if let Err(error) = window.update(cx, |window, cx| window.on_window_closed(cx)) {
        tracing::debug!(target: "burnwarden", %error, "a window closed while quitting");
    }
}

/// Everything stopped on the way out, in order; each step runs even when an earlier one failed.
struct Quitting {
    session: Entity<Session>,
    updater: Entity<Updater>,
    window: Entity<AppWindow>,
    listener: Option<Listener>,
    relaunch_failed: Arc<OnceLock<(Language, Text)>>,
    unsaved: Arc<OnceLock<Language>>,
    log_file: Arc<LogFile>,
}

impl Quitting {
    fn run(&mut self, cx: &mut App) {
        let is_hidden = self.window.read(cx).is_hidden();
        AppWindow::remember_place(&self.window, cx);
        self.window.update(cx, |window, _| window.stop());
        tracing::info!(target: "burnwarden", "quitting: tray stopped");
        let mut plan = self.updater.update(cx, |updater, _| updater.prepare_quit());
        self.session.update(cx, |session, _| session.stop());
        tracing::info!(target: "burnwarden", "quitting: refresh timer stopped");
        // Before the wait for a download: on a shutdown Windows gives the app only a few seconds.
        let saved = self.session.update(cx, |session, _| session.save_now());
        plan.wait_for_download();
        tracing::info!(target: "burnwarden", "quitting: updater stopped");
        match saved {
            Ok(()) => tracing::info!(target: "burnwarden", "quitting: settings handed to the store"),
            Err(error) => {
                tracing::error!(target: "burnwarden", %error, "settings not saved on quit");
                // Under the test driver a dialog would hold the case up; the log line fails it.
                // While an installer starts on this quit, it waits for this process to end, and a
                // dialog would hold it past its limit: the log alone says it then.
                let installs = plan.relaunch.is_some() && plan.replacer.installs_on_restart();
                if !driver::is_active() && !installs && self.unsaved.set(self.session.read(cx).language()).is_err() {
                    tracing::debug!(target: "burnwarden", "an unsaved quit was already noted");
                }
            }
        }
        // Before the relaunch: the new copy must find the lock free.
        drop(self.listener.take());
        tracing::info!(target: "burnwarden", "quitting: single-instance lock released");
        let start = if is_hidden { StartMode::Tray } else { StartMode::Window };
        self.relaunch(&plan, start, cx);
        tracing::info!(target: "burnwarden", "stopped");
        // Last: on a Windows shutdown or an installer's close, GPUI ends the process right after
        // this, and only a closed log keeps its last lines.
        self.log_file.close();
    }

    /// Starts the installed update; one that couldn't start is noted for `run` to tell once GPUI
    /// has finished: this copy is closing, and without a word the app would just be gone.
    fn relaunch(&self, plan: &QuitPlan, start: StartMode, cx: &App) {
        let Some(program) = &plan.relaunch else { return };
        // The test driver reports what would start instead of starting it.
        if driver::is_active() {
            let installs = plan.replacer.installs_on_restart();
            println!("@@{}", serde_json::json!({ "relaunch": program, "installs": installs }));
            return;
        }
        let text = match updating::relaunch(&*plan.replacer, program, start) {
            Relaunch::Started => return,
            Relaunch::Reopened => Text::SetupNotStarted,
            Relaunch::Failed if plan.replacer.installs_on_restart() => Text::SetupStartFailed,
            Relaunch::Failed => Text::RelaunchFailed,
        };
        if self.relaunch_failed.set((self.session.read(cx).language(), text)).is_err() {
            tracing::debug!(target: "burnwarden", "a relaunch failure was already noted");
        }
    }
}
