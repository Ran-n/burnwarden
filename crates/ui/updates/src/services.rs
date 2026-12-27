/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:30.985167
+ Revised: 	2026/12/27 20:21:32.952605
*/

use std::path::PathBuf;
use std::sync::Arc;

use network::{HttpClient, HttpError};
use semver::Version;
use update::signature::PublicKey;
use update::{Build, Form, PendingSetup, Replacer, SourceUrls};

/// What a client is for: a check is short; a download may take up to its own 30-minute limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Check,
    Download,
}

/// Builds the HTTP client for a purpose (each has its own time limit).
pub type HttpFactory = Arc<dyn Fn(Purpose) -> Result<Arc<dyn HttpClient>, HttpError> + Send + Sync>;

/// Everything the updater works through, wired by the composition root.
#[derive(Clone)]
pub struct UpdateServices {
    pub http_for: HttpFactory,
    pub sources: SourceUrls,
    pub keys: Vec<PublicKey>,
    pub build: Build,
    /// What this copy updates from: the setup when the installer put it in place, the portable
    /// program otherwise.
    pub form: Form,
    pub current: Version,
    /// The version as shown: the running one's, or a fixed one under the UI test driver, whose captures
    /// mustn't change with each release.
    pub shown_version: String,
    pub download_folder: PathBuf,
    pub replacer: Arc<dyn Replacer>,
    /// The running program's path, read before any swap; what a restart starts.
    pub program: PathBuf,
    /// Off under the UI test driver, unless a test asks for them.
    pub automatic_checks: bool,
    /// The setup an earlier run started on its way out, which stopped before it finished.
    pub failed_setup: Option<PendingSetup>,
}
