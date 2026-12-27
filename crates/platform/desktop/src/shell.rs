/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 20:21:26.640983
+ Revised: 	2026/12/27 20:21:26.640983
*/

//! Two things asked of Windows' shell: opening a file as a double-click would, and whether the taskbar
//! is there yet to take a tray icon.

use std::io;
use std::path::Path;

/// Opens `file` in the program the user has for it. The error never holds the path.
#[cfg(windows)]
pub fn open_file(file: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    /// Up to this the answer is an error, not a handle.
    const LAST_ERROR: isize = 32;
    let path: Vec<u16> = file.as_os_str().encode_wide().chain(Some(0)).collect();
    let none = std::ptr::null();
    #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
    // SAFETY: `path` is a NUL-terminated UTF-16 buffer that lives until the call returns; every other
    // pointer may be null (no window, the default verb, no arguments, the current folder).
    let answer = unsafe { ShellExecuteW(std::ptr::null_mut(), none, path.as_ptr(), none, none, SW_SHOWNORMAL) };
    if answer as isize > LAST_ERROR { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(windows))]
pub fn open_file(_: &Path) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

/// Whether the taskbar exists; right after a logon it may not yet. Always `true` elsewhere.
pub fn has_taskbar() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
        let class: Vec<u16> = "Shell_TrayWnd".encode_utf16().chain(Some(0)).collect();
        #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
        // SAFETY: the class name is a NUL-terminated UTF-16 buffer that lives until the call returns, and
        // a null title means any.
        let taskbar = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
        !taskbar.is_null()
    }
    #[cfg(not(windows))]
    true
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_gone_is_an_error_without_its_path() {
        let gone = tempfile::tempdir().unwrap().path().join("gone.burnwarden-test");
        let error = open_file(&gone).unwrap_err().to_string();
        assert!(!error.contains("gone"), "{error}");
    }
}
