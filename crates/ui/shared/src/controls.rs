/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.357269
+ Revised: 	2026/12/27 20:21:32.382889
*/

//! Small building blocks used by several screens.

use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::{AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, Text, div, px};

/// Text a screen reader reads: GPUI gives a plain string none of its own. `id` names it among its
/// neighbours, and stays the same while a figure changes.
pub fn read(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Text {
    Text::new(id.into().into(), text.into())
}

/// The height of [`bar_button`], for a line that keeps its height with or without one.
pub const BAR_BUTTON_HEIGHT: f32 = 24.;
const BAR_BUTTON_PADDING: f32 = 10.;
const PAGE_BUTTON_HEIGHT: f32 = 28.;
const PAGE_BUTTON_PADDING: f32 = 12.;

/// A button with a label for a bar or a line of small text: the kit's smallest one, with room
/// around its label, which it otherwise leaves almost touching the edges.
pub fn bar_button(id: &'static str, label: impl Into<SharedString>) -> Button {
    Button::new(id).xsmall().label(label).h(px(BAR_BUTTON_HEIGHT)).px(px(BAR_BUTTON_PADDING))
}

/// A button with a label for a page's own actions, with the same care for room.
pub fn page_button(id: &'static str, label: impl Into<SharedString>) -> Button {
    Button::new(id).small().label(label).h(px(PAGE_BUTTON_HEIGHT)).px(px(PAGE_BUTTON_PADDING))
}

/// A flat button drawn on a [`problem_bar`]: the bar's own text colour, which a plain ghost button
/// (the page's text colour) doesn't keep readable on the danger red.
pub fn on_problem_bar(button: Button, cx: &App) -> Button {
    let theme = cx.theme();
    button.custom(
        ButtonCustomVariant::new(cx)
            .foreground(theme.danger_foreground)
            // The bar's own red: the kit's lighter hover red leaves white text under 4.5:1.
            .hover(theme.danger)
            .active(theme.danger),
    )
}

/// A heading over a block of content.
pub fn section_title(title: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(cx.theme().foreground)
        .child(own_words(title))
}

/// Text that is its own name: words said once in their block.
fn own_words(text: impl Into<SharedString>) -> Text {
    let text = text.into();
    read(text.clone(), text)
}

/// A group of a page: a softly raised panel in the theme's panel colour.
pub fn panel(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .p_3()
        .rounded(theme.radius_lg)
        .bg(theme.group_box)
        .border_1()
        .border_color(theme.border)
}

/// Panels side by side, all as tall as the tallest, each at least `basis` pixels wide and sharing
/// the room; the next one wraps under the row when the window is too narrow for it.
pub fn side_by_side(panels: impl IntoIterator<Item = AnyElement>, basis: f32) -> AnyElement {
    let column = |panel| div().flex_grow(1.).flex_basis(px(basis)).min_w_0().flex().child(panel);
    div().flex().flex_wrap().gap_2().children(panels.into_iter().map(column)).into_any_element()
}

/// A bar at the top of the window for something wrong, in the theme's danger colour.
pub fn problem_bar(cx: &App) -> Div {
    let theme = cx.theme();
    div().px_3().py_1p5().text_xs().bg(theme.danger).text_color(theme.danger_foreground)
}

/// A quiet centred message for panels with nothing to show yet.
pub fn empty_state(message: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .p_6()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(own_words(message))
}
