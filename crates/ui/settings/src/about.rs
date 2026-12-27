/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.074489
+ Revised: 	2026/12/27 21:59:20.840565
*/

//! Who made the app, its version, license and links. The licence opens on GitHub, the libraries'
//! licences as a text file. Clicked, the app icon's flame flickers and its eye blinks (`flame`), and
//! Breren's logo forms (`castro`).

mod castro;
mod flame;

use gpui_kit::component::ActiveTheme;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use session::Session;
use settings::Language;
use ui::{AnimatedPicture, Text, VectorPicture, tr, tr_with};

/// The license with its version, as every mention must name it.
pub const LICENSE_NAME: &str = "PayBack License (PBL) v2.1";
const AUTHOR: &str = "Ran# · ran.hash@proton.me";
const COMPANY_URL: &str = "https://breren.com";
/// The libraries' licences, collected by `packaging/credits/render.py`.
const THIRD_PARTY: &str = include_str!("../../../../assets/credits/licenses.txt");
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

static APP_ICON_MOTION: AnimatedPicture = AnimatedPicture::new("app icon", flame::DURATION, flame::frame);
static LOGO_MOTION: AnimatedPicture = AnimatedPicture::new("Breren logo", castro::DURATION, castro::frame);

pub fn render(session: &Entity<Session>, version: String, window: &mut Window, cx: &mut App) -> AnyElement {
    let language = session.read(cx).language();
    let muted = cx.theme().muted_foreground;
    // Breren beside the app's name, so the author and licence lines get the whole width and the
    // page fits the smallest window.
    let top = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(app(language, version, window, cx))
        .child(publisher(language, window, cx));
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .text_sm()
        .child(top)
        .child(div().text_xs().child(ui::read("description", tr(language, Text::AppDescription))))
        .child(author_and_license(language))
        .child(links(session, language))
        .child(
            div()
                .text_size(px(FINE_PRINT))
                .text_color(muted)
                .child(ui::read("not-affiliated", tr(language, Text::NotAffiliated))),
        )
        .into_any_element()
}

/// A picture that plays its animation when clicked.
struct Playable {
    id: &'static str,
    still: &'static VectorPicture,
    motion: &'static AnimatedPicture,
    side: Pixels,
}

/// The current frame while it plays, the still picture otherwise.
fn playable(Playable { id, still, motion, side }: Playable, window: &mut Window, cx: &mut App) -> AnyElement {
    let picture = motion.frame(side, window, cx).unwrap_or_else(|| still.square(side, window, cx));
    div()
        .id(ElementId::Name(id.into()))
        .flex_none()
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            motion.play(cx);
            window.refresh();
        })
        .child(picture)
        .into_any_element()
}

/// The app's icon beside its name and version.
fn app(language: Language, version: String, window: &mut Window, cx: &mut App) -> AnyElement {
    let icon = Playable { id: "app-icon", still: &APP_ICON, motion: &APP_ICON_MOTION, side: px(APP_ICON_SIZE) };
    let icon = playable(icon, window, cx);
    let name =
        div().text_base().font_weight(FontWeight::SEMIBOLD).child(ui::read("app-name", tr(language, Text::AppName)));
    let version = div().text_xs().text_color(cx.theme().muted_foreground).child(ui::read("version", version));
    // The version line wraps rather than push Breren past the edge in the longer languages.
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_3()
        .child(icon)
        .child(div().min_w_0().child(name).child(version))
        .into_any_element()
}

/// The author, then the licence's name, a link to its text on GitHub: one line, so the page fits the
/// smallest window with the links under it on two.
fn author_and_license(language: Language) -> AnyElement {
    let name = Button::new("licence")
        .xsmall()
        .link()
        .label(LICENSE_NAME)
        .on_click(|_, _, cx| cx.open_url(&format!("{REPOSITORY}/blob/main/LICENSE")));
    let label = ui::read("licence-label", tr(language, Text::License));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_3()
        .text_xs()
        .child(ui::read("author", tr_with(language, Text::Author, &[AUTHOR])))
        .child(div().flex().items_center().gap_1().child(label).child(name))
        .into_any_element()
}

/// Breren's logo and name, the name a link to its site.
fn publisher(language: Language, window: &mut Window, cx: &mut App) -> AnyElement {
    let still = if cx.theme().is_dark() { &LOGO_DARK } else { &LOGO_LIGHT };
    let logo = playable(Playable { id: "breren-logo", still, motion: &LOGO_MOTION, side: px(LOGO_SIZE) }, window, cx);
    let label =
        div().text_color(cx.theme().muted_foreground).child(ui::read("published-by", tr(language, Text::PublishedBy)));
    let name = Button::new("breren").small().link().label("Breren").on_click(|_, _, cx| cx.open_url(COMPANY_URL));
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(logo)
        .child(div().flex().flex_col().items_start().text_xs().child(label).child(name))
        .into_any_element()
}

/// The project's pages, then the libraries' licences.
fn links(session: &Entity<Session>, language: Language) -> AnyElement {
    let session = session.clone();
    let third_party = Button::new("third-party")
        .xsmall()
        .ghost()
        .label(tr(language, Text::ThirdPartyLicences))
        .on_click(move |_, _, cx| session.update(cx, |session, cx| session.open_licences(THIRD_PARTY, cx)));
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
        .child(third_party)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_libraries_are_credited_with_their_licences() {
        for part in ["gpui-kit ", "rustls ", "Lucide icons", "\n# MIT\n", "\n# Apache-2.0\n"] {
            assert!(THIRD_PARTY.contains(part), "{part:?} is missing");
        }
    }
}
