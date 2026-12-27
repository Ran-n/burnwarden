/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.280480
+ Revised: 	2026/12/27 13:48:45.234855
*/

//! The settings page's entity: the section of the tab chosen in the window's header (General,
//! Updates, or About, with its licence open or closed), each drawn to fit the smallest window.

use gpui_kit::{
    AnyElement, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, div,
};
use session::Session;
use settings::{Language, SettingsTab};
use ui::{Text, tr};
use updates_ui::Updater;

use crate::{about, appearance, licence, meter, system};

/// The tabs of Settings, left to right, as the header shows them. The open licence is About's.
pub const TABS: [(SettingsTab, Text); 3] = [
    (SettingsTab::General, Text::SettingsGeneral),
    (SettingsTab::Updates, Text::SectionUpdates),
    (SettingsTab::About, Text::SectionAbout),
];

/// The Settings page: the section of the chosen tab.
pub struct SettingsView {
    pub(crate) session: Entity<Session>,
    pub(crate) updater: Entity<Updater>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    pub fn new(session: Entity<Session>, updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        let subscriptions =
            vec![cx.observe(&session, |_, _, cx| cx.notify()), cx.observe(&updater, |_, _, cx| cx.notify())];
        Self { session, updater, _subscriptions: subscriptions }
    }

    /// The choices, one a line, then the switches.
    fn general(&self, language: Language, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .text_sm()
            .child(row(language, Text::RefreshEvery, meter::refresh(self, cx)))
            .child(row(language, Text::Theme, appearance::theme(self, language, cx)))
            .child(row(language, Text::SectionLanguage, appearance::language(self, language, window, cx)))
            .children(meter::switches(self, language, cx))
            .children(system::switches(self, language, cx))
            .into_any_element()
    }
}

/// What a choice is for on the left, the choice on the right.
fn row(language: Language, label: Text, choice: AnyElement) -> Div {
    div().flex().items_center().justify_between().gap_3().child(tr(language, label)).child(choice)
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (language, tab) = {
            let session = self.session.read(cx);
            (session.language(), session.settings().settings_tab)
        };
        let body = match tab {
            // Its long text scrolls by itself.
            SettingsTab::Licence => return div().size_full().child(licence::render(&self.session, language)),
            SettingsTab::General => self.general(language, window, cx),
            SettingsTab::Updates => updates_ui::section(&self.updater, language, cx),
            SettingsTab::About => about::render(&self.session, self.updater.read(cx).build(), window, cx),
        };
        // Everything fits the smallest window; it scrolls only where text is drawn larger.
        div().size_full().child(div().id("settings").size_full().overflow_y_scroll().child(div().p_3().child(body)))
    }
}
