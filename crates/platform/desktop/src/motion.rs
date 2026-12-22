/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 14:15:09.079145
+ Revised: 	2026/12/22 19:55:50.096611
*/

//! Whether Windows shows animations (Settings › Accessibility › Visual effects › Animation
//! effects): when it doesn't, the app plays none of its own. GPUI doesn't read it itself.

/// Whether animations are on; `true` when the setting can't be read, and elsewhere than Windows.
pub fn shows_animations() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{BOOL, TRUE};
        use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
        let mut on: BOOL = TRUE;
        #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
        // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL through the pointer, which points at a
        // live local of that type for the whole call.
        let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
        answer((read != 0).then_some(on != 0))
    }
    #[cfg(not(windows))]
    true
}

/// What Windows' answer means: the setting when it was read (`Some`); on, and logged, when it
/// wasn't.
#[cfg(any(windows, test))]
fn answer(read: Option<bool>) -> bool {
    read.unwrap_or_else(|| {
        let error = std::io::Error::last_os_error();
        tracing::warn!(target: "burnwarden::desktop", %error, "the animation setting couldn't be read; animations stay on");
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_read_is_taken_and_one_not_read_leaves_animations_on() {
        assert!(answer(Some(true)));
        assert!(!answer(Some(false)));
        assert!(answer(None), "unread means on");
    }
}
