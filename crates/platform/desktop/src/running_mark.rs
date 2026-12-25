/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:48:25.432297
+ Revised: 	2026/12/25 03:13:33.037565
*/

//! Named mutexes that mark the app as running, for the installer: Uninstall checks for the one
//! named after its install folder (`CheckForMutexes` in `packaging/windows/burnwarden.iss`) and
//! asks the user to quit first; Setup closes a running copy itself.
//! Named per folder, a copy elsewhere (a portable one, or the installer test's beside a real
//! install) never holds up another folder's uninstall. The plain name is held too, for the
//! uninstallers of 0.2.x, which check only that.
//! An all-users copy may be open in another person's session, where those names aren't seen, so the folder's
//! mark is also held for the whole computer (`Global\`), and the installer looks for both.
//! It isn't the single-instance lock (that is `platform/single-instance`); it only says "running".

use std::path::Path;

/// The plain mutex's name, which 0.2.x uninstallers check.
pub const RUNNING_MUTEX: &str = "claudemeter-running";

/// The mutex a copy in `folder` holds; `packaging/windows/burnwarden.iss` builds the same name
/// from `{app}`: the folder's path, ASCII-lowercased (Inno Setup's `Lowercase` changes only A-Z),
/// with `/` for `\` (a mutex name can't hold a backslash) and `;` for `,` (the installer's
/// mutex check takes a comma-separated list), after `claudemeter-running:`.
pub fn folder_mutex_name(folder: &Path) -> String {
    let path = folder.to_string_lossy().to_ascii_lowercase().replace('\\', "/").replace(',', ";");
    format!("{RUNNING_MUTEX}:{}", path.trim_end_matches('/'))
}

/// The name of the same mark for the whole computer, seen from every session.
pub fn computer_wide(name: &str) -> String {
    format!(r"Global\{name}")
}

/// Held until the process ends: the system closes the handles then, which is what the installer
/// relies on (Inno Setup's docs advise against closing them earlier).
pub struct RunningMark {
    #[cfg(windows)]
    _handles: Vec<isize>,
}

impl RunningMark {
    /// Creates (or opens) the plain mutex and the one named after this program's folder. A folder
    /// that can't be told is logged; the plain mark still holds. A mark that can't be made is logged and the
    /// others are still held; an error means none is.
    pub fn hold() -> std::io::Result<RunningMark> {
        let mut names = vec![RUNNING_MUTEX.to_owned()];
        match std::env::current_exe() {
            Ok(program) => names.extend(program.parent().map(folder_mutex_name)),
            Err(error) => {
                tracing::warn!(target: "burnwarden::desktop", %error, "the program's folder is unknown; only the plain running mark is held")
            }
        }
        #[cfg(windows)]
        {
            let mut handles: Vec<isize> = names.iter().filter_map(|name| one_mark(name, create_mutex)).collect();
            handles.extend(names[1..].iter().filter_map(|name| one_mark(&computer_wide(name), create_shared_mutex)));
            if handles.is_empty() {
                return Err(std::io::Error::other("no running mark could be made"));
            }
            Ok(RunningMark { _handles: handles })
        }
        #[cfg(not(windows))]
        {
            drop(names);
            Ok(RunningMark {})
        }
    }
}

/// One of the marks. Without it (a folder's name past the system's length limit, or one another account holds and lets
/// nobody open) the others still say "running": logged, not fatal.
#[cfg(windows)]
fn one_mark(name: &str, create: fn(&str) -> std::io::Result<isize>) -> Option<isize> {
    create(name)
        .inspect_err(|error| tracing::warn!(target: "burnwarden::desktop", %error, "a running mark couldn't be made"))
        .ok()
}

#[cfg(windows)]
fn create_mutex(name: &str) -> std::io::Result<isize> {
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    #[expect(unsafe_code, reason = "one reviewed Win32 call; see SAFETY")]
    // SAFETY: a null-terminated name and no security attributes; nothing of ours is kept.
    let handle = unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
    if handle.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(handle as isize)
}

/// Who may use a computer-wide mark: everybody may look (`SYNCHRONIZE`, what the installer's check asks for),
/// administrators and the system anything. Without it, only the account that made it could.
#[cfg(windows)]
const EVERYBODY_LOOKS: &str = "D:(A;;0x100000;;;WD)(A;;GA;;;BA)(A;;GA;;;SY)";

/// A mark other people's sessions see. It asks only to look, so a copy another account opened first is no obstacle:
/// both then hold the same mark, which goes when the last of them ends.
#[cfg(windows)]
#[expect(unsafe_code, reason = "three reviewed Win32 calls; see the SAFETY comments")]
fn create_shared_mutex(name: &str) -> std::io::Result<isize> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::Threading::{CreateMutexExW, SYNCHRONIZATION_SYNCHRONIZE};
    let [name, rights] = [name, EVERYBODY_LOOKS].map(|text| text.encode_utf16().chain(Some(0)).collect::<Vec<u16>>());
    let mut descriptor = std::ptr::null_mut();
    // SAFETY: a null-terminated text, and an output of ours that receives a block, freed below.
    let read = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            rights.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            std::ptr::null_mut(),
        )
    };
    if read == 0 {
        return Err(std::io::Error::last_os_error());
    }
    let attributes = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(0),
        lpSecurityDescriptor: descriptor,
        bInheritHandle: 0,
    };
    // SAFETY: the attributes, their descriptor and the null-terminated name outlive the call.
    let handle = unsafe { CreateMutexExW(&attributes, name.as_ptr(), 0, SYNCHRONIZATION_SYNCHRONIZE) };
    // Read before the free below, which may set another.
    let error = std::io::Error::last_os_error();
    // SAFETY: the block came from the first call and isn't used after this.
    unsafe { LocalFree(descriptor) };
    if handle.is_null() { Err(error) } else { Ok(handle as isize) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two copies may hold it (another person's, say), and what the installer asks for (to look) is granted.
    #[cfg(windows)]
    #[test]
    fn a_computer_wide_mark_is_held_twice_and_seen_by_whoever_looks() {
        let name = computer_wide(&format!("burnwarden-test-{}", std::process::id()));
        create_shared_mutex(&name).unwrap();
        create_shared_mutex(&name).unwrap();
        assert!(crate::setup_mark::mutex_exists(&name));
    }

    #[cfg(windows)]
    #[test]
    fn a_mark_that_cannot_be_made_is_left_out_not_fatal() {
        // A backslash is allowed only after a namespace's name.
        assert_eq!(one_mark(r"Global\no\such", create_shared_mutex), None);
    }

    #[test]
    fn a_folder_names_its_mutex_as_the_installer_does() {
        assert_eq!(
            folder_mutex_name(Path::new(r"C:\Users\Ada\AppData\Local\Programs\burnwarden")),
            "claudemeter-running:c:/users/ada/appdata/local/programs/burnwarden"
        );
        assert_eq!(folder_mutex_name(Path::new(r"D:\Ünïcode\")), "claudemeter-running:d:/Ünïcode");
        assert_eq!(folder_mutex_name(Path::new(r"E:\Smith, Ada\cm")), "claudemeter-running:e:/smith; ada/cm");
    }
}
