/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:03:08.264610
+ Revised: 	2026/12/20 00:23:15.264500
*/

//! The folders of claudemeter, the app's name up to 0.3.1: on the first start under the new name
//! each one (data, config, cache) is moved to its new place, so settings and logs carry over.
//! A move that fails (an older copy still running holds a file in it) leaves the old folder in use
//! for this run; the next start tries again.

use std::io;
use std::path::{Path, PathBuf};

/// The folder name under Breren's that every release up to 0.3.1 used.
pub const LEGACY_FOLDER: &str = "claudemeter";

/// What became of one folder, logged once logging is up.
#[derive(Debug)]
pub enum Adopted {
    /// Nothing to move: the new folder is there already, or there was never an old one.
    Nothing,
    Moved {
        from: PathBuf,
        /// The old app's own folder, emptied, couldn't be removed.
        parent_left: Option<io::Error>,
    },
    /// The old folder stays in use for this run.
    KeptOld { from: PathBuf, error: io::Error },
    /// Old log files that took the new prefix, and the first one that couldn't.
    LogsRenamed { count: usize, failed: Option<io::Error> },
}

/// The prefix of the old app's log files (`claudemeter.<date>.log`) and the new one.
const OLD_LOG_PREFIX: &str = "claudemeter.";
const LOG_PREFIX: &str = "burnwarden.";

/// The folder to use for `new`, moving `old` there first when only `old` exists.
pub fn adopt(old: &Path, new: &Path) -> (PathBuf, Adopted) {
    if new.exists() || !old.is_dir() {
        return (new.to_path_buf(), Adopted::Nothing);
    }
    match move_folder(old, new) {
        Ok(()) => {
            let parent_left = remove_if_empty(old.parent()).err();
            (new.to_path_buf(), Adopted::Moved { from: old.to_path_buf(), parent_left })
        }
        Err(error) => (old.to_path_buf(), Adopted::KeptOld { from: old.to_path_buf(), error }),
    }
}

/// [`adopt`] for the folders beside the data folder. An older copy still running holds its lock in
/// that one, which then stays (`data_fate`); these stay with it: moved from under that copy, they
/// would be made anew by its next save, and what it saves from then on would be lost.
pub fn adopt_with_data(data_fate: &Adopted, old: &Path, new: &Path) -> (PathBuf, Adopted) {
    if matches!(data_fate, Adopted::KeptOld { .. }) && !new.exists() && old.is_dir() {
        return (old.to_path_buf(), Adopted::Nothing);
    }
    adopt(old, new)
}

fn move_folder(old: &Path, new: &Path) -> io::Result<()> {
    if let Some(parent) = new.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(old, new)
}

/// The old app's own folder, once its last subfolder has moved; anything else in it keeps it.
fn remove_if_empty(folder: Option<&Path>) -> io::Result<()> {
    let Some(folder) = folder else { return Ok(()) };
    let is_empty = std::fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_none());
    if is_empty && folder.file_name().is_some_and(|name| name == LEGACY_FOLDER) {
        return std::fs::remove_dir(folder);
    }
    Ok(())
}

/// The old app's log files in `logs` take the new prefix, so the daily rotation, which only ever
/// deletes files of its own prefix, ages them out like the rest.
pub fn rename_old_logs(logs: &Path) -> Adopted {
    let entries = match std::fs::read_dir(logs) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Adopted::Nothing,
        Err(error) => return Adopted::LogsRenamed { count: 0, failed: Some(error) },
    };
    let (mut count, mut failed) = (0, None);
    for entry in entries {
        match entry.and_then(|entry| rename_old_log(&entry.path())) {
            Ok(renamed) => count += usize::from(renamed),
            Err(error) => failed = failed.or(Some(error)),
        }
    }
    if count == 0 && failed.is_none() { Adopted::Nothing } else { Adopted::LogsRenamed { count, failed } }
}

/// Whether the file was an old log and took the new prefix.
fn rename_old_log(path: &Path) -> io::Result<bool> {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let Some(rest) = name.strip_prefix(OLD_LOG_PREFIX) else { return Ok(false) };
    // Where the day has a log of the new name too, the old one keeps its name behind the prefix.
    let names = [format!("{LOG_PREFIX}{rest}"), format!("{LOG_PREFIX}{name}")];
    let Some(target) = names.iter().map(|name| path.with_file_name(name)).find(|target| !target.exists()) else {
        return Ok(false);
    };
    std::fs::rename(path, target).map(|()| true)
}

/// Logs each folder's fate; called once logging is up.
pub fn log(adopted: &[Adopted]) {
    for fate in adopted {
        match fate {
            Adopted::Nothing => {}
            Adopted::Moved { from, parent_left } => {
                tracing::info!(target: "burnwarden", folder = %folder_name(from), "claudemeter's folder moved to Burnwarden's");
                if let Some(error) = parent_left {
                    tracing::warn!(target: "burnwarden", %error, "claudemeter's emptied folder couldn't be removed");
                }
            }
            Adopted::LogsRenamed { count, failed } => {
                tracing::info!(target: "burnwarden", count, "claudemeter's log files renamed");
                if let Some(error) = failed {
                    tracing::warn!(target: "burnwarden", %error, "a log file of claudemeter's couldn't be renamed");
                }
            }
            Adopted::KeptOld { from, error } => tracing::warn!(
                target: "burnwarden",
                folder = %folder_name(from),
                %error,
                "claudemeter's folder couldn't be moved; it stays in use until the next start"
            ),
        }
    }
}

/// The folder's own name (data, config, cache), never its full path: that holds the user's name.
fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("Breren").join(LEGACY_FOLDER).join("config");
        let new = root.path().join("Breren").join("burnwarden").join("config");
        (root, old, new)
    }

    #[test]
    fn the_old_folder_moves_with_its_files_and_the_empty_parent_goes() {
        let (_root, old, new) = folders();
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("settings.json"), b"{}").unwrap();
        let (used, fate) = adopt(&old, &new);
        assert_eq!(used, new);
        assert!(matches!(fate, Adopted::Moved { .. }), "{fate:?}");
        assert_eq!(std::fs::read(new.join("settings.json")).unwrap(), b"{}");
        assert!(!old.exists() && !old.parent().unwrap().exists());
    }

    #[test]
    fn a_parent_still_holding_another_folder_stays() {
        let (_root, old, new) = folders();
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(old.with_file_name("data")).unwrap();
        adopt(&old, &new);
        assert!(old.with_file_name("data").exists());
    }

    #[test]
    fn an_existing_new_folder_is_kept_and_the_old_left_alone() {
        let (_root, old, new) = folders();
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        let (used, fate) = adopt(&old, &new);
        assert_eq!(used, new);
        assert!(matches!(fate, Adopted::Nothing));
        assert!(old.exists());
    }

    #[test]
    fn old_logs_take_the_new_prefix_and_others_stay() {
        let folder = tempfile::tempdir().unwrap();
        for name in
            ["claudemeter.2026-12-14.log", "claudemeter.2026-12-15.log", "burnwarden.2026-12-15.log", "notes.txt"]
        {
            std::fs::write(folder.path().join(name), name).unwrap();
        }
        let fate = rename_old_logs(folder.path());
        assert!(matches!(fate, Adopted::LogsRenamed { count: 2, failed: None }), "{fate:?}");
        let read = |name: &str| std::fs::read_to_string(folder.path().join(name)).unwrap();
        assert_eq!(read("burnwarden.2026-12-14.log"), "claudemeter.2026-12-14.log");
        assert_eq!(read("burnwarden.2026-12-15.log"), "burnwarden.2026-12-15.log", "an existing file keeps its name");
        assert_eq!(read("burnwarden.claudemeter.2026-12-15.log"), "claudemeter.2026-12-15.log");
        assert!(folder.path().join("notes.txt").exists());
    }

    #[test]
    fn no_logs_folder_is_nothing_to_rename() {
        assert!(matches!(rename_old_logs(Path::new("does/not/exist")), Adopted::Nothing));
    }

    #[test]
    fn no_old_folder_means_the_new_one() {
        let (_root, old, new) = folders();
        let (used, fate) = adopt(&old, &new);
        assert_eq!(used, new);
        assert!(matches!(fate, Adopted::Nothing));
    }

    #[test]
    fn while_the_data_folder_stays_the_others_stay_with_it() {
        let (_root, old, new) = folders();
        std::fs::create_dir_all(&old).unwrap();
        let kept = Adopted::KeptOld { from: old.with_file_name("data"), error: io::Error::other("in use") };
        assert_eq!(adopt_with_data(&kept, &old, &new).0, old);
        assert!(old.exists() && !new.exists());
        let (used, fate) = adopt_with_data(&Adopted::Nothing, &old, &new);
        assert!(used == new && matches!(fate, Adopted::Moved { .. }), "{fate:?}");
        assert_eq!(adopt_with_data(&kept, &old, &new).0, new, "moved already: the new one is used");
    }

    /// A file held open without sharing (as a running older copy holds its lock) stops the move
    /// on Windows: the old folder stays in use.
    #[cfg(windows)]
    #[test]
    fn a_folder_in_use_stays_in_use() {
        use std::os::windows::fs::OpenOptionsExt;
        let (_root, old, new) = folders();
        std::fs::create_dir_all(&old).unwrap();
        let _held = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(old.join("held"))
            .unwrap();
        let (used, fate) = adopt(&old, &new);
        assert_eq!(used, old);
        assert!(matches!(fate, Adopted::KeptOld { .. }), "{fate:?}");
    }
}
