/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.633296
+ Revised: 	2026/12/27 20:21:29.277996
*/

//! The settings file: pretty-printed JSON in the user's config folder.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{CURRENT_VERSION, NEWER_DATA, NewerData, SchemaVersion, Settings, SettingsError, SettingsStore};

/// Settings kept as pretty-printed JSON, replaced atomically on every save.
pub struct JsonSettingsFile {
    path: PathBuf,
    /// Raised when a loaded file was written by a newer version.
    newer: &'static NewerData,
    /// Held while a save writes: two saves at once would share the `.partial` file, and the one
    /// renamed last could be the older one.
    writing: std::sync::Mutex<()>,
}

impl JsonSettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self::with_newer_flag(path, &NEWER_DATA)
    }

    /// Like [`JsonSettingsFile::new`], with the flag to raise given (tests keep their own).
    pub fn with_newer_flag(path: PathBuf, newer: &'static NewerData) -> Self {
        Self { path, newer, writing: std::sync::Mutex::new(()) }
    }

    /// Raises the newer-data flag when the file's version is newer than this build knows.
    fn note_version(&self, settings: &Settings) {
        if settings.version.is_newer() {
            self.newer.raise();
            tracing::info!(target: "burnwarden::settings", version = settings.version.0, current = CURRENT_VERSION,
                "settings file was written by a newer version");
        }
    }

    /// The file's name alone for logs: the folder above it holds the user's name.
    fn file_name(&self) -> std::borrow::Cow<'_, str> {
        self.path.file_name().map_or(std::borrow::Cow::Borrowed("?"), |name| name.to_string_lossy())
    }

    /// Writes the new text to `partial`, flushes it to disk, then renames it over the settings file.
    fn write_partial(&self, partial: &Path, text: &str) -> std::io::Result<()> {
        let mut file = std::fs::File::create(partial)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(partial, &self.path)
    }
}

/// Settings are a few hundred bytes; a file past this isn't ours, and is never read whole.
const SIZE_LIMIT: u64 = 1024 * 1024;

/// The file's bytes, or `None` when it is larger than [`SIZE_LIMIT`]. They aren't decoded here: text
/// that isn't UTF-8 is a damaged file, not one that can't be read.
fn read_limited(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(SIZE_LIMIT + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= SIZE_LIMIT).then_some(bytes))
}

/// Deletes a `.partial` left by a failed save. Its absence is the normal case; any other failure
/// is logged, since a stale partial file is harmless but should not be silent.
fn discard_partial(partial: &Path) {
    match std::fs::remove_file(partial) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            tracing::warn!(target: "burnwarden::settings", %error, "could not delete a partial settings file")
        }
    }
}

impl SettingsStore for JsonSettingsFile {
    fn load(&self) -> Result<Settings, SettingsError> {
        let bytes = match read_limited(&self.path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                tracing::warn!(target: "burnwarden::settings", limit = SIZE_LIMIT, "settings file is far too large");
                return Err(SettingsError::Damaged(format!("larger than {SIZE_LIMIT} bytes")));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tracing::info!(target: "burnwarden::settings", file = %self.file_name(), "no settings yet, using defaults");
                return Ok(Settings::default());
            }
            Err(error) => return Err(SettingsError::Io(error.to_string())),
        };
        let settings: Settings = serde_json::from_slice(&bytes).map_err(|error| {
            tracing::warn!(target: "burnwarden::settings", %error, "settings file is damaged");
            SettingsError::Damaged(error.to_string())
        })?;
        self.note_version(&settings);
        Ok(settings)
    }

    fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        let io = |error: std::io::Error| SettingsError::Io(error.to_string());
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder).map_err(io)?;
        }
        // Always the format this build writes, even when a newer file was loaded (its unknown fields are not kept).
        let stored = Settings { version: SchemaVersion::default(), ..settings.clone() };
        let text = serde_json::to_string_pretty(&stored).map_err(|error| SettingsError::Io(error.to_string()))?;
        let partial = self.path.with_extension("json.partial");
        // The lock keeps two saves off one `.partial` file; a save that panicked leaves nothing the
        // next one doesn't write anew.
        let _writing = self.writing.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Err(error) = self.write_partial(&partial, &text) {
            discard_partial(&partial);
            return Err(io(error));
        }
        tracing::debug!(target: "burnwarden::settings", "settings saved");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThemeMode;

    #[test]
    fn saves_at_the_same_time_never_fail_or_mix() {
        let folder = tempfile::tempdir().unwrap();
        let file = std::sync::Arc::new(JsonSettingsFile::new(folder.path().join("settings.json")));
        let savers: Vec<_> = [ThemeMode::Dark, ThemeMode::Light]
            .into_iter()
            .map(|theme| {
                let file = file.clone();
                std::thread::spawn(move || {
                    let settings = Settings { theme, ..Settings::default() };
                    (0..50).try_for_each(|_| file.save(&settings))
                })
            })
            .collect();
        for saver in savers {
            saver.join().unwrap().unwrap();
        }
        let theme = file.load().unwrap().theme;
        assert!(theme == ThemeMode::Dark || theme == ThemeMode::Light);
        assert!(!folder.path().join("settings.json.partial").exists());
    }

    #[test]
    fn no_file_means_the_defaults() {
        let folder = tempfile::tempdir().unwrap();
        let file = JsonSettingsFile::new(folder.path().join("settings.json"));
        assert_eq!(file.load().unwrap(), Settings::default());
    }

    #[test]
    fn saved_settings_load_back() {
        let folder = tempfile::tempdir().unwrap();
        let file = JsonSettingsFile::new(folder.path().join("nested").join("settings.json"));
        let settings = Settings { theme: ThemeMode::Dark, ..Settings::default() };
        file.save(&settings).unwrap();
        assert_eq!(file.load().unwrap(), settings);
        assert!(!folder.path().join("nested").join("settings.json.partial").exists());
    }

    #[test]
    fn a_failed_save_leaves_no_partial_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        // A non-empty folder where the file should go makes the final rename fail.
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("blocker"), "x").unwrap();
        let result = JsonSettingsFile::new(path).save(&Settings::default());
        assert!(matches!(result, Err(SettingsError::Io(_))));
        assert!(!folder.path().join("settings.json.partial").exists());
    }

    #[test]
    fn a_damaged_file_is_reported_as_damaged() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(matches!(JsonSettingsFile::new(path).load(), Err(SettingsError::Damaged(_))));
    }

    #[test]
    fn a_file_in_another_encoding_is_damaged_not_unreadable() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        let utf16: Vec<u8> = "\u{feff}{}".encode_utf16().flat_map(u16::to_le_bytes).collect();
        for bytes in [b"{\"theme\":\"\xff\"}".to_vec(), utf16] {
            std::fs::write(&path, bytes).unwrap();
            assert!(matches!(JsonSettingsFile::new(path.clone()).load(), Err(SettingsError::Damaged(_))));
        }
    }

    #[test]
    fn a_far_too_large_file_is_damaged_and_never_read_whole() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        // Valid settings padded past the limit, ending in a character the cut splits: only the size
        // makes it damaged, and the cut doesn't make it unreadable.
        let settings = r#"{"theme":"dark"}"#;
        let padding = " ".repeat(usize::try_from(SIZE_LIMIT).unwrap() - settings.len());
        std::fs::write(&path, format!("{settings}{padding}é")).unwrap();
        assert!(matches!(JsonSettingsFile::new(path).load(), Err(SettingsError::Damaged(_))));
    }

    /// Writes `json` to a fresh folder and loads it with its own flag; returns the flag's state.
    fn load_with_flag(json: &str) -> (Settings, bool) {
        // A flag per call (leaked: a test's few bytes), so parallel tests never share one.
        let flag: &'static NewerData = Box::leak(Box::new(NewerData::new()));
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, json).unwrap();
        let settings = JsonSettingsFile::with_newer_flag(path, flag).load().unwrap();
        (settings, flag.is_raised())
    }

    #[test]
    fn a_newer_file_raises_the_flag_and_loads_leniently() {
        let (settings, raised) = load_with_flag(r#"{"version":2,"theme":"dark","future_field":{"x":1}}"#);
        assert!(raised);
        assert_eq!(settings.theme, crate::ThemeMode::Dark);
    }

    #[test]
    fn the_current_file_does_not_raise_the_flag() {
        assert!(!load_with_flag(r#"{"version":1,"theme":"dark"}"#).1);
        assert!(!load_with_flag("{}").1);
    }

    #[test]
    fn a_saved_file_is_written_in_the_current_format() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        std::fs::write(&path, r#"{"version":5,"theme":"dark","future_field":1}"#).unwrap();
        let file = JsonSettingsFile::new(path.clone());
        let settings = file.load().unwrap();
        file.save(&settings).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"version\": 1") && text.contains("\"dark\""), "{text}");
        assert!(!text.contains("future_field"), "a newer format's field under this one's number: {text}");
    }
}
