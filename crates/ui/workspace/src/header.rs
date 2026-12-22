/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.216672
+ Revised: 	2026/12/22 19:55:58.799451
*/

//! The header, which is also the window's title bar and its only bar: the usage tabs on the left,
//! or on Settings an arrow back and Settings' own tabs; keep-on-top, Settings, hide-to-tray and close as icons on the right; the empty stretch between them drags the window.

use gpui_kit::assets::IconName as AssetIcon;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Disableable, IconName, Selectable, Sizable};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, WindowControlArea, div,
};
use settings::{Language, Page, SettingsTab};
use ui::{Text, tr};

use crate::Workspace;

pub fn render(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> AnyElement {
    let tabs = if current.shows_usage() { tabs(workspace, current, cx) } else { settings_tabs(workspace, cx) };
    let buttons = buttons(workspace, current, cx);
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_2()
        // More room above: the window's top edge resizes, and its band reaches past `py_1`.
        .pt_2()
        .pb_1()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(div().flex().items_center().gap_1().children(tabs))
        // Only the empty stretch drags: a drag area under the tabs would take their clicks.
        .child(div().id("drag-window").flex_1().self_stretch().window_control_area(WindowControlArea::Drag))
        .child(div().flex().items_center().gap_1().children(buttons).child(close(workspace, cx)))
        .into_any_element()
}

/// The close button: the system's own close, so it goes the way the window's close goes (to the
/// tray when that setting is on). GPUI makes it the title bar's close button only when its hit test
/// gets there first; otherwise the press comes as an ordinary click, so the button also asks for
/// the system's close itself. Both end in the same close, which the app runs once.
fn close(workspace: &Workspace, cx: &mut Context<Workspace>) -> AnyElement {
    let language = workspace.session.read(cx).language();
    div()
        .id("close-window")
        .window_control_area(WindowControlArea::Close)
        .child(
            Button::new("close-window-button")
                .ghost()
                .small()
                .icon(IconName::WindowClose)
                // Out of the tab order, as the system's own title bar buttons are: the mouse reaches
                // it through the window control area, the keyboard closes with Alt+F4.
                .tab_stop(false)
                .tooltip(tr(language, Text::CloseWindow))
                .accessibility_label(tr(language, Text::CloseWindow))
                .on_click(|_, window, _| request_close(window)),
        )
        .into_any_element()
}

fn request_close(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let asked = match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => desktop::request_close(handle.hwnd.get()),
        _ => Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "not a Windows window")),
    };
    if let Err(error) = asked {
        tracing::error!(target: "burnwarden::workspace", %error, "the close button couldn't close the window");
    }
}

fn tabs(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> Vec<Button> {
    let session = workspace.session.read(cx);
    let language = session.language();
    let show_breakdown = session.settings().meter.show_breakdown;
    TABS.into_iter()
        .filter(|(page, _)| *page != Page::Activity || show_breakdown)
        .map(|(page, text)| {
            Button::new(("page", page as usize))
                .ghost()
                .small()
                .label(tr(language, text))
                .selected(page == current)
                .on_click(cx.listener(move |workspace, _, _, cx| workspace.show(page, cx)))
        })
        .collect()
}

/// The arrow back, then the tabs of Settings.
fn settings_tabs(workspace: &Workspace, cx: &mut Context<Workspace>) -> Vec<Button> {
    let session = workspace.session.read(cx);
    let (language, current) = (session.language(), session.settings().settings_tab);
    let is_shown = |tab| tab == current || (tab == SettingsTab::About && current == SettingsTab::Licence);
    let tabs = settings_ui::TABS.map(|(tab, text)| {
        Button::new(("settings-tab", tab as usize))
            .ghost()
            .small()
            .label(tr(language, text))
            .selected(is_shown(tab))
            .on_click(cx.listener(move |workspace, _, _, cx| workspace.show_settings(tab, cx)))
    });
    std::iter::once(back(language, current, cx)).chain(tabs).collect()
}

/// Back to where this was opened from: About for its open licence, otherwise the last usage tab.
fn back(language: Language, current: SettingsTab, cx: &mut Context<Workspace>) -> Button {
    let text = tr(language, if current == SettingsTab::Licence { Text::BackToAbout } else { Text::BackToUsage });
    Button::new("settings-back")
        .ghost()
        .small()
        .icon(IconName::ArrowLeft)
        .tooltip(text)
        .accessibility_label(text)
        .on_click(cx.listener(move |workspace, _, _, cx| match current {
            SettingsTab::Licence => workspace.show_settings(SettingsTab::About, cx),
            _ => workspace.show(workspace.back_page(cx), cx),
        }))
}

/// Keep-on-top, Settings, then hide-to-tray, as icons.
fn buttons(workspace: &Workspace, current: Page, cx: &mut Context<Workspace>) -> [Button; 3] {
    let session = workspace.session.read(cx);
    let (language, has_tray) = (session.language(), session.has_tray());
    let pin = pin_button(workspace, language, cx);
    let settings = Button::new("page-settings")
        .ghost()
        .small()
        .icon(IconName::Settings)
        .tooltip(tr(language, Text::NavSettings))
        .accessibility_label(tr(language, Text::NavSettings))
        .selected(current == Page::Settings)
        // A second click goes back, as a switch would.
        .on_click(cx.listener(move |workspace, _, _, cx| {
            let page = if current == Page::Settings { workspace.back_page(cx) } else { Page::Settings };
            workspace.show(page, cx)
        }));
    let hider = workspace.session.clone();
    let hide = Button::new("hide-to-tray")
        .ghost()
        .small()
        .icon(IconName::Minimize)
        .tooltip(tr(language, if has_tray { Text::HideToTray } else { Text::NoTray }))
        .accessibility_label(tr(language, if has_tray { Text::HideToTray } else { Text::NoTray }))
        .disabled(!has_tray)
        .on_click(move |_, _, cx| hider.update(cx, |session, cx| session.request_hide(cx)));
    [pin, settings, hide]
}

/// Keep-on-top: the same setting as the General tab's box, either one turns it on or off. On, the
/// pin is the app's green with no background, so it never runs into the gear's highlight beside it.
fn pin_button(workspace: &Workspace, language: Language, cx: &mut Context<Workspace>) -> Button {
    let pinned = workspace.session.read(cx).settings().meter.always_on_top;
    let pin_text = tr(language, if pinned { Text::UnpinOnTop } else { Text::PinOnTop });
    let pinner = workspace.session.clone();
    let pin = Button::new("keep-on-top").small().icon(AssetIcon::Pin).tooltip(pin_text).accessibility_label(pin_text);
    let pin = if pinned {
        let theme = cx.theme();
        // In light the kit's hover grey leaves the deeper green under 4.5:1: the pin keeps the
        // window's background there instead.
        let (hover, active) = if theme.is_dark() {
            (theme.secondary_hover, theme.secondary_active)
        } else {
            (theme.background, theme.background)
        };
        pin.custom(ButtonCustomVariant::new(cx).foreground(ui::green_text(cx)).hover(hover).active(active))
    } else {
        pin.ghost()
    };
    pin.on_click(move |_, _, cx| {
        pinner.update(cx, |session, cx| session.update_settings(|s| s.meter.always_on_top = !pinned, cx))
    })
}

/// The usage tabs, left to right; Activity only while the breakdown is shown.
const TABS: [(Page, Text); 4] = [
    (Page::Meter, Text::NavMeter),
    (Page::Credits, Text::NavCredits),
    (Page::Resets, Text::NavResets),
    (Page::Activity, Text::NavActivity),
];
