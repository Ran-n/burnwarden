/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 14:15:09.079145
+ Revised: 	2026/12/22 14:29:15.255907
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
        if read == 0 {
            tracing::warn!(target: "burnwarden::desktop", error = %std::io::Error::last_os_error(), "the animation setting couldn't be read; animations stay on");
            return true;
        }
        on != 0
    }
    #[cfg(not(windows))]
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_reads_without_failing() {
        // Either answer is right; reading it must not panic or need anything set up.
        let _ = shows_animations();
    }
}
