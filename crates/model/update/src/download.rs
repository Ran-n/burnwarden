/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.558026
+ Revised: 	2026/12/27 20:21:29.574540
*/

//! The verified download: the signed statement is checked before one byte of the program is
//! requested, and the bytes are checked against both the checksum and the signature after.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use network::{HttpClient, HttpError};
use tempfile::NamedTempFile;
use thiserror::Error;

use crate::check::Offer;
use crate::signature::hashes::{CHUNK_SIZE, parse_checksum_line};
use crate::signature::minisign::{MinisignSignature, accept_file, accept_statement, parse, statement};
use crate::signature::{PublicKey, SignatureError};
use crate::source::SMALL_FILE_LIMIT;

mod stream;

use stream::stream;

const LOG: &str = "burnwarden::update";
/// The largest download believed: a release program is a few tens of mebibytes.
const MAX_DOWNLOAD: u64 = 200 * 1024 * 1024;

/// When a download is given up.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_bytes: u64,
    /// No data, or no answer to a request, for this long.
    pub stall: Duration,
    pub total: Duration,
    pub chunk: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: MAX_DOWNLOAD,
            stall: Duration::from_secs(60),
            total: Duration::from_secs(30 * 60),
            chunk: CHUNK_SIZE,
        }
    }
}

/// Sent once per whole percent, or per MiB when the size is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Percent(u8),
    Bytes(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DownloadError {
    #[error("{0}")]
    Http(#[from] HttpError),
    #[error("the checksum file isn't readable")]
    BadChecksumFile,
    #[error("{0}")]
    Signature(#[from] SignatureError),
    #[error("the download didn't match its checksum")]
    ChecksumMismatch,
    #[error("the download is larger than allowed")]
    TooLarge,
    #[error("the download stalled")]
    Stalled,
    #[error("the download took too long")]
    TookTooLong,
    #[error("the download didn't arrive whole")]
    Truncated,
    #[error("the download was cancelled")]
    Cancelled,
    #[error("the download stopped unexpectedly")]
    Interrupted,
    #[error("the download couldn't be saved: {0}")]
    Disk(String),
}

/// A downloaded program whose checksum and signature both held. The file is deleted when this
/// is dropped without being installed.
pub struct VerifiedFile {
    pub(crate) file: NamedTempFile,
    /// The BLAKE3 hash the signed statement gave, lowercase hex; the copy in place is checked against it.
    pub(crate) blake3: String,
    /// The `.minisig` text as downloaded; the administrator's copy re-checks it beside the download.
    pub(crate) signature: String,
    pub(crate) version: semver::Version,
    /// The release's page, where it can be downloaded by hand.
    pub(crate) page: String,
}

impl VerifiedFile {
    pub fn path(&self) -> &Path {
        self.file.path()
    }

    pub fn blake3(&self) -> &str {
        &self.blake3
    }

    pub fn signature(&self) -> &str {
        &self.signature
    }
}

/// What to download, from where, checked against which keys, and into which folder.
#[derive(Clone, Copy)]
pub struct DownloadJob<'a> {
    pub http: &'a Arc<dyn HttpClient>,
    pub offer: &'a Offer,
    pub keys: &'a [PublicKey],
    pub folder: &'a Path,
}

/// What may stop a transfer: its limits, and the user's Cancel.
#[derive(Clone, Copy)]
pub struct Watch<'a> {
    pub limits: Limits,
    pub cancel: &'a AtomicBool,
}

/// Fetches, checks and streams the offered program into the job's folder.
pub fn download(
    job: DownloadJob<'_>,
    watch: Watch<'_>,
    progress: &mut dyn FnMut(Progress),
) -> Result<VerifiedFile, DownloadError> {
    let checked = verify_statement(job, watch)?;
    let version = &job.offer.release.version;
    tracing::info!(target: LOG, %version, "download started");
    let result = stream(job, watch, progress).and_then(|(file, digests)| {
        if digests.blake3_hex() != checked.hash {
            return Err(DownloadError::ChecksumMismatch);
        }
        accept_file(&checked.signature, &checked.key, &digests.blake2b)?;
        Ok(VerifiedFile {
            file,
            blake3: digests.blake3_hex(),
            signature: checked.text.clone(),
            version: version.clone(),
            page: job.offer.release.page.clone(),
        })
    });
    match &result {
        Ok(_) => tracing::info!(target: LOG, %version, "download verified"),
        Err(DownloadError::Cancelled) => tracing::info!(target: LOG, %version, "download cancelled"),
        Err(error @ (DownloadError::ChecksumMismatch | DownloadError::Signature(_))) => {
            tracing::error!(target: LOG, %version, %error, "download refused")
        }
        Err(error) => tracing::warn!(target: LOG, %version, %error, "download failed"),
    }
    result
}

/// What step 1 established: the hash the statement signs, the parsed signature and its key, and
/// the raw `.minisig` text.
struct Checked {
    hash: String,
    signature: MinisignSignature,
    key: PublicKey,
    text: String,
}

/// Step 1: the `.b3` and `.minisig`, and the signed statement for this version, name and hash.
fn verify_statement(job: DownloadJob<'_>, watch: Watch<'_>) -> Result<Checked, DownloadError> {
    let DownloadJob { offer, keys, .. } = job;
    let small_file = |url: &str| {
        let url = url.to_owned();
        stream::ask(job, watch, move |http| http.fetch(&url, "text/plain", SMALL_FILE_LIMIT))
    };
    let checksum = small_file(&offer.checksum.url)?;
    let hash =
        std::str::from_utf8(&checksum).ok().and_then(parse_checksum_line).ok_or(DownloadError::BadChecksumFile)?;
    let text = String::from_utf8_lossy(&small_file(&offer.signature.url)?).into_owned();
    let signature = parse(&text)?;
    let expected = statement(&offer.release.version, &offer.binary.name, &hash);
    let key = accept_statement(&signature, keys, &expected).inspect_err(|error| {
        tracing::error!(target: LOG, version = %offer.release.version, %error, "release signature refused");
    })?;
    Ok(Checked { hash, signature, key, text })
}

#[cfg(test)]
mod tests;
