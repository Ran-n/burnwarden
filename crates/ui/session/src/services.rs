/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.982818
+ Revised: 	2026/12/27 20:21:31.796096
*/

use std::sync::Arc;

use settings::SettingsStore;
use usage::{ReadPromotions, UsageSource};

use crate::Clock;

/// The adapters the session works through, wired by the composition root.
#[derive(Clone)]
pub struct Services {
    /// The system's start-at-logon entry.
    pub logon: crate::LogonSync,
    pub settings: Arc<dyn SettingsStore>,
    pub usage: Arc<dyn UsageSource>,
    /// Reads the usage promotions on now.
    pub promotions: Arc<dyn ReadPromotions>,
    pub clock: Clock,
    /// Where the libraries' licences are written to be opened.
    pub licences_file: std::path::PathBuf,
    /// Opens a file in the program the user has for it.
    pub open_file: fn(&std::path::Path) -> std::io::Result<()>,
}
