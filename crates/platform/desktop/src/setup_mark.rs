/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:31:11.093063
+ Revised: 	2026/12/25 01:33:07.359371
*/

//! The mutex Setup holds while it runs (`SetupMutex=` in `packaging/windows/burnwarden.iss`): a
//! copy that starts meanwhile leaves the setup's note alone, so it never reports a setup still at
//! work as one that stopped part-way.

use std::time::{Duration, Instant};

/// The name Setup's mutex has; the installer script spells the same.
pub const SETUP_MUTEX: &str = "burnwarden-setup-running";

/// How often a running setup is looked for again while waiting for it to end.
const POLL: Duration = Duration::from_millis(100);

/// Waits up to `limit` for a running setup to end; true when one still runs after it. The app the
/// setup reopens starts a moment before the setup itself is gone, so the wait is short, not none.
pub fn setup_still_running(limit: Duration) -> bool {
    held_after(SETUP_MUTEX, limit)
}

/// Whether the mutex `name` is still held after waiting up to `limit` for it to go.
fn held_after(name: &str, limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    while mutex_exists(name) {
        if Instant::now() >= deadline {
            return true;
        }
        std::thread::sleep(POLL);
    }
    false
}

/// Whether a mutex of that name exists (in this session, or on the computer for a `Global\` one). One that can't be opened for any reason
/// but "not found" (refused access, say) exists all the same.
#[cfg(windows)]
pub(crate) fn mutex_exists(name: &str) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, GetLastError};
    use windows_sys::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    #[expect(unsafe_code, reason = "reviewed Win32 calls; see SAFETY")]
    // SAFETY: a null-terminated name; the handle, when one comes back, is closed at once.
    unsafe {
        let handle = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide.as_ptr());
        if handle.is_null() {
            return GetLastError() != ERROR_FILE_NOT_FOUND;
        }
        CloseHandle(handle);
    }
    true
}

#[cfg(not(windows))]
fn mutex_exists(_name: &str) -> bool {
    false
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_held_mutex_is_seen_and_a_missing_one_is_not() {
        let name = format!("burnwarden-test-mark-{}", std::process::id());
        assert!(!mutex_exists(&name));
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        #[expect(unsafe_code, reason = "test-only Win32 calls")]
        // SAFETY: a null-terminated name; the handle is closed before the test ends.
        let handle = unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
        assert!(!handle.is_null());
        assert!(mutex_exists(&name));
        #[expect(unsafe_code, reason = "test-only Win32 call")]
        // SAFETY: the handle made above.
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(handle)
        };
        assert!(!mutex_exists(&name));
    }

    #[test]
    fn the_wait_ends_at_once_without_the_mutex_and_at_the_limit_with_it() {
        let name = format!("burnwarden-test-wait-{}", std::process::id());
        let start = Instant::now();
        assert!(!held_after(&name, Duration::from_secs(5)));
        assert!(start.elapsed() < Duration::from_secs(1));
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        #[expect(unsafe_code, reason = "test-only Win32 calls")]
        // SAFETY: a null-terminated name; the handle is closed before the test ends.
        let handle = unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
        assert!(held_after(&name, Duration::from_millis(300)));
        #[expect(unsafe_code, reason = "test-only Win32 call")]
        // SAFETY: the handle made above.
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(handle)
        };
    }
}
