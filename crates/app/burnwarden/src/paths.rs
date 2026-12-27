/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.433634
+ Revised: 	2026/12/27 20:21:28.999528
*/

//! Where the app keeps its files: under Breren's folder in the user's data and config folders.

mod legacy;

use std::path::PathBuf;

use directories::ProjectDirs;

pub use legacy::Adopted;

/// Names a folder to use instead of the user's own data and config folders.
pub const HOME_VARIABLE: &str = "BURNWARDEN_HOME";
/// Its name up to 0.3.1 (the app was claudemeter), still read when the new one isn't set, so a
/// portable copy kept apart that way stays apart after updating itself.
pub const LEGACY_HOME_VARIABLE: &str = "CLAUDEMETER_HOME";

/// The folder [`HOME_VARIABLE`] (or its old name) names, when set.
pub fn home_override() -> Option<std::ffi::OsString> {
    std::env::var_os(HOME_VARIABLE).or_else(|| std::env::var_os(LEGACY_HOME_VARIABLE))
}

#[derive(Debug)]
pub struct AppPaths {
    pub settings: PathBuf,
    pub logs: PathBuf,
    /// Throwaway files: update downloads.
    pub cache: PathBuf,
    /// The libraries' licences, written when the user opens them.
    pub licences: PathBuf,
    /// Held by the one running copy.
    pub lock: PathBuf,
    /// What moving claudemeter's folders did, for the log once it is up (`log_adopted`).
    pub adopted: Vec<Adopted>,
}

impl AppPaths {
    /// The user's folders, or `$BURNWARDEN_HOME/data` and `/config` when that is set (tests, demos, portable use).
    pub fn for_user() -> Result<Self, String> {
        if let Some(home) = home_override() {
            let home = PathBuf::from(home);
            return Ok(Self::under(home.join("data"), home.join("config")).with_cache(home.join("cache")));
        }
        let dirs = ProjectDirs::from("com", "Breren", "burnwarden").ok_or("no home folder was found for this user")?;
        let old = ProjectDirs::from("com", "Breren", legacy::LEGACY_FOLDER)
            .ok_or("no home folder was found for this user")?;
        let (data, data_fate) = legacy::adopt(old.data_dir(), dirs.data_dir());
        let (config, config_fate) = legacy::adopt_with_data(&data_fate, old.config_dir(), dirs.config_dir());
        let (cache, cache_fate) = legacy::adopt_with_data(&data_fate, old.cache_dir(), dirs.cache_dir());
        let mut paths = Self::under(data, config).with_cache(cache);
        let logs_fate = legacy::rename_old_logs(&paths.logs);
        paths.adopted = vec![data_fate, config_fate, cache_fate, logs_fate];
        Ok(paths)
    }

    /// Logs what moving claudemeter's folders did; called once logging is up.
    pub fn log_adopted(&self) {
        legacy::log(&self.adopted);
    }

    pub fn under(data: PathBuf, config: PathBuf) -> Self {
        Self {
            settings: config.join("settings.json"),
            logs: data.join("logs"),
            cache: data.join("cache"),
            licences: data.join("third-party-licences.txt"),
            lock: data.join("burnwarden.lock"),
            adopted: Vec::new(),
        }
    }

    pub fn with_cache(mut self, cache: PathBuf) -> Self {
        self.cache = cache;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_sit_under_the_data_and_config_folders() {
        let paths = AppPaths::under(PathBuf::from("data"), PathBuf::from("config"));
        assert_eq!(paths.settings, PathBuf::from("config").join("settings.json"));
        assert_eq!(paths.logs, PathBuf::from("data").join("logs"));
        assert_eq!(paths.lock, PathBuf::from("data").join("burnwarden.lock"));
    }
}
