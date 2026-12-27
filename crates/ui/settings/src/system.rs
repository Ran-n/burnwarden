/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.234387
+ Revised: 	2026/12/27 20:21:32.269731
*/

//! Settings › General, the system part: staying in the tray and starting at logon.

use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use session::LogonChoice;
use settings::Language;
use ui::{Text, tr};

use crate::SettingsView;

pub fn switches(view: &SettingsView, language: Language, cx: &mut Context<SettingsView>) -> Vec<AnyElement> {
    let session = view.session.read(cx);
    let (system, has_tray) = (session.settings().system, session.has_tray());
    let is_changing = session.is_changing_logon();
    let closer = view.session.clone();
    let close_to_tray = Switch::new("close-to-tray")
        .small()
        .checked(system.close_to_tray && has_tray)
        .label(tr(language, Text::CloseToTray))
        .disabled(!has_tray)
        .on_click(move |&on, _, cx| {
            closer.update(cx, |session, cx| session.update_settings(|s| s.system.close_to_tray = on, cx));
        });
    let starter = view.session.clone();
    let logon = Switch::new("start-at-logon")
        .small()
        .checked(system.start_at_logon)
        .label(tr(language, if has_tray { Text::StartAtLogonTray } else { Text::StartAtLogon }))
        .disabled(is_changing)
        .on_click(move |&on, _, cx| {
            let choice = if on { LogonChoice::On } else { LogonChoice::Off };
            starter.update(cx, |session, cx| session.switch_start_at_logon(choice, cx));
        });
    let no_tray = (!has_tray).then(|| {
        div()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(ui::read("no-tray", tr(language, Text::NoTray)))
            .into_any_element()
    });
    [Some(close_to_tray.into_any_element()), no_tray, Some(logon.into_any_element())].into_iter().flatten().collect()
}
