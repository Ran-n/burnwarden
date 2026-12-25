/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:06.744056
+ Revised: 	2026/12/25 01:33:07.029653
*/

//! The fixtures the helper tests share: a program folder, an update folder, a download, the test
//! release key, and an in-memory all-users record.

use std::cell::{Cell, RefCell};
use std::io;
use std::path::PathBuf;

use desktop::{StdOps, sibling};

use super::super::*;
use crate::install::reason::REASON_NOTE;
use crate::signature::SecretKey;
use crate::signature::hashes::digest;
use crate::signature::minisign::{sign, statement};
use crate::target::{Form, asset_name};

/// An all-users record in memory: where it says the program is, and its version.
pub struct Fake {
    pub folder: Option<PathBuf>,
    pub version: RefCell<Option<String>>,
    pub refuse_write: bool,
    pub writes: Cell<usize>,
}

impl Fake {
    pub fn absent() -> Self {
        Self { folder: None, version: RefCell::new(None), refuse_write: false, writes: Cell::new(0) }
    }

    pub fn installed(folder: &Path, version: &str) -> Self {
        Self { folder: Some(folder.to_path_buf()), version: RefCell::new(Some(version.to_owned())), ..Self::absent() }
    }
}

impl InstallRecord for Fake {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        Ok(self.folder.clone())
    }

    fn version(&self) -> Result<Option<String>, String> {
        Ok(self.version.borrow().clone())
    }

    fn write(&self, values: &crate::RecordValues) -> Result<(), String> {
        if self.refuse_write {
            return Err("access is denied".to_owned());
        }
        *self.version.borrow_mut() = Some(values.display_version.clone());
        self.writes.set(self.writes.get() + 1);
        Ok(())
    }
}

/// The setup launcher in memory: it records what it was asked to start, and fails when told to.
#[derive(Default)]
pub struct FakeSetup {
    pub launched: RefCell<Vec<(PathBuf, Vec<String>)>>,
    /// The folder for temporary files it was given.
    pub temp: RefCell<Option<PathBuf>>,
    pub fail: bool,
}

impl SetupLauncher for FakeSetup {
    fn launch(&self, program: &Path, arguments: &[String], temp: &Path) -> io::Result<()> {
        assert_eq!(std::fs::read_dir(temp).unwrap().count(), 0, "the setup unpacks into an empty folder");
        *self.temp.borrow_mut() = Some(temp.to_path_buf());
        self.launched.borrow_mut().push((program.to_path_buf(), arguments.to_vec()));
        if self.fail { Err(io::Error::other("the program won't start")) } else { Ok(()) }
    }
}

/// A program folder, an update folder with a download in it, and the test release key.
pub struct World {
    _root: tempfile::TempDir,
    pub program: PathBuf,
    pub folder: PathBuf,
    pub download: PathBuf,
    pub key: SecretKey,
    pub setup: FakeSetup,
    pub reopen: Reopen,
}

pub fn world(bytes: &[u8]) -> World {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    let folder = root.path().join("updates");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    let program = app.join("burnwarden.exe");
    std::fs::write(&program, b"old version").unwrap();
    let download = folder.join("burnwarden-update-1");
    std::fs::write(&download, bytes).unwrap();
    let (key, setup) = (SecretKey::generate().unwrap(), FakeSetup::default());
    World { _root: root, program, folder, download, key, setup, reopen: Reopen::Window }
}

/// The portable file name of a version for this build's target.
pub fn portable(version: &str) -> String {
    asset_name(&Version::parse(version).unwrap(), Target::WindowsX86_64, Form::Portable)
}

/// The version of the copy the tests run as.
pub const CURRENT: &str = "0.1.0";

/// The `.minisig` text for `signed` bytes: `key` signs the statement for `version` and `name`,
/// over the BLAKE2b-512 and BLAKE3 of the bytes (the bytes the release really has).
pub fn signature_text(key: &SecretKey, signed: &[u8], version: &str, name: &str) -> String {
    let digests = digest(signed);
    let comment = statement(&Version::parse(version).unwrap(), name, &digests.blake3_hex());
    sign(key, &digests.blake2b, &comment).unwrap()
}

impl World {
    /// Writes the download's `.minisig`.
    pub fn set_signature(&self, text: String) {
        std::fs::write(sibling(&self.download, ".minisig"), text).unwrap();
    }

    /// The download is signed by the test key as a genuine newer release of this build's portable file.
    pub fn sign_newer(&self, bytes: &[u8]) {
        self.set_signature(signature_text(&self.key, bytes, "0.2.0", &portable("0.2.0")));
    }

    /// Runs the helper on the download as the app would have called it.
    pub fn run(&self, record: &Fake, keys: &[PublicKey]) -> HelperExit {
        self.run_on(&self.download, record, keys)
    }

    pub fn run_on(&self, download: &Path, record: &Fake, keys: &[PublicKey]) -> HelperExit {
        let current = Version::parse(CURRENT).unwrap();
        let trust = Trust { keys, current: &current, target: Target::WindowsX86_64 };
        let scene = Scene { program: &self.program, folder: &self.folder };
        let ports = HelperPorts { ops: &StdOps, record, setup: &self.setup, reopen: self.reopen };
        run_helper(download, &scene, &trust, &ports)
    }

    pub fn trusted(&self) -> Vec<PublicKey> {
        vec![self.key.public()]
    }

    /// Everything in the download folder, by name and content: what the helper must leave as it was.
    pub fn download_folder(&self) -> Vec<(std::ffi::OsString, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(&self.folder)
            .unwrap()
            .map(|entry| entry.unwrap())
            .map(|entry| (entry.file_name(), std::fs::read(entry.path()).unwrap()))
            .collect();
        files.sort();
        files
    }

    /// The reason code the helper left in the program's folder, if any.
    pub fn note_code(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.program.with_file_name(REASON_NOTE)).ok()?;
        text.split('\t').next().map(str::to_owned)
    }

    pub fn program_bytes(&self) -> Vec<u8> {
        std::fs::read(&self.program).unwrap()
    }
}
