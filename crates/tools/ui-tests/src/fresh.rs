/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.515683
+ Revised: 	2026/12/27 20:21:30.587793
*/

//! Whether the app under test was built from the sources as they are now.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::app::app_binary;

/// Testing an old build would pass or fail for the wrong reasons. What it was built from is cargo's own
/// list beside the program (`burnwarden.d`).
pub fn ensure_fresh_binary() -> Result<(), String> {
    let binary = app_binary();
    let rebuild = |why: &str| format!("the app binary {why}; run cargo build -p burnwarden first");
    let built = changed(&binary).ok_or_else(|| rebuild("is missing"))?;
    let list =
        std::fs::read_to_string(binary.with_extension("d")).map_err(|_| rebuild("has no list of its sources"))?;
    let is_newer = |source: &PathBuf| changed(source).is_none_or(|time| built < time);
    match sources(&list).into_iter().find(is_newer) {
        Some(source) => Err(rebuild(&format!("is older than its source ({} changed)", source.display()))),
        None => Ok(()),
    }
}

/// When the file last changed; `None` for one that is gone.
fn changed(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|meta| meta.modified()).ok()
}

/// The files after `program:` in cargo's list, where a space inside a path has a backslash before it.
fn sources(list: &str) -> Vec<PathBuf> {
    let Some((_, files)) = list.lines().next().and_then(|line| line.split_once(": ")) else { return Vec::new() };
    let kept = files.replace("\\ ", "\0");
    kept.split(' ').filter(|file| !file.is_empty()).map(|file| PathBuf::from(file.replace('\0', " "))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_read_with_its_spaces() {
        let list = "D:\\t\\app.exe: D:\\a\\main.rs D:\\my\\ code\\b.svg\n";
        assert_eq!(sources(list), [PathBuf::from("D:\\a\\main.rs"), PathBuf::from("D:\\my code\\b.svg")]);
        assert!(sources("").is_empty());
    }
}
