/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.954707
+ Revised: 	2026/12/27 20:21:28.721807
*/

//! The window's life: opened once, hidden to the tray and brought back, and taken down only when
//! the app quits (see `AppWindow::hidden`). Nothing is drawn while it is hidden; the session and
//! its work go on.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui_kit::{AnyWindowHandle, App, AppContext, AsyncApp, Context, Entity, Subscription, WeakEntity, Window};
use session::{HideRequested, Session};
use settings::Language;
use tray::{OnEvent, Tray, TrayEvent};
use ui::Text;
use updates_ui::Updater;
use workspace::Workspace;

use crate::cli::StartMode;
use crate::start_error::tell_user_in;
use crate::window_geometry::{self, Visibility};
use crate::{app_tray, driver};

const LOG: &str = "burnwarden::window";
/// How long the window is left hidden before the app quits on a close: time for Windows to deliver
/// the focus change the hiding brings, while GPUI still knows the window.
const HIDE_SETTLE: Duration = Duration::from_millis(100);
/// How long the tray icon waits for a taskbar that isn't there yet, and how often it looks.
const TASKBAR_WAIT: Duration = Duration::from_secs(30);
const TASKBAR_LOOK_EVERY: Duration = Duration::from_millis(500);

pub struct AppWindow {
    session: Entity<Session>,
    updater: Entity<Updater>,
    window: Option<AnyWindowHandle>,
    /// The window is kept, hidden, while the app runs in the tray. GPUI can't take a window down
    /// cleanly while the app goes on: its refresh thread can still reach it after it is destroyed
    /// ("Invalid window handle"), so a window, once opened, lives until the app quits.
    hidden: bool,
    tray: Option<Tray>,
    /// The test driver stands in for the tray, so no icon appears on the desktop.
    is_driven: bool,
    language: Language,
    /// What the tray's tooltip says now, so it is only changed when the figures change.
    tray_summary: String,
    is_quitting: bool,
    /// Set, with the app's language, when the window couldn't be opened and the app had to quit:
    /// the user is told once GPUI has ended.
    window_failed: Arc<OnceLock<Language>>,
    _subscriptions: Vec<Subscription>,
}

impl AppWindow {
    pub fn new(
        session: Entity<Session>,
        updater: Entity<Updater>,
        window_failed: Arc<OnceLock<Language>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![
            cx.subscribe(&session, |this: &mut Self, _, _: &HideRequested, cx| this.hide(cx)),
            cx.observe(&session, |this: &mut Self, _, cx| this.follow_session(cx)),
        ];
        let language = session.read(cx).language();
        Self {
            session,
            updater,
            window: None,
            hidden: false,
            tray: None,
            is_driven: driver::is_active(),
            language,
            tray_summary: String::new(),
            is_quitting: false,
            window_failed,
            _subscriptions: subscriptions,
        }
    }

    /// The window while it shows; `None` while hidden or not opened yet.
    pub fn window(&self) -> Option<AnyWindowHandle> {
        self.window.filter(|_| !self.hidden)
    }

    pub fn is_hidden(&self) -> bool {
        self.window().is_none()
    }

    /// Where the tray icon is on the screen, when there is one and the system says.
    pub fn tray_area(&self) -> Option<tray::TrayArea> {
        self.tray.as_ref().and_then(tray::Tray::area)
    }

    /// Shows the tray icon, then the window as `start` says; without an icon the window is never
    /// hidden. At logon the taskbar may not be there yet: the icon then waits for it, while a window
    /// asked for shows at once.
    pub fn start_with_tray(&mut self, on_event: OnEvent, start: StartMode, cx: &mut Context<Self>) {
        if self.is_driven || desktop::has_taskbar() {
            self.start_tray(on_event, cx);
            self.start(start, cx);
            return;
        }
        tracing::info!(target: LOG, "waiting for the taskbar");
        if start == StartMode::Window {
            self.show(cx);
        }
        cx.spawn(async move |this, cx| {
            wait_for_taskbar(cx).await;
            let started = this.update(cx, |this, cx| this.start_late_tray(on_event, start, cx));
            started.unwrap_or_else(|error| tracing::debug!(target: LOG, %error, "the app quit before its tray icon"));
        })
        .detach();
    }

    /// The icon after the wait for the taskbar, then what a start in the tray still has to do.
    fn start_late_tray(&mut self, on_event: OnEvent, start: StartMode, cx: &mut Context<Self>) {
        if self.is_quitting {
            return;
        }
        self.start_tray(on_event, cx);
        if start == StartMode::Tray {
            self.start(start, cx);
        }
    }

    /// Asked for once only: a tray that refused keeps a hidden window of its own, which adds a second
    /// icon when the taskbar restarts.
    fn start_tray(&mut self, on_event: OnEvent, cx: &mut Context<Self>) {
        if !self.is_driven || driver::keeps_tray() {
            match app_tray::start(self.language, on_event) {
                Ok(tray) => self.tray = Some(tray),
                Err(error) => tracing::warn!(target: LOG, %error, "no tray: the window is never hidden"),
            }
        }
        if self.is_driven || self.tray.is_some() {
            // The new icon has no figures yet: the change below gives it them.
            self.tray_summary.clear();
            self.session.update(cx, |session, cx| session.tray_started(cx));
        }
    }

    pub fn on_tray_event(&mut self, event: TrayEvent, cx: &mut Context<Self>) {
        match event {
            TrayEvent::Open => self.show(cx),
            // While the service's wait runs, the window shows why nothing is asked and when it next is.
            TrayEvent::Action if self.session.read(cx).is_waiting_out_a_refusal() => self.show(cx),
            TrayEvent::Action => self.session.update(cx, |session, cx| session.refresh_now(cx)),
            TrayEvent::Quit => cx.quit(),
        }
    }

    /// Opens the window at start: hidden when asked to and possible.
    fn start(&mut self, start: StartMode, cx: &mut Context<Self>) {
        if start == StartMode::Tray && self.session.read(cx).has_tray() {
            tracing::info!(target: LOG, "started in the tray");
            return;
        }
        self.show(cx);
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        if self.is_quitting {
            tracing::info!(target: LOG, "the window was asked for while the app quits; it isn't shown");
            return;
        }
        if let Some(window) = self.window {
            self.bring_back(window, cx);
            return;
        }
        match self.open(cx) {
            Ok(window) => {
                self.window = Some(window);
                self.hidden = false;
            }
            Err(error) => self.window_not_opened(&error, cx),
        }
    }

    /// Without a window or a tray nothing could ever be reached again: quit, and say so once GPUI
    /// has ended. With a tray the app stays there, to try again on the next Open, and says so in a
    /// box of its own thread, since one on GPUI's would run a message loop while the app is busy.
    fn window_not_opened(&mut self, error: &str, cx: &mut Context<Self>) {
        tracing::error!(target: LOG, %error, "window could not be opened");
        let session = self.session.read(cx);
        if session.has_tray() {
            let language = session.language();
            std::thread::spawn(move || tell_user_in(language, Text::WindowFailed));
            return;
        }
        if self.window_failed.set(session.language()).is_err() {
            tracing::debug!(target: LOG, "a failed window was already noted");
        }
        cx.quit();
    }

    fn open(&self, cx: &mut Context<Self>) -> Result<AnyWindowHandle, String> {
        let placement = self.session.read(cx).settings().window;
        let screens = window_geometry::screens(cx);
        let visibility =
            if self.is_driven && !driver::shows_window() { Visibility::Cloaked } else { Visibility::Shown };
        let (session, updater, owner) = (self.session.clone(), self.updater.clone(), cx.weak_entity());
        let opened = gpui_kit::open_window(
            window_geometry::window_options(placement, visibility, &screens),
            cx,
            |window, cx| {
                if visibility == Visibility::Cloaked {
                    window_geometry::show_cloaked(window, cx);
                }
                let closing = session.clone();
                window.on_window_should_close(cx, move |window, cx| should_close(&closing, owner.clone(), window, cx));
                cx.new(|cx| Workspace::new(session, updater, window, cx))
            },
        );
        opened.map(|(window, _)| window).map_err(|error| error.to_string())
    }

    /// Shows the kept window again if hidden (cloaked under the test driver), and brings it to the
    /// front. A hidden window whose screen is gone is first moved to the main one, from a task of
    /// its own: the move reaches GPUI's window procedure at once, which must not happen mid-update.
    fn bring_back(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        let screens = window_geometry::screens(cx);
        let stray = match self.hidden {
            true => window.update(cx, |_, window, _| {
                window_geometry::out_of_reach(window.bounds(), &screens).then(|| native_handle(window))
            }),
            false => Ok(None),
        };
        match stray {
            Ok(Some(Ok(hwnd))) => {
                cx.spawn(async move |this, cx| {
                    window_geometry::move_to_main_screen(hwnd);
                    let shown = this.update(cx, |this, cx| this.show_back(window, cx));
                    shown.unwrap_or_else(
                        |error| tracing::error!(target: LOG, %error, "the moved window couldn't be shown"),
                    );
                })
                .detach();
            }
            Ok(Some(Err(error))) => {
                tracing::error!(target: LOG, %error, "the window's screen is gone, and it couldn't be moved");
                self.show_back(window, cx);
            }
            _ => self.show_back(window, cx),
        }
    }

    /// Shows the kept window where it is, and brings it to the front; not once the app quits (a
    /// moved window's show comes later, and the app may have begun quitting meanwhile).
    fn show_back(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.is_quitting {
            return;
        }
        let cloaked = self.is_driven && !driver::shows_window();
        let unhide_as = match self.hidden {
            false => None,
            true if cloaked => Some(Visibility::Cloaked),
            true => Some(Visibility::Shown),
        };
        let shown = window.update(cx, |_, window, cx| {
            let unhidden = unhide(window, unhide_as, cx);
            // Activating takes the focus from whatever the person is using; a cloaked test window
            // must never do that.
            if !cloaked {
                window.activate_window();
            }
            unhidden
        });
        match shown {
            // Shown only once Windows took the request; otherwise it stays hidden, to try again.
            Ok(Ok(())) => self.hidden = false,
            Ok(Err(error)) => tracing::error!(target: LOG, %error, "the hidden window couldn't be shown again"),
            Err(error) => tracing::error!(target: LOG, %error, "the window couldn't be brought to the front"),
        }
    }

    /// Notes where the window is now, so the save on quit has it: a move or resize is
    /// otherwise saved only after it has settled for a moment.
    pub fn remember_place(this: &Entity<Self>, cx: &mut App) {
        let (window, session) = {
            let me = this.read(cx);
            (me.window, me.session.clone())
        };
        let Some(window) = window else { return };
        if let Err(error) = window.update(cx, |_, window, cx| workspace::note_placement(&session, window, cx)) {
            tracing::debug!(target: LOG, %error, "no window to take the place of");
        }
    }

    /// Saves where the window is, then hides it; the app goes on in the tray.
    pub fn hide(&mut self, cx: &mut Context<Self>) {
        if !self.session.read(cx).has_tray() {
            return;
        }
        let Some(window) = self.window() else { return };
        let session = self.session.clone();
        let hidden = window.update(cx, |_, window, cx| {
            workspace::save_placement(&session, window, cx);
            hide_natively(window)
        });
        match hidden {
            Ok(Ok(())) => {
                self.hidden = true;
                cx.notify();
                tracing::info!(target: LOG, "window hidden to the tray");
            }
            Ok(Err(error)) => tracing::error!(target: LOG, %error, "the window couldn't be hidden"),
            Err(error) => tracing::error!(target: LOG, %error, "the window was gone already"),
        }
    }

    /// Closes the window for good: hides it, then quits. The window isn't destroyed first (see
    /// `hidden`); quitting takes it down with the app.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        // Once is enough: the close button and the title bar's own close can both ask.
        if self.is_quitting {
            return;
        }
        let Some(window) = self.window else { return };
        // From now on an Open (tray, second launch) brings nothing back: the app is going.
        self.is_quitting = true;
        match window.update(cx, |_, window, _| hide_natively(window)) {
            Ok(Ok(())) => {}
            // It quits all the same; the window just shows until it goes.
            Ok(Err(error)) => tracing::warn!(target: LOG, %error, "the window couldn't be hidden before quitting"),
            Err(error) => tracing::debug!(target: LOG, %error, "the window had closed already"),
        }
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(HIDE_SETTLE).await;
            cx.update(|cx| cx.quit());
        })
        .detach();
    }

    /// A window GPUI took down ends the app. The app never closes its own window (it hides it, or
    /// quits), so this is a backstop: without a window, an app with no tray couldn't be reached.
    pub fn on_window_closed(&mut self, cx: &mut Context<Self>) {
        let is_gone = self.window.is_some_and(|open| !cx.windows().contains(&open));
        if is_gone {
            self.window = None;
            cx.quit();
        }
    }

    /// The tray follows a language switch and shows the latest figures in its tooltip.
    fn follow_session(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let language = session.language();
        let summary = meter_ui::words::tray_summary(language, session.meter().report.as_ref());
        if self.language == language && self.tray_summary == summary {
            return;
        }
        self.language = language;
        self.tray_summary = summary.clone();
        if let Some(Err(error)) = self.tray.as_ref().map(|tray| tray.relabel(&app_tray::labels(language, summary))) {
            tracing::error!(target: LOG, %error, "the tray kept its old words");
        }
    }

    /// Takes the icon away; called first when quitting.
    pub fn stop(&mut self) {
        self.is_quitting = true;
        if self.tray.take().is_some() {
            tracing::info!(target: LOG, "tray icon stopped");
        }
    }
}

/// Returns once the taskbar is there, or after [`TASKBAR_WAIT`].
async fn wait_for_taskbar(cx: &AsyncApp) {
    let looks = TASKBAR_WAIT.as_millis() / TASKBAR_LOOK_EVERY.as_millis();
    for _ in 0..looks {
        cx.background_executor().timer(TASKBAR_LOOK_EVERY).await;
        if desktop::has_taskbar() {
            return;
        }
    }
}

/// The system's close, always declined: let through, the system destroys the window first, and
/// GPUI's own teardown then works on a dead window (each step logs "Invalid window handle"). With
/// the tray setting on the app hides the window instead; otherwise it hides it and quits
/// (`AppWindow::close`).
fn should_close(session: &Entity<Session>, owner: WeakEntity<AppWindow>, window: &mut Window, cx: &mut App) -> bool {
    if !session.read(cx).closes_to_tray() {
        // Its place is noted now, for the save on quit.
        workspace::note_placement(session, window, cx);
        cx.defer(move |cx| close_later(owner, cx));
        return false;
    }
    tracing::info!(target: LOG, "window closed: still running in the tray");
    // Hidden from outside this callback: GPUI is still handling the request.
    cx.defer(move |cx| hide_later(owner, cx));
    false
}

/// Brings a hidden window back as `visibility` says; `None` leaves a shown window as it is.
fn unhide(window: &Window, visibility: Option<Visibility>, cx: &App) -> std::io::Result<()> {
    match visibility {
        Some(Visibility::Cloaked) => {
            window_geometry::show_cloaked(window, cx);
            Ok(())
        }
        Some(Visibility::Shown) => show_natively(window),
        None => Ok(()),
    }
}

/// Shows the hidden window again. Posted, as hiding is, so GPUI isn't re-entered mid-update.
fn show_natively(window: &Window) -> std::io::Result<()> {
    desktop::show_window(native_handle(window)?)
}

/// Hides the window; posted, so the focus change it brings comes through the message loop.
fn hide_natively(window: &Window) -> std::io::Result<()> {
    desktop::hide_window(native_handle(window)?)
}

/// The Win32 handle of `window`.
fn native_handle(window: &Window) -> std::io::Result<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => Ok(handle.hwnd.get()),
        _ => Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "not a Windows window")),
    }
}

fn close_later(owner: WeakEntity<AppWindow>, cx: &mut App) {
    if let Err(error) = owner.update(cx, |owner, cx| owner.close(cx)) {
        tracing::debug!(target: LOG, %error, "the app was quitting already");
    }
}

fn hide_later(owner: WeakEntity<AppWindow>, cx: &mut App) {
    if let Err(error) = owner.update(cx, |owner, cx| owner.hide(cx)) {
        tracing::debug!(target: LOG, %error, "the app was quitting already");
    }
}
