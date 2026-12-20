/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.074489
+ Revised: 	2026/12/20 01:09:48.683641
*/

//! Who made the app, its version, license and links, Credits among them.

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{AnyElement, App, Entity, FontWeight, IntoElement, ParentElement, Styled, Window, div, px};
use session::Session;
use settings::{Language, SettingsTab};
use ui::{Text, VectorPicture, tr, tr_with};

/// The license with its version, as every mention must name it.
pub const LICENSE_NAME: &str = "PayBack License (PBL) v2.0";
const AUTHOR: &str = "Ran# · ran.hash@proton.me";
const COMPANY_URL: &str = "https://breren.com";
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const LOGO_SIZE: f32 = 48.;
const APP_ICON_SIZE: f32 = 40.;
/// The disclaimer: there to be found, not to stand out.
const FINE_PRINT: f32 = 10.;

/// The app's own icon, the same one the window, the exe and the installers carry.
static APP_ICON: VectorPicture =
    VectorPicture::new("app icon", include_bytes!("../../../../assets/icon/burnwarden.svg"));

/// Breren's original logo, with the colours fixed per theme because GPUI ignores the SVG's media query.
static LOGO_LIGHT: VectorPicture =
    VectorPicture::new("Breren logo", include_bytes!("../../../../assets/branding/breren-logo-light.svg"));
static LOGO_DARK: VectorPicture =
    VectorPicture::new("Breren logo", include_bytes!("../../../../assets/branding/breren-logo-dark.svg"));

pub fn render(session: &Entity<Session>, build: update::Build, window: &mut Window, cx: &mut App) -> AnyElement {
    let language = session.read(cx).language();
    let muted = cx.theme().muted_foreground;
    let people = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(div().child(tr_with(language, Text::Author, &[AUTHOR])).child(license(language)))
        .child(publisher(language, window, cx));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .text_sm()
        .child(app(language, build, window, cx))
        .child(div().text_xs().child(tr(language, Text::AppDescription)))
        .child(people)
        .child(links(session, language))
        .child(div().text_size(px(FINE_PRINT)).text_color(muted).child(tr(language, Text::NotAffiliated)))
        .into_any_element()
}

/// The app's icon beside its name and version.
fn app(language: Language, build: update::Build, window: &mut Window, cx: &mut App) -> AnyElement {
    let icon = APP_ICON.square(px(APP_ICON_SIZE), window, cx);
    let version = updates_ui::build_label(language, build);
    let name = div().text_base().font_weight(FontWeight::SEMIBOLD).child(tr(language, Text::AppName));
    let version = div().text_xs().text_color(cx.theme().muted_foreground).child(version);
    div().flex().items_center().gap_3().child(icon).child(div().child(name).child(version)).into_any_element()
}

/// The licence's name, a link to its text in the source.
fn license(language: Language) -> AnyElement {
    let url = format!("{REPOSITORY}/blob/main/LICENSE");
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(tr(language, Text::License))
        .child(Button::new("license").small().link().label(LICENSE_NAME).on_click(move |_, _, cx| cx.open_url(&url)))
        .into_any_element()
}

/// Breren's logo and name, the name a link to its site.
fn publisher(language: Language, window: &mut Window, cx: &mut App) -> AnyElement {
    let logo = (if cx.theme().is_dark() { &LOGO_DARK } else { &LOGO_LIGHT }).square(px(LOGO_SIZE), window, cx);
    let label = div().text_color(cx.theme().muted_foreground).child(tr(language, Text::PublishedBy));
    let name = Button::new("breren").small().link().label("Breren").on_click(|_, _, cx| cx.open_url(COMPANY_URL));
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(logo)
        .child(div().flex().flex_col().items_start().text_xs().child(label).child(name))
        .into_any_element()
}

fn links(session: &Entity<Session>, language: Language) -> AnyElement {
    let session = session.clone();
    let credits =
        Button::new("credits").xsmall().ghost().label(tr(language, Text::Credits)).on_click(move |_, _, cx| {
            session.update(cx, |session, cx| session.update_settings(|s| s.settings_tab = SettingsTab::Credits, cx));
        });
    let links = [
        ("source", Text::SourceCode, REPOSITORY.to_owned()),
        ("changelog", Text::Changelog, format!("{REPOSITORY}/blob/main/CHANGELOG.md")),
        ("releases", Text::Releases, format!("{REPOSITORY}/releases")),
        ("issues", Text::ReportProblem, format!("{REPOSITORY}/issues")),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .children(links.map(|(id, label, url)| {
            Button::new(id).xsmall().ghost().label(tr(language, label)).on_click(move |_, _, cx| cx.open_url(&url))
        }))
        .child(credits)
        .into_any_element()
}
