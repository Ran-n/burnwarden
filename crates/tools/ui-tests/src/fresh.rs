/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.515683
+ Revised: 	2026/12/20 00:23:19.350890
*/

//! Whether the app under test was built from the sources as they are now.

use std::path::Path;

use crate::app::app_binary;

/// Sources under `crates/` that never go into the app: the tests' own crate, build output, and the
/// test-only window code of `platform/desktop` (feature `test-window`, which the app doesn't enable).
const NOT_IN_THE_APP: [&str; 5] = ["ui-tests", "target", "test_window.rs", "real_input.rs", "real_input"];

/// What the app is built from; the README's pictures, also under `assets/`, aren't part of it.
const BUILT_INTO_THE_APP: [&str; 5] = ["crates", "assets/icon", "assets/theme", "assets/branding", "assets/credits"];

/// The newest change to the app's sources.
fn newest_source(folder: &Path) -> std::time::SystemTime {
    let mut newest = std::time::SystemTime::UNIX_EPOCH;
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if NOT_IN_THE_APP.iter().any(|name| path.ends_with(name)) {
            continue;
        }
        let time = if path.is_dir() {
            newest_source(&path)
        } else {
            entry.metadata().and_then(|meta| meta.modified()).unwrap_or(std::time::SystemTime::UNIX_EPOCH)
        };
        newest = newest.max(time);
    }
    newest
}

/// Testing an old build would pass or fail for the wrong reasons.
pub(crate) fn ensure_fresh_binary() -> Result<(), String> {
    let binary = app_binary();
    let built = std::fs::metadata(&binary)
        .and_then(|meta| meta.modified())
        .map_err(|_| format!("{} is missing; run cargo build -p burnwarden first", binary.display()))?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let sources = BUILT_INTO_THE_APP.iter().map(|folder| newest_source(&root.join(folder))).max();
    if sources.is_some_and(|sources| built < sources) {
        return Err("the app binary is older than its source; run cargo build -p burnwarden first".to_owned());
    }
    Ok(())
}
