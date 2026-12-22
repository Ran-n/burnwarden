/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:46:38.241417
+ Revised: 	2026/12/22 18:25:10.413084
*/

//! Which Claude Code version runs here, from the `*Version` fields of Claude Code's own
//! `.claude.json`. Read-only, like the credentials file.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::config_dir;

/// `.claude.json` holds history and grows; past this it isn't read.
const SIZE_LIMIT: u64 = 32 * 1024 * 1024;

/// The newest Claude Code version this user has run; `None` when the file or the fields are missing.
pub fn installed_claude_code_version() -> Option<String> {
    let Some(path) = state_file() else {
        tracing::debug!(target: "burnwarden::sign_in", "no home folder; Claude Code's version is unknown");
        return None;
    };
    version_in(&path)
}

/// The file at `path`, read no further than one byte past [`SIZE_LIMIT`], so a file that is (or grows)
/// too large is told by its length and never read whole.
fn read_limited(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(std::fs::File::open(path)?, SIZE_LIMIT + 1), &mut bytes)?;
    Ok(bytes)
}

/// The newest version in the state file at `path`. Each reason it can't be given is logged: a
/// missing file is normal (Claude Code never ran here), the others are worth a warning.
fn version_in(path: &Path) -> Option<String> {
    let bytes = match read_limited(path) {
        Ok(bytes) if bytes.len() as u64 > SIZE_LIMIT => {
            tracing::warn!(target: "burnwarden::sign_in", "Claude Code's state file is too large to read");
            return None;
        }
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            tracing::debug!(target: "burnwarden::sign_in", "Claude Code's state file isn't there; its version is unknown");
            return None;
        }
        Err(error) => {
            tracing::warn!(target: "burnwarden::sign_in", %error, "Claude Code's state file unreadable");
            return None;
        }
    };
    let root: Value = match serde_json::from_slice(&bytes) {
        Ok(root) => root,
        Err(error) => {
            tracing::warn!(target: "burnwarden::sign_in", %error, "Claude Code's state file isn't JSON; its version is unknown");
            return None;
        }
    };
    let version = newest_in(&root);
    if version.is_none() {
        tracing::debug!(target: "burnwarden::sign_in", "Claude Code's state file has no version field");
    }
    version
}

/// `$CLAUDE_CONFIG_DIR/.claude.json`, else `~/.claude.json`.
fn state_file() -> Option<PathBuf> {
    match config_dir() {
        Some(folder) => Some(folder.join(".claude.json")),
        None => Some(directories::BaseDirs::new()?.home_dir().join(".claude.json")),
    }
}

/// The highest `major.minor.patch` among the top-level fields whose name ends in `Version`, from
/// the file's bytes: the tests' way in (the app reads the file through `installed_claude_code_version`,
/// which logs what it can't read).
#[cfg(test)]
fn newest_version(bytes: &[u8]) -> Option<String> {
    newest_in(&serde_json::from_slice(bytes).ok()?)
}

fn newest_in(root: &Value) -> Option<String> {
    root.as_object()?
        .iter()
        .filter(|(name, _)| name.ends_with("Version"))
        .filter_map(|(_, value)| value.as_str())
        .filter_map(|text| Some((numbers(text)?, text)))
        .max_by_key(|(numbers, _)| *numbers)
        .map(|(_, text)| text.to_owned())
}

fn numbers(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split('.').map(str::parse::<u32>);
    let version = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    parts.next().is_none().then_some(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_version_field_wins() {
        let file =
            br#"{"lastOnboardingVersion":"2.1.126","lastSeenVersion":"2.1.337","migrationVersion":11,"name":"9.9.9"}"#;
        assert_eq!(newest_version(file).as_deref(), Some("2.1.337"));
    }

    #[test]
    fn no_version_is_none() {
        assert_eq!(newest_version(br#"{"lastOnboardingVersion":"soon"}"#), None);
        assert_eq!(newest_version(b"not json"), None);
        assert_eq!(newest_version(br#"["2.1.1"]"#), None);
    }

    #[test]
    fn a_readable_state_file_gives_its_version() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(".claude.json");
        std::fs::write(&path, r#"{"lastSeenVersion":"2.1.337"}"#).unwrap();
        assert_eq!(version_in(&path).as_deref(), Some("2.1.337"));
    }

    #[test]
    fn a_missing_state_file_has_no_version() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(version_in(&folder.path().join("absent.json")), None);
    }

    #[test]
    fn an_oversize_state_file_is_not_read() {
        // Valid JSON with a version, padded past the limit: only the size check can refuse it.
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(".claude.json");
        let mut bytes = br#"{"lastSeenVersion":"2.1.337"}"#.to_vec();
        bytes.resize(SIZE_LIMIT as usize + 1, b' ');
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(version_in(&path), None);
    }

    #[test]
    fn an_unreadable_state_file_has_no_version() {
        // A folder where the file should be: its metadata reads, its contents don't.
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(version_in(folder.path()), None);
    }

    #[test]
    fn numbers_compare_as_numbers() {
        let file = br#"{"aVersion":"2.1.99","bVersion":"2.1.100"}"#;
        assert_eq!(newest_version(file).as_deref(), Some("2.1.100"));
    }
}
