/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 13:40:54.489446
+ Revised: 	2026/12/27 14:08:33.939978
*/

//! The one way to change the language: a button with the flag and the name of the one in use, which
//! opens a list where each language is its flag and its own name. The kit's menu closes on a pick, on
//! Escape and on a press outside.

use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::{Anchor, AnyElement, App, IntoElement, ParentElement, Styled, Window, div, px, size};
use settings::Language;

use crate::{Text, VectorPicture, tr};

/// Every flag is drawn at this size, 3:2 like the drawings.
const FLAG_WIDTH: f32 = 21.;
const FLAG_HEIGHT: f32 = 14.;

static UNITED_KINGDOM: VectorPicture = VectorPicture::new("flag gb", include_bytes!("../../../../assets/flags/gb.svg"));
static SPAIN: VectorPicture = VectorPicture::new("flag es", include_bytes!("../../../../assets/flags/es.svg"));
static GALICIA: VectorPicture = VectorPicture::new("flag gl", include_bytes!("../../../../assets/flags/gl.svg"));

/// The picker, showing `current`; `pick` gets the language pressed in its list.
pub fn language_picker(
    current: Language,
    pick: impl Fn(Language, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let pick = Rc::new(pick);
    let label = format!("{}: {}", tr(current, Text::SectionLanguage), current.own_name());
    Button::new("language")
        .small()
        .outline()
        .accessibility_label(label)
        .child(flag_and(current.own_name(), current, window, cx))
        .dropdown_caret(true)
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            Language::ALL.into_iter().fold(menu, |menu, language| {
                let pick = pick.clone();
                let item =
                    PopupMenuItem::element(move |window, cx| flag_and(read_aloud(language), language, window, cx))
                        .checked(language == current)
                        .on_click(move |_, _, cx| pick(language, cx));
                menu.item(item)
            })
        })
        .into_any_element()
}

/// A language as every list shows it: its flag, then `name`.
fn flag_and(name: impl IntoElement, language: Language, window: &mut Window, cx: &mut App) -> AnyElement {
    div().flex().items_center().gap_2().child(flag(language, window, cx)).child(name).into_any_element()
}

/// The language's name for its item in the list. A text with an id is what a screen reader reads: the
/// kit's menu gives a drawn item no name of its own.
fn read_aloud(language: Language) -> gpui_kit::Text {
    gpui_kit::Text::new(language.code().into(), language.own_name().into())
}

/// The flag in a thin border, so a white one has an edge on a light page.
fn flag(language: Language, window: &mut Window, cx: &App) -> AnyElement {
    let picture = match language {
        Language::English => &UNITED_KINGDOM,
        Language::Spanish => &SPAIN,
        Language::Galician => &GALICIA,
    };
    let drawn = picture.sized(size(px(FLAG_WIDTH), px(FLAG_HEIGHT)), window, cx);
    div().flex_none().border_1().border_color(cx.theme().border).child(drawn).into_any_element()
}
