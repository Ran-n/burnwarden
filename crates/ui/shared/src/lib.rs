/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.507933
+ Revised: 	2026/12/21 13:39:33.949682
*/

//! What every screen of BurnWarden shares: words, formats, theme and small controls.

mod assets;
mod controls;
mod format;
mod i18n;
mod theme;
mod vector_picture;

pub use assets::AppAssets;
pub use controls::{empty_state, panel, problem_bar, section_title, side_by_side};
pub use format::{
    format_clock, format_countdown, format_date, format_decimal, format_live, format_moment, format_money,
    format_percent, reset_line,
};
pub use i18n::{Text, http_reason, tr, tr_with};
pub use theme::apply_theme;
pub use vector_picture::VectorPicture;
