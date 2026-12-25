/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:06.552735
+ Revised: 	2026/12/25 01:33:07.067272
*/

//! Which files the administrator's copy will read: an ordinary file named with the download prefix,
//! not a link or reparse point, in a folder that isn't one either. These checks keep the helper
//! from being led elsewhere through a link; the signature and the hash are what make a file trusted.

use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use desktop::sibling;

use crate::install::DOWNLOAD_PREFIX;

/// The `.minisig` text is at most this long (a real one is about 350 bytes).
const SIGNATURE_LIMIT: u64 = 1024;
const SIGNATURE_SUFFIX: &str = ".minisig";
/// `FILE_ATTRIBUTE_REPARSE_POINT`: symbolic links, junctions and other reparse points.
#[cfg(windows)]
const REPARSE_POINT: u32 = 0x400;
/// `FILE_FLAG_OPEN_REPARSE_POINT`: a link is opened itself, not followed.
#[cfg(windows)]
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// `SECURITY_IDENTIFICATION`: a pipe's owner may see who opened it, not act as them.
#[cfg(windows)]
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;

fn refuse(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why)
}

/// The download, as its canonical path, when it is a plain file named as a download, directly in
/// the canonical update folder.
pub fn vet_download(download: &Path, folder: &Path) -> io::Result<PathBuf> {
    let named =
        download.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(DOWNLOAD_PREFIX));
    if !named {
        return Err(refuse("the download isn't named as an update download"));
    }
    vet_plain_file(download, folder)
}

/// The `.minisig` text beside the download, read after the same checks as the download.
pub fn read_signature(download: &Path, folder: &Path) -> io::Result<String> {
    let bytes = read_plain(&sibling(download, SIGNATURE_SUFFIX), folder, SIGNATURE_LIMIT)?;
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// The download's bytes, at most `limit` of them. Read once: whoever changes the file later changes nothing that
/// is checked, written or run.
pub fn read_download(download: &Path, folder: &Path, limit: u64) -> io::Result<Vec<u8>> {
    read_plain(download, folder, limit)
}

/// A plain file of the folder, read through one handle and never past the limit: the folder is the user's, so
/// the file can grow, or become something else, between a check by name and the read.
fn read_plain(path: &Path, folder: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = open_plain(&vet_plain_file(path, folder)?)?;
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    // Measured before decoding, so an oversized file cut mid-character is still "too large".
    if bytes.len() as u64 > limit {
        return Err(refuse("the file is too large"));
    }
    Ok(bytes)
}

/// Opens the file itself, never what a link at its name leads to, and looks again at what was opened: a pipe or a
/// device that took its place is refused, and could learn no more than who asked.
fn open_plain(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(OPEN_REPARSE_POINT).security_qos_flags(SECURITY_IDENTIFICATION);
    }
    let file = options.open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || is_reparse_point(&meta) {
        return Err(refuse("a link, or something other than a file, can't be used"));
    }
    Ok(file)
}

/// Checks a path is an ordinary file whose canonical parent is the canonical folder.
fn vet_plain_file(path: &Path, folder: &Path) -> io::Result<PathBuf> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || is_reparse_point(&meta) || !meta.is_file() {
        return Err(refuse("a link, or something other than a file, can't be used"));
    }
    // The folder is checked as well: a junction there would move the file somewhere else.
    let folder_meta = std::fs::symlink_metadata(folder)?;
    if folder_meta.file_type().is_symlink() || is_reparse_point(&folder_meta) || !folder_meta.is_dir() {
        return Err(refuse("the update folder is a link, so it can't be used"));
    }
    let canonical = std::fs::canonicalize(path)?;
    let folder = std::fs::canonicalize(folder)?;
    if canonical.parent() != Some(folder.as_path()) {
        return Err(refuse("the file isn't directly inside the update folder"));
    }
    Ok(canonical)
}

#[cfg(windows)]
fn is_reparse_point(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_: &Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder_with(name: &str) -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(name);
        std::fs::write(&path, b"x").unwrap();
        (folder, path)
    }

    #[test]
    fn a_download_directly_inside_the_folder_is_accepted() {
        let (folder, path) = folder_with("burnwarden-update-1");
        assert_eq!(vet_download(&path, folder.path()).unwrap(), std::fs::canonicalize(&path).unwrap());
    }

    #[test]
    fn a_file_outside_the_folder_is_refused() {
        // Kept alive: dropped, the file would be gone and refused for that instead.
        let (_kept, outside) = folder_with("burnwarden-update-2");
        let folder = tempfile::tempdir().unwrap();
        assert_refused(vet_download(&outside, folder.path()), "isn't directly inside");
    }

    #[test]
    fn a_file_in_a_subfolder_is_refused() {
        let (folder, _) = folder_with("burnwarden-update-3");
        std::fs::create_dir(folder.path().join("sub")).unwrap();
        let nested = folder.path().join("sub").join("burnwarden-update-4");
        std::fs::write(&nested, b"x").unwrap();
        assert_refused(vet_download(&nested, folder.path()), "isn't directly inside");
    }

    #[test]
    fn a_wrong_prefix_is_refused() {
        let (folder, path) = folder_with("evil.exe");
        assert_refused(vet_download(&path, folder.path()), "isn't named as an update download");
    }

    #[test]
    fn a_folder_is_not_a_download() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("burnwarden-update-dir")).unwrap();
        let path = folder.path().join("burnwarden-update-dir");
        assert_refused(vet_download(&path, folder.path()), "something other than a file");
    }

    #[test]
    fn the_signature_is_read_only_beside_a_vetted_download() {
        let (folder, path) = folder_with("burnwarden-update-5");
        std::fs::write(folder.path().join("burnwarden-update-5.minisig"), b"sig").unwrap();
        assert_eq!(read_signature(&path, folder.path()).unwrap(), "sig");
        std::fs::write(folder.path().join("burnwarden-update-5.minisig"), vec![b'a'; 2048]).unwrap();
        assert_refused(read_signature(&path, folder.path()), "too large");
    }

    #[test]
    fn a_download_is_read_whole_up_to_its_limit() {
        let (folder, path) = folder_with("burnwarden-update-9");
        std::fs::write(&path, b"12345").unwrap();
        assert_eq!(read_download(&path, folder.path(), 5).unwrap(), b"12345");
        assert_refused(read_download(&path, folder.path(), 4), "too large");
    }

    /// The folder became a link after the download was looked at: nothing behind it is read.
    #[cfg(windows)]
    #[test]
    fn a_folder_turned_into_a_junction_after_the_check_is_refused_at_the_read() {
        let base = tempfile::tempdir().unwrap();
        let (folder, elsewhere) = (base.path().join("updates"), base.path().join("elsewhere"));
        for place in [&folder, &elsewhere] {
            std::fs::create_dir(place).unwrap();
            std::fs::write(place.join("burnwarden-update-1"), b"x").unwrap();
        }
        let download = folder.join("burnwarden-update-1");
        vet_download(&download, &folder).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(junction(&folder, &elsewhere), "the junction couldn't be made");
        assert_refused(read_download(&download, &folder, 100), "is a link");
    }

    #[cfg(windows)]
    fn junction(link: &Path, to: &Path) -> bool {
        let made = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(to).output();
        made.is_ok_and(|made| made.status.success())
    }

    /// A linked folder is refused even though the file behind the link is a plain download. Only
    /// unix can make such a link without privileges, so the Windows reparse branch is not run here.
    #[cfg(unix)]
    #[test]
    fn a_download_reached_through_a_linked_folder_is_refused() {
        let real = tempfile::tempdir().unwrap();
        std::fs::write(real.path().join("burnwarden-update-7"), b"x").unwrap();
        let base = tempfile::tempdir().unwrap();
        let link = base.path().join("updates");
        std::os::unix::fs::symlink(real.path(), &link).unwrap();
        assert_refused(vet_download(&link.join("burnwarden-update-7"), &link), "is a link");
    }

    /// The Windows form: a directory junction, which any user can make.
    #[cfg(windows)]
    #[test]
    fn a_download_reached_through_a_junction_is_refused() {
        let real = tempfile::tempdir().unwrap();
        std::fs::write(real.path().join("burnwarden-update-8"), b"x").unwrap();
        let base = tempfile::tempdir().unwrap();
        let link = base.path().join("updates");
        assert!(junction(&link, real.path()), "the junction couldn't be made");
        assert_refused(vet_download(&link.join("burnwarden-update-8"), &link), "is a link");
    }

    #[test]
    fn a_missing_signature_is_an_error() {
        let (folder, path) = folder_with("burnwarden-update-6");
        assert_eq!(read_signature(&path, folder.path()).unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    /// Refused, and for the reason the test is about.
    fn assert_refused<T: std::fmt::Debug>(result: io::Result<T>, why: &str) {
        let error = result.expect_err("refused");
        assert!(error.to_string().contains(why), "refused for another reason: {error}");
    }
}
