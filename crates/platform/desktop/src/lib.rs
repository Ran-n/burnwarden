/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.996973
+ Revised: 	2026/12/27 20:21:30.354461
*/

//! What the app needs from Windows: the logon entry, the installed-app record, replacing the
//! running program, whether animations are on, window stacking, cloaking, hiding, showing and
//! moving, the console, and the installer's running mark. Knows nothing of releases or signatures.

mod autostart;
mod console;
mod elevate;
mod error_box;
mod fresh;
mod launch;
mod leftovers;
mod motion;
mod probe;
#[cfg(all(windows, feature = "test-window"))]
pub mod real_input;
mod record;
mod replace;
mod running_mark;
mod setup_mark;
mod shell;
mod shell_owner;
mod swap;
#[cfg(feature = "test-window")]
pub mod test_window;
mod window;

pub use autostart::{LogonEntry, LogonWish};
pub use console::attach_parent_console;
pub use elevate::{ERROR_CANCELLED, ERROR_REFUSED_BY_POLICY, join_arguments, quote_argument, run_elevated};
pub use error_box::show_error_box;
pub use fresh::{copy_fresh, create_fresh, write_fresh};
pub use launch::{launch_detached, launch_detached_unpacking_in};
pub use leftovers::remove_leftovers;
pub use motion::shows_animations;
pub use probe::probe_beside;
pub use record::{Hive, RecordFields, UninstallEntry};
pub use replace::{replace_program, schedule_removal};
pub use running_mark::{RUNNING_MUTEX, RunningMark, folder_mutex_name};
pub use setup_mark::{SETUP_MUTEX, setup_still_running};
pub use shell::{has_taskbar, open_file};
pub use shell_owner::runs_as_shell_owner;
pub use swap::{ASIDE, STAGED, StdOps, SwapOps, sibling, swap_in};
pub use window::{
    Stacking, WindowSpan, hide_window, is_being_dragged, move_to_main_screen, move_window, request_close, set_stacking,
    set_window_span, show_hidden, show_window, window_span,
};
