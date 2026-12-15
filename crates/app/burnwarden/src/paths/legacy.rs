/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:03:08.264610
+ Revised: 	2026/12/15 20:03:08.264610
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
    },
    /// The old folder stays in use for this run.
    KeptOld {
        from: PathBuf,
        error: io::Error,
    },
}

/// The folder to use for `new`, moving `old` there first when only `old` exists.
pub fn adopt(old: &Path, new: &Path) -> (PathBuf, Adopted) {
    if new.exists() || !old.is_dir() {
        return (new.to_path_buf(), Adopted::Nothing);
    }
    match move_folder(old, new) {
        Ok(()) => {
            remove_if_empty(old.parent());
            (new.to_path_buf(), Adopted::Moved { from: old.to_path_buf() })
        }
        Err(error) => (old.to_path_buf(), Adopted::KeptOld { from: old.to_path_buf(), error }),
    }
}

fn move_folder(old: &Path, new: &Path) -> io::Result<()> {
    if let Some(parent) = new.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(old, new)
}

/// The old app's own folder, once its last subfolder has moved; anything else in it keeps it.
fn remove_if_empty(folder: Option<&Path>) {
    let Some(folder) = folder else { return };
    let is_empty = std::fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_none());
    if is_empty && folder.file_name().is_some_and(|name| name == LEGACY_FOLDER) {
        // A failure only leaves an empty folder behind; logged later with the move.
        let _ = std::fs::remove_dir(folder);
    }
}

/// Logs each folder's fate; called once logging is up.
pub fn log(adopted: &[Adopted]) {
    for fate in adopted {
        match fate {
            Adopted::Nothing => {}
            Adopted::Moved { from } => {
                tracing::info!(target: "burnwarden", folder = %folder_name(from), "claudemeter's folder moved to Burnwarden's");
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
    fn no_old_folder_means_the_new_one() {
        let (_root, old, new) = folders();
        let (used, fate) = adopt(&old, &new);
        assert_eq!(used, new);
        assert!(matches!(fate, Adopted::Nothing));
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
