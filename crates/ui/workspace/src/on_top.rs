/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.380272
+ Revised: 	2026/12/22 19:55:58.874338
*/

//! Keeps the window above others while the setting is on. GPUI has no switch for an ordinary
//! window, so the native window gets it through the `desktop` crate.

use desktop::Stacking;
use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Whether the stacking was dealt with: false when the system refused it, so it is tried again
/// at the next change; a system without it counts as dealt with, as asking again can't help.
pub fn apply(window: &Window, stacking: Stacking) -> bool {
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => match desktop::set_stacking(handle.hwnd.get(), stacking) {
            Ok(()) => true,
            Err(error) => {
                tracing::error!(
                    target: "burnwarden::workspace", %error, ?stacking, "the window's stacking wasn't changed"
                );
                false
            }
        },
        _ => {
            tracing::warn!(target: "burnwarden::workspace", "keeping the window on top isn't supported on this system");
            true
        }
    }
}
