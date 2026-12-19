/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.336942
+ Revised: 	2026/12/20 00:23:14.956441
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

/// This program's entry, as the app writes it.
fn own_entry() -> std::io::Result<LogonEntry> {
    let program = std::env::current_exe()?;
    Ok(LogonEntry { name: entry_name(&program).to_owned(), program, arguments: vec![MINIMIZED.to_owned()] })
}

/// Under the test driver, or a copy kept in a folder of its own.
fn is_apart() -> bool {
    crate::driver::is_active() || crate::paths::home_override().is_some()
}

/// Whether the system starts this program at logon: what the setting was when the settings file
/// that said so is lost. Not knowing counts as no.
pub fn is_on() -> bool {
    !is_apart()
        && own_entry().and_then(|entry| entry.is_ours()).unwrap_or_else(|error| {
            tracing::warn!(target: "burnwarden::logon", %error, "start at logon couldn't be read");
            false
        })
}

/// Nothing under the test driver, and nothing for a copy kept in a folder of its own: neither may
/// touch the user's real entry.
pub fn sync() -> LogonSync {
    Arc::new(|choice: LogonChoice| {
        if is_apart() {
            return Ok(());
        }
        let entry = own_entry()?;
        let wish = match choice {
            LogonChoice::On => LogonWish::Present,
            LogonChoice::Off => LogonWish::Absent,
        };
        if entry.sync(wish)? {
            tracing::info!(target: "burnwarden::logon", ?choice, "start at logon changed");
        }
        // A copy that updated itself from claudemeter left its old entry: this program's only.
        let is_legacy = entry.name == LEGACY_NAME;
        let legacy = LogonEntry { name: LEGACY_NAME.to_owned(), ..entry };
        if !is_legacy && legacy.remove_if_ours()? {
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
