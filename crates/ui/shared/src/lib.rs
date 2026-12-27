/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.507933
+ Revised: 	2026/12/27 20:21:32.579418
*/

//! What every screen of BurnWarden shares: words, formats, theme and small controls.

mod animated_picture;
mod assets;
mod controls;
mod format;
mod i18n;
mod languages;
mod theme;
mod vector_picture;

pub use animated_picture::{AnimatedPicture, FrameSvg, Scheme, plays_asked};
pub use assets::AppAssets;
pub use controls::{
    BAR_BUTTON_HEIGHT, bar_button, empty_state, on_problem_bar, page_button, panel, problem_bar, read, section_title,
    side_by_side,
};
pub use format::{
    format_clock, format_countdown, format_date, format_decimal, format_left, format_live, format_moment, format_money,
    format_percent, reset_line,
};
pub use i18n::{Text, http_reason, tr, tr_with};
pub use languages::language_picker;
pub use theme::{apply_theme, gold_text, green_text};
pub use vector_picture::VectorPicture;
