/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.954707
+ Revised: 	2026/12/15 08:36:13.150152
*/

//! The window's life: opened, hidden to the tray and brought back. Hiding closes the window and
//! showing opens it again where it was: GPUI can't hide a window on every system, and nothing is
//! rendered meanwhile. The session and its work go on.

use std::time::Duration;

use gpui_kit::{AnyWindowHandle, App, AppContext, Context, Entity, Subscription, WeakEntity, Window};
use session::{HideRequested, Session};
use settings::Language;
use tray::{OnEvent, Tray, TrayEvent};
use updates_ui::Updater;
use workspace::Workspace;

use crate::cli::StartMode;
use crate::window_geometry::{self, Visibility};
use crate::{app_tray, driver};

const LOG: &str = "claudemeter::window";
/// How long the window is left hidden before the app quits on a close: time for Windows to deliver
/// the focus change the hiding brings, while GPUI still knows the window.
const HIDE_SETTLE: Duration = Duration::from_millis(100);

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
    _subscriptions: Vec<Subscription>,
}

impl AppWindow {
    pub fn new(session: Entity<Session>, updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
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

    /// Shows the tray icon; without one the window is never hidden.
    pub fn start_tray(&mut self, on_event: OnEvent, cx: &mut Context<Self>) {
        if !self.is_driven || driver::keeps_tray() {
            match app_tray::start(self.language, on_event) {
                Ok(tray) => self.tray = Some(tray),
                Err(error) => tracing::warn!(target: LOG, %error, "no tray: the window is never hidden"),
            }
        }
        if self.is_driven || self.tray.is_some() {
            self.session.update(cx, |session, cx| session.tray_started(cx));
        }
    }

    pub fn on_tray_event(&mut self, event: TrayEvent, cx: &mut Context<Self>) {
        match event {
            TrayEvent::Open => self.show(cx),
            // While the service's wait runs, the window shows why nothing is asked.
            TrayEvent::Action if self.session.read(cx).is_waiting_out_a_refusal() => self.show(cx),
            TrayEvent::Action => self.session.update(cx, |session, cx| session.refresh_now(cx)),
            TrayEvent::Quit => cx.quit(),
        }
    }

    /// Opens the window at start: hidden when asked to and possible.
    pub fn start(&mut self, start: StartMode, cx: &mut Context<Self>) {
        if start == StartMode::Tray && self.session.read(cx).has_tray() {
            tracing::info!(target: LOG, "started in the tray");
            return;
        }
        self.show(cx);
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        if self.is_quitting {
            return;
        }
        if let Some(window) = self.window {
            self.bring_back(window, cx);
            return;
        }
        match self.open(cx) {
            Ok(window) => self.window = Some(window),
            Err(error) => {
                tracing::error!(target: LOG, %error, "window could not be opened");
                // Without a window or a tray nothing could ever be reached again.
                if !self.session.read(cx).has_tray() {
                    cx.quit();
                }
            }
        }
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
    /// front.
    fn bring_back(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        let cloaked = self.is_driven && !driver::shows_window();
        let unhide_as = match std::mem::take(&mut self.hidden) {
            false => None,
            true if cloaked => Some(Visibility::Cloaked),
            true => Some(Visibility::Shown),
        };
        let shown = window.update(cx, |_, window, cx| {
            unhide(window, unhide_as, cx);
            window.activate_window();
        });
        if let Err(error) = shown {
            tracing::error!(target: LOG, %error, "the window couldn't be brought to the front");
        }
    }

    /// Takes down where the window is now, so the save on quit has it: a move or resize is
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
            hide_natively(window);
        });
        match hidden {
            Ok(()) => {
                self.hidden = true;
                cx.notify();
                tracing::info!(target: LOG, "window hidden to the tray");
            }
            Err(error) => tracing::error!(target: LOG, %error, "the window was gone already"),
        }
    }

    /// Closes the window for good: hides it, then quits. The window isn't destroyed first (see
    /// `hidden`); quitting takes it down with the app.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        let Some(window) = self.window else { return };
        if let Err(error) = window.update(cx, |_, window, _| hide_natively(window)) {
            tracing::debug!(target: LOG, %error, "the window had closed already");
        }
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(HIDE_SETTLE).await;
            cx.update(|cx| cx.quit());
        })
        .detach();
    }

    /// A window closed for good ends the app; one hidden doesn't.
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

/// Whether a close request may close the window; with the tray setting on it hides it instead.
/// The system's close is always declined and done by GPUI instead: let through, the system destroys
/// the window first, and GPUI's own teardown then works on a dead window (each step logs "Invalid
/// window handle"). Instead the app hides it and quits (`AppWindow::close`).
fn should_close(session: &Entity<Session>, owner: WeakEntity<AppWindow>, window: &mut Window, cx: &mut App) -> bool {
    if !session.read(cx).closes_to_tray() {
        // Its place is taken down now, for the save on quit.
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
fn unhide(window: &Window, visibility: Option<Visibility>, cx: &App) {
    match visibility {
        Some(Visibility::Cloaked) => window_geometry::show_cloaked(window, cx),
        Some(Visibility::Shown) => show_natively(window),
        None => {}
    }
}

/// Shows the hidden window again. Posted, as hiding is, so GPUI isn't re-entered mid-update.
fn show_natively(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let shown = match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => desktop::show_window(handle.hwnd.get()),
        _ => Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "not a Windows window")),
    };
    if let Err(error) = shown {
        tracing::error!(target: LOG, %error, "the hidden window couldn't be shown again");
    }
}

fn hide_natively(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let hidden = match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => desktop::hide_window(handle.hwnd.get()),
        _ => Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "not a Windows window")),
    };
    if let Err(error) = hidden {
        tracing::error!(target: LOG, %error, "the window couldn't be hidden");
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
