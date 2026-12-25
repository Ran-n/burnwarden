/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 01:33:06.198061
+ Revised: 	2026/12/25 01:33:06.198061
*/

//! Whether this process runs as the person whose desktop it is on. An administrator's run may not: where the person
//! isn't an administrator, Windows asks for an administrator's password, and the run is then that administrator's.
//! Told from the accounts in the two processes' tokens, never from the environment, which the person's programs set.

/// Whether this process's account is the one the desktop's shell (Explorer) runs as. `false` when that can't be told
/// (no shell, or one this account may not look at, which another person's is): logged.
pub fn runs_as_shell_owner() -> bool {
    imp::same_account().unwrap_or_else(|error| {
        tracing::info!(target: "burnwarden::update", %error, "whose desktop this is couldn't be told; it counts as another person's");
        false
    })
}

#[cfg(windows)]
#[expect(unsafe_code, reason = "reviewed Win32 calls; see the SAFETY comments")]
mod imp {
    use std::io;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{EqualSid, GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

    /// A handle closed when dropped.
    struct Owned(HANDLE);

    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: a handle this module opened, closed once, here.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// Room for a `TOKEN_USER` and the SID after it (at most 68 bytes), aligned for the pointer it starts with.
    type UserBuffer = [u64; 16];

    pub fn same_account() -> io::Result<bool> {
        // SAFETY: a pseudo-handle, which needs no closing.
        let mine = user_of(unsafe { GetCurrentProcess() })?;
        let shells = user_of(shell_process()?.0)?;
        // SAFETY: both buffers were filled in by `user_of` as a TOKEN_USER whose SID lies in the same buffer, which
        // hasn't moved out of reach: the SID pointers are read from the buffers' own first field below.
        Ok(unsafe { EqualSid(sid(&mine), sid(&shells)) } != 0)
    }

    fn shell_process() -> io::Result<Owned> {
        let mut pid = 0_u32;
        // SAFETY: no arguments; a window handle that may be null is checked before use, and `pid` is ours.
        unsafe {
            let window = GetShellWindow();
            if window.is_null() {
                return Err(io::Error::other("the desktop has no shell"));
            }
            GetWindowThreadProcessId(window, &mut pid);
        }
        // SAFETY: plain values; the handle is checked and owned.
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if process.is_null() { Err(io::Error::last_os_error()) } else { Ok(Owned(process)) }
    }

    /// The account in the process's token.
    fn user_of(process: HANDLE) -> io::Result<Box<UserBuffer>> {
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: an open process handle and an output of ours.
        if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = Owned(token);
        // Boxed: the SID pointer inside points into the buffer, which therefore must not move.
        let mut buffer: Box<UserBuffer> = Box::default();
        let (size, mut written) = (u32::try_from(size_of::<UserBuffer>()).unwrap_or(0), 0_u32);
        // SAFETY: the buffer is `size` bytes long and aligned for TOKEN_USER; the call writes no further.
        let read = unsafe { GetTokenInformation(token.0, TokenUser, buffer.as_mut_ptr().cast(), size, &mut written) };
        if read == 0 { Err(io::Error::last_os_error()) } else { Ok(buffer) }
    }

    fn sid(user: &UserBuffer) -> windows_sys::Win32::Security::PSID {
        // SAFETY: `user_of` returns only buffers that hold a TOKEN_USER at their start.
        unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn same_account() -> std::io::Result<bool> {
        Ok(true)
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn the_answer_is_an_account_comparison_not_a_failure_when_there_is_a_shell() {
        // A test run may have no desktop at all; with one, it is the tester's own.
        match super::imp::same_account() {
            Ok(same) => assert!(same, "the tests run as whoever is signed in"),
            Err(error) => assert!(!super::runs_as_shell_owner(), "{error}"),
        }
    }
}
