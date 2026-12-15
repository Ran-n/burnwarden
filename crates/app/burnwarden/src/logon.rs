/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.336942
+ Revised: 	2026/12/15 20:03:08.929401
*/

//! The start-at-logon entry: this program, hidden in the tray.

use std::path::Path;
use std::sync::Arc;

use desktop::{LogonEntry, LogonWish};
use session::{LogonChoice, LogonSync};

use crate::cli::MINIMIZED;

const NAME: &str = "burnwarden";
/// The entry's name up to 0.3.1, when the app was claudemeter.
const LEGACY_NAME: &str = "claudemeter";

/// The entry's name for `program`: a copy still called claudemeter.exe (an installed copy that
/// updated itself from 0.3.1 or older) keeps the old name, which its old uninstaller removes;
/// every other copy uses the new one.
fn entry_name(program: &Path) -> &'static str {
    let stem = program.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if stem.eq_ignore_ascii_case(LEGACY_NAME) { LEGACY_NAME } else { NAME }
}

/// Nothing under the test driver, and nothing for a copy kept in a folder of its own: neither may
/// touch the user's real entry.
pub fn sync() -> LogonSync {
    let is_apart = crate::driver::is_active() || crate::paths::home_override().is_some();
    Arc::new(move |choice: LogonChoice| {
        if is_apart {
            return Ok(());
        }
        let program = std::env::current_exe()?;
        let name = entry_name(&program);
        let entry = LogonEntry { name: name.to_owned(), program, arguments: vec![MINIMIZED.to_owned()] };
        let wish = match choice {
            LogonChoice::On => LogonWish::Present,
            LogonChoice::Off => LogonWish::Absent,
        };
        if entry.sync(wish)? {
            tracing::info!(target: "burnwarden::logon", ?choice, "start at logon changed");
        }
        // A copy that updated itself from claudemeter left its old entry: this program's only.
        let legacy = LogonEntry { name: LEGACY_NAME.to_owned(), ..entry };
        if name != LEGACY_NAME && legacy.remove_if_ours()? {
            tracing::info!(target: "burnwarden::logon", "claudemeter's start-at-logon entry removed");
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_still_called_claudemeter_keeps_the_old_entry_name() {
        assert_eq!(entry_name(Path::new(r"C:\Programs\claudemeter\claudemeter.exe")), "claudemeter");
        assert_eq!(entry_name(Path::new(r"C:\Programs\claudemeter\ClaudeMeter.EXE")), "claudemeter");
    }

    #[test]
    fn every_other_copy_uses_the_new_name() {
        assert_eq!(entry_name(Path::new(r"C:\Programs\burnwarden\burnwarden.exe")), "burnwarden");
        assert_eq!(entry_name(Path::new(r"D:\claudemeter-0.3.1-windows-x86_64-portable.exe")), "burnwarden");
        assert_eq!(entry_name(Path::new(r"D:\tools\usage.exe")), "burnwarden");
    }
}
