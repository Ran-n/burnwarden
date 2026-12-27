/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.432955
+ Revised: 	2026/12/27 20:21:33.297932
*/

//! The shell's entity: follows the theme and the on-top setting, saves where the window is,
//! and shows the current tab under the header and the bars for what needs seeing, which make the
//! window taller while they show.

use std::time::Duration;

use desktop::Stacking;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Task,
    Window, WindowBounds, div,
};
use meter_ui::MeterView;
use session::Session;
use settings::{Language, Page, SettingsTab, ThemeMode, WindowPlacement};
use settings_ui::SettingsView;
use ui::{Text, apply_theme, problem_bar, tr};
use updates_ui::Updater;

use crate::{header, notice_bar, on_top, stretch};

/// Window moves are saved once they stop for this long.
const PLACEMENT_SAVE_DELAY: Duration = Duration::from_millis(500);

/// The window's root: the header, the bars for what needs seeing, and the page under them.
pub struct Workspace {
    pub(crate) session: Entity<Session>,
    pub(crate) updater: Entity<Updater>,
    meter: Entity<MeterView>,
    settings: Entity<SettingsView>,
    applied_theme: Option<ThemeMode>,
    applied_stacking: Option<Stacking>,
    placement_save: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(
        session: Entity<Session>,
        updater: Entity<Updater>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let meter = cx.new(|cx| MeterView::new(session.clone(), cx));
        let settings = cx.new(|cx| SettingsView::new(session.clone(), updater.clone(), cx));
        let subscriptions = vec![
            cx.observe_in(&session, window, |this: &mut Self, _, window, cx| this.sync_window(window, cx)),
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                this.applied_theme = None;
                this.sync_window(window, cx);
            }),
            cx.observe(&updater, |_, _, cx| cx.notify()),
            cx.observe_window_bounds(window, |this: &mut Self, window, cx| this.schedule_placement_save(window, cx)),
        ];
        let mut workspace = Self {
            session,
            updater,
            meter,
            settings,
            applied_theme: None,
            applied_stacking: None,
            placement_save: None,
            _subscriptions: subscriptions,
        };
        workspace.sync_window(window, cx);
        workspace
    }

    /// The usage tab Settings' Back goes to.
    pub(crate) fn back_page(&self, cx: &App) -> Page {
        self.session.read(cx).settings().back_page()
    }

    pub(crate) fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| session.update_settings(|settings| settings.page = page, cx));
    }

    pub(crate) fn show_settings(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| {
            session.update_settings(|settings| (settings.page, settings.settings_tab) = (Page::Settings, tab), cx);
        });
    }

    /// What needs seeing now: a problem with the app, an update, and on the usage tabs what is wrong
    /// with the figures, on Settings a refused start at logon.
    fn bars(&self, page: Page, language: Language, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let session = self.session.read(cx);
        let of_the_page = if page.shows_usage() {
            meter_ui::problem_banner(session, cx)
        } else {
            let refused = session.has_logon_failed();
            refused.then(|| {
                problem_bar(cx).child(ui::read("logon-failed", tr(language, Text::LogonFailed))).into_any_element()
            })
        };
        let app = notice_bar::render(self, cx);
        let update = updates_ui::banner(&self.updater, language, cx);
        [app, update, of_the_page].into_iter().flatten().collect()
    }

    /// Follows the usage tab shown, and applies the theme and the on-top setting when they changed.
    fn sync_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (page, last) = {
            let settings = self.session.read(cx).settings();
            (settings.shown_page(), settings.usage_page)
        };
        if page.shows_usage() && page != last {
            self.session.update(cx, |session, cx| session.update_settings(|s| s.usage_page = page, cx));
        }
        let (mode, stacking) = {
            let settings = self.session.read(cx).settings();
            let stacking = if settings.meter.always_on_top { Stacking::OnTop } else { Stacking::Normal };
            (settings.theme, stacking)
        };
        if self.applied_theme != Some(mode) {
            apply_theme(mode, Some(window), cx);
            self.applied_theme = Some(mode);
        }
        if self.applied_stacking != Some(stacking) && on_top::apply(window, stacking) {
            self.applied_stacking = Some(stacking);
        }
        cx.notify();
    }

    /// Saves where the window is once it has stopped moving, so a drag doesn't write the file many times.
    fn schedule_placement_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.placement_save = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PLACEMENT_SAVE_DELAY).await;
            let saved = this.update_in(cx, |this, window, cx| save_placement(&this.session, window, cx));
            if saved.is_err() {
                tracing::debug!(target: "burnwarden::workspace", "window closed before its placement was saved");
            }
        }));
    }
}

/// Notes where the window is in the settings held in memory, without saving: for a window going
/// away as the app quits, whose save on quit writes it.
pub fn note_placement(session: &Entity<Session>, window: &Window, cx: &mut App) {
    let placement = placement_of(window, cx);
    session.update(cx, |session, _| session.note_window(placement));
}

/// Saves where the window is at once, for a window about to go.
pub fn save_placement(session: &Entity<Session>, window: &Window, cx: &mut App) {
    let placement = placement_of(window, cx);
    session.update(cx, |session, cx| session.update_settings(|settings| settings.window = Some(placement), cx));
}

/// Where the window is, as remembered: without the height the bars added and the way they moved it.
fn placement_of(window: &Window, cx: &App) -> WindowPlacement {
    let (rectangle, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(rectangle) => (rectangle, false),
        WindowBounds::Maximized(rectangle) | WindowBounds::Fullscreen(rectangle) => (rectangle, true),
    };
    WindowPlacement {
        x: rectangle.origin.x.into(),
        y: f32::from(rectangle.origin.y) + stretch::lifted_by(window, cx),
        width: rectangle.size.width.into(),
        height: f32::from(rectangle.size.height) - stretch::grown_by(cx),
        maximized,
        layout: settings::WINDOW_LAYOUT,
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let (page, language) = (session.settings().shown_page(), session.language());
        let content = if page.shows_usage() {
            self.meter.clone().into_any_element()
        } else {
            self.settings.clone().into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(header::render(self, page, cx))
            .child(column_of(self.bars(page, language, cx)))
            .child(div().flex_1().min_h_0().child(content))
    }
}

/// The bars over the content; the window is given their height on top of its own.
fn column_of(bars: Vec<AnyElement>) -> Div {
    div().flex().flex_col().flex_none().children(bars).on_children_prepainted(|bars, window, cx| {
        stretch::fit(bars.iter().map(|bar| f32::from(bar.size.height)).sum(), window, cx);
    })
}
