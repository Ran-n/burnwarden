/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:54.988645
+ Revised: 	2026/12/27 13:48:45.090791
*/

//! An app that believes it is a Windows release build, a local forge with a signed release, a
//! test key, and a scratch program for the update to replace.

use std::path::PathBuf;
use std::time::Duration;

use semver::Version;
use serde_json::json;
use test_forge::{Reply, TestForge};
use ui_tests::{Home, TestApp};
use update::signature::SecretKey;
use update::signature::hashes::{checksum_line, digest};
use update::signature::minisign::{sign, statement};
use update::{Form, Target, asset_name};

pub const NEW: &str = "9.9.9";
pub const BINARY: &str = "/dl/program";
pub const OLD_PROGRAM: &[u8] = b"the program as it was";

pub fn new_program() -> Vec<u8> {
    (0..120_000u32).map(|n| (n % 241) as u8).collect()
}

pub struct Rig {
    pub forge: TestForge,
    pub key: SecretKey,
    pub program: PathBuf,
    pub downloads: PathBuf,
    home: Home,
}

impl Rig {
    pub fn new(name: &str) -> Result<Rig, String> {
        let home = Home::new(name)?;
        let program = home.beside("program.exe");
        std::fs::write(&program, OLD_PROGRAM).map_err(|e| e.to_string())?;
        let rig = Rig {
            forge: TestForge::start(),
            key: SecretKey::generate().map_err(|e| e.to_string())?,
            program,
            downloads: home.beside("downloads"),
            home,
        };
        rig.publish(&new_program());
        Ok(rig)
    }

    pub fn asset() -> String {
        asset_name(&Version::parse(NEW).expect("a version"), Target::WindowsX86_64, Form::Portable)
    }

    /// Both forges announce 9.9.9 with `bytes` as its program, checksum and signature by the test key.
    pub fn publish(&self, bytes: &[u8]) {
        let name = Rig::asset();
        self.forge.route(BINARY, Reply::ok(bytes.to_vec()));
        self.forge.route("/dl/b3", Reply::ok(checksum_line(&digest(bytes), &name)));
        self.forge.route("/dl/sig", Reply::ok(self.signature(&self.key, bytes)));
        let url = |path: &str| self.forge.url(path);
        let gitlab =
            json!({ "tag_name": format!("v{NEW}"), "_links": { "self": url("/page") }, "assets": { "links": [] } });
        self.forge.route("/github", Reply::ok(self.github_release()));
        self.forge.route("/gitlab", Reply::ok(gitlab.to_string()));
    }

    /// GitHub's answer announcing 9.9.9, with its program, checksum and signature.
    pub fn github_release(&self) -> String {
        let name = Rig::asset();
        let url = |path: &str| self.forge.url(path);
        let github = json!({ "tag_name": format!("v{NEW}"), "html_url": url("/page"), "assets": [
            { "name": name, "browser_download_url": url(BINARY) },
            { "name": format!("{name}.b3"), "browser_download_url": url("/dl/b3") },
            { "name": format!("{name}.minisig"), "browser_download_url": url("/dl/sig") } ] });
        github.to_string()
    }

    /// A signature over `bytes` and the matching statement, by `key`.
    pub fn signature(&self, key: &SecretKey, bytes: &[u8]) -> String {
        let digests = digest(bytes);
        let comment = statement(&Version::parse(NEW).expect("a version"), &Rig::asset(), &digests.blake3_hex());
        sign(key, &digests.blake2b, &comment).expect("a one-line comment")
    }

    /// Starts the app on the settings page (its content doesn't depend on the clock).
    pub fn launch(&self) -> Result<TestApp, String> {
        let mut app = self.home.launch(&self.environment())?;
        app.show(
            json!({"page":"settings","settings_tab":"updates","theme":"light","language":"english"}),
            crate::screens::NORMAL,
        )?;
        Ok(app)
    }

    /// Starts the app with `settings` already saved and its automatic checks on.
    pub fn launch_checking_by_itself(&self, settings: &serde_json::Value) -> Result<TestApp, String> {
        let file = self.home.path().join("config").join("settings.json");
        std::fs::write(file, settings.to_string()).map_err(|error| error.to_string())?;
        let mut environment = self.environment().to_vec();
        environment.push(("BURNWARDEN_UI_TEST_CHECKS", "on".to_owned()));
        self.home.launch(&environment)
    }

    /// A release build that asks this rig's forge, trusts its key and replaces its program.
    fn environment(&self) -> [(&'static str, String); 5] {
        [
            ("BURNWARDEN_RELEASE_TARGET", "windows-x86_64".to_owned()),
            ("BURNWARDEN_UPDATE_SOURCES", format!("{}|{}", self.forge.url("/github"), self.forge.url("/gitlab"))),
            ("BURNWARDEN_UPDATE_KEY", self.key.public().to_minisign()),
            ("BURNWARDEN_UPDATE_DIR", self.downloads.display().to_string()),
            ("BURNWARDEN_UPDATE_REPLACE", self.program.display().to_string()),
        ]
    }

    /// Check now, and wait until the offer is known.
    pub fn check_until_offered(&self, app: &mut TestApp) -> Result<(), String> {
        app.send(json!({ "cmd": "check" }))?;
        app.wait_for(Duration::from_secs(20), |state| state["update"]["status"] == format!("available {NEW}"))?;
        app.settle()?;
        Ok(())
    }

    pub fn program_unchanged(&self) -> Result<(), String> {
        let now = std::fs::read(&self.program).map_err(|e| e.to_string())?;
        if now == OLD_PROGRAM { Ok(()) } else { Err("the program was replaced".to_owned()) }
    }

    pub fn no_downloads_left(&self) -> Result<(), String> {
        // A folder that is gone holds nothing; one that can't be read proves nothing.
        let left = match std::fs::read_dir(&self.downloads) {
            Ok(entries) => entries.count(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
            Err(error) => return Err(format!("the download folder couldn't be read: {error}")),
        };
        if left == 0 { Ok(()) } else { Err(format!("{left} files left in the download folder")) }
    }
}
