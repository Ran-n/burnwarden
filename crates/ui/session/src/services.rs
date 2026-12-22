/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.982818
+ Revised: 	2026/12/22 18:25:11.122082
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
}
