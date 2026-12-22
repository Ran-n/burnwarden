/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.159082
+ Revised: 	2026/12/22 18:25:10.384718
*/

/// Shows a window that was created hidden, cloaked: it renders (so it can be captured and receive
/// posted messages) but never appears on screen, in the taskbar or in Alt+Tab, and never takes
/// the focus. (It stays on the desktop: GPUI ignores posted clicks on a window beyond its edge.)
/// For the rendered UI tests. `hwnd` is the Win32 window handle; elsewhere nothing happens.
/// A failed cloak is logged, not returned: the window then stays hidden, so the test's capture
/// fails and says so.
pub fn show_hidden(hwnd: isize) {
    if let Err(error) = try_show_hidden(hwnd) {
        tracing::warn!(target: "burnwarden::desktop", %error, "the test window could not be cloaked");
    }
}

/// An HRESULT as an error: zero is S_OK, anything else a failure code (not an OS error number, so it
/// is shown as the code itself).
#[cfg(any(windows, test))]
fn hresult_error(result: i32, what: &str) -> Option<std::io::Error> {
    (result != 0).then(|| std::io::Error::other(format!("{what} failed (HRESULT {:#010x})", result.cast_unsigned())))
}

/// [`show_hidden`] with the failure returned. Only `DwmSetWindowAttribute`'s result signals
/// failure: `ShowWindow` returns the window's previous visibility, so its result isn't checked.
#[cfg(windows)]
#[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
pub fn try_show_hidden(hwnd: isize) -> std::io::Result<()> {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow};
    let window = hwnd as windows_sys::Win32::Foundation::HWND;
    let cloak: i32 = 1;
    // SAFETY: plain Win32 calls on a window handle owned by this process; the attribute value is
    // a local BOOL that outlives the call, and its size is passed alongside.
    let result = unsafe {
        DwmSetWindowAttribute(window, DWMWA_CLOAK as u32, (&cloak as *const i32).cast(), size_of::<i32>() as u32)
    };
    if let Some(error) = hresult_error(result, "cloaking the window") {
        return Err(error);
    }
    // SAFETY: as above; a plain show on the same handle.
    unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    Ok(())
}

/// Elsewhere there is no cloaked window to show.
#[cfg(not(windows))]
pub fn try_show_hidden(hwnd: isize) -> std::io::Result<()> {
    let _ = hwnd;
    Ok(())
}

/// Asks Windows to show the window `hwnd` again; posted, as [`hide_window`] is. Elsewhere than
/// Windows it reports that it isn't supported.
pub fn show_window(hwnd: isize) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 call; see SAFETY")]
    // SAFETY: one Win32 call on a window handle owned by this process; no memory is passed.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SW_SHOW, ShowWindowAsync};
        if ShowWindowAsync(hwnd as windows_sys::Win32::Foundation::HWND, SW_SHOW) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

/// Asks Windows to hide the window `hwnd`. Posted, not done at once: the focus change it brings is
/// delivered later through the message loop, so the caller's UI isn't re-entered mid-update.
/// Elsewhere than Windows it reports that it isn't supported.
pub fn hide_window(hwnd: isize) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 call; see SAFETY")]
    // SAFETY: one Win32 call on a window handle owned by this process; no memory is passed.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindowAsync};
        if ShowWindowAsync(hwnd as windows_sys::Win32::Foundation::HWND, SW_HIDE) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

/// Moves the window `hwnd` to `x`, `y` on the screen, in physical pixels, keeping its size, its
/// place among the others and the focus. Elsewhere than Windows it reports that it isn't supported.
pub fn move_window(hwnd: isize, x: i32, y: i32) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 call; see SAFETY")]
    // SAFETY: one Win32 call on a window handle owned by this process; no memory is passed.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos};
        let window = hwnd as windows_sys::Win32::Foundation::HWND;
        if SetWindowPos(window, std::ptr::null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, x, y);
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

/// Moves the window `hwnd` to `offset` (in 96-DPI pixels) from the main screen's top left corner,
/// scaled to that screen's own DPI, keeping its size, its place among the others and the focus.
pub fn move_to_main_screen(hwnd: isize, offset: (i32, i32)) -> std::io::Result<()> {
    let (left, top, dpi) = main_screen()?;
    move_window(hwnd, left + scaled(offset.0, dpi), top + scaled(offset.1, dpi))
}

/// `value` 96-DPI pixels at `dpi`.
fn scaled(value: i32, dpi: u32) -> i32 {
    (i64::from(value) * i64::from(dpi) / 96) as i32
}

/// The main screen's top left corner, in physical pixels, and its DPI.
fn main_screen() -> std::io::Result<(i32, i32, u32)> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: the monitor handle comes from the system; `info` and the DPI outputs are local values
    // sized and initialised as the calls require.
    unsafe {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
        };
        use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
        // The main screen is the one at the virtual screen's origin.
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "the main screen couldn't be read"));
        }
        let (mut dpi_x, mut dpi_y) = (96, 96);
        let read = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        if read != 0 {
            return Err(std::io::Error::other(format!("the main screen's DPI couldn't be read (HRESULT {read:#x})")));
        }
        Ok((info.rcMonitor.left, info.rcMonitor.top, dpi_x))
    }
    #[cfg(not(windows))]
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
}

/// A window's place from top to bottom, and its screen's (without the taskbar), in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSpan {
    pub top: i32,
    pub height: i32,
    pub screen_top: i32,
    pub screen_bottom: i32,
}

/// Where the window `hwnd` is from top to bottom. Elsewhere than Windows it reports that it isn't
/// supported.
pub fn window_span(hwnd: isize) -> std::io::Result<WindowSpan> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: the window belongs to this process and the monitor handle comes from the system;
    // both outputs are local values sized and initialised as the calls require.
    unsafe {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let window = hwnd as windows_sys::Win32::Foundation::HWND;
        let mut place: RECT = std::mem::zeroed();
        if GetWindowRect(window, &mut place) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "the window's screen couldn't be read"));
        }
        let (top, height) = (place.top, place.bottom - place.top);
        Ok(WindowSpan { top, height, screen_top: info.rcWork.top, screen_bottom: info.rcWork.bottom })
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

/// Whether the window `hwnd` is being moved or resized by hand. Elsewhere than Windows, never.
pub fn is_being_dragged(hwnd: isize) -> bool {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: a window handle owned by this process; the output is a local value sized and
    // initialised as the call requires.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GUI_INMOVESIZE, GUITHREADINFO, GetGUIThreadInfo, GetWindowThreadProcessId,
        };
        let window = hwnd as windows_sys::Win32::Foundation::HWND;
        let mut info: GUITHREADINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        let thread = GetWindowThreadProcessId(window, std::ptr::null_mut());
        GetGUIThreadInfo(thread, &mut info) != 0 && info.flags & GUI_INMOVESIZE != 0
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
        false
    }
}

/// Moves the window `hwnd` up or down to `top` and makes it `height` tall, in physical pixels,
/// keeping its left edge, its width, its place among the others and the focus.
pub fn set_window_span(hwnd: isize, top: i32, height: i32) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: Win32 calls on a window handle owned by this process; the rectangle is a local value.
    unsafe {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
        let window = hwnd as windows_sys::Win32::Foundation::HWND;
        let mut place: RECT = std::mem::zeroed();
        if GetWindowRect(window, &mut place) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let (width, flags) = (place.right - place.left, SWP_NOZORDER | SWP_NOACTIVATE);
        if SetWindowPos(window, std::ptr::null_mut(), place.left, top, width, height, flags) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, top, height);
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

/// Asks the window `hwnd` to close, as its system close does (`WM_CLOSE`, posted): the app's own
/// close handling then decides what closing means.
pub fn request_close(hwnd: isize) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
    // SAFETY: posting a message copies its two integers; nothing of ours is borrowed.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
        if PostMessageW(hwnd as windows_sys::Win32::Foundation::HWND, WM_CLOSE, 0, 0) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

/// Where a window sits among the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stacking {
    /// Above every ordinary window.
    OnTop,
    /// Among the others, as usual.
    Normal,
}

/// Puts the window `hwnd` on top or back among the others. Elsewhere than Windows it reports
/// that it isn't supported.
pub fn set_stacking(hwnd: isize, stacking: Stacking) -> std::io::Result<()> {
    #[cfg(windows)]
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: one Win32 call on a window handle owned by this process; no memory is passed.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
        };
        let after = match stacking {
            Stacking::OnTop => HWND_TOPMOST,
            Stacking::Normal => HWND_NOTOPMOST,
        };
        let window = hwnd as windows_sys::Win32::Foundation::HWND;
        if SetWindowPos(window, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, stacking);
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "only on Windows"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hresult_failure_shows_its_code_and_success_is_no_error() {
        assert!(hresult_error(0, "cloaking the window").is_none());
        let error = hresult_error(0x8007_0005_u32.cast_signed(), "cloaking the window").unwrap();
        assert_eq!(error.to_string(), "cloaking the window failed (HRESULT 0x80070005)");
    }

    #[test]
    fn a_place_is_scaled_to_the_screen() {
        assert_eq!(scaled(80, 96), 80);
        assert_eq!(scaled(80, 144), 120);
        assert_eq!(scaled(-60, 192), -120);
    }
}
