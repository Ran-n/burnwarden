/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:52.486971
+ Revised: 	2026/12/27 20:21:30.744159
*/

//! The installer test's own installer, one scratch installation per case, a local forge that
//! publishes this version's setup signed by a test key, and the clean-up that leaves nothing behind.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::json;
use test_forge::{Reply, TestForge};
use ui_tests::{Scratch, TestApp};
use update::signature::SecretKey;
use update::signature::hashes::{checksum_line, digest};
use update::signature::minisign::{sign, statement};
use update::{Form, Target, asset_name, current_version};

use crate::system::{
    TEST_GUID, TEST_NAME, powershell, powershell_within, record_key, refuse_if_installed, run_within, running,
    same_path, shortcuts, stop_left_running,
};
use crate::wait_until;
use crate::watch::{stage, watch_folder};

/// The longest the silent install may take before the test gives it up.
const INSTALL_LIMIT: Duration = Duration::from_secs(5 * 60);

const SETUP_PATH: &str = "/dl/setup";
const SILENT: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The installer, built once for every case.
pub struct World {
    _build: Scratch,
    setup: PathBuf,
    key: SecretKey,
}

impl World {
    pub fn new() -> Result<World, String> {
        let common = std::fs::read_to_string(repo().join("packaging/windows/common.ps1")).map_err(|e| e.to_string())?;
        if !common.contains(TEST_GUID) || !common.contains(&format!("'{TEST_NAME}'")) {
            return Err("TEST_GUID or TEST_NAME no longer match packaging/windows/common.ps1".to_owned());
        }
        ui_tests::fresh::ensure_fresh_binary()?;
        let program = ui_tests::app::app_binary();
        let build = Scratch::new("installed-build")?;
        let script = repo().join("packaging/windows/build-installer.ps1");
        // Compiling and compressing the installer takes minutes on a busy machine, not seconds.
        let command = format!(
            "& '{}' -Binary '{}' -OutputDir '{}' -TestIdentity | Select-Object -Last 1",
            script.display(),
            program.display(),
            build.path().display()
        );
        let printed = powershell_within(&command, INSTALL_LIMIT)?;
        let setup = PathBuf::from(printed.lines().last().unwrap_or_default().trim());
        if !setup.is_file() {
            return Err(format!("the installer wasn't built: {printed}"));
        }
        Ok(World { _build: build, setup, key: SecretKey::generate().map_err(|e| e.to_string())? })
    }
}

impl World {
    pub fn setup_bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.setup).map_err(|e| e.to_string())
    }
}

/// The desktop's and the Start menu's: with one missing, a setup that lost it would pass unseen.
fn both_shortcuts() -> Result<Vec<PathBuf>, String> {
    let found = shortcuts()?;
    if found.len() == 2 { Ok(found) } else { Err(format!("{} shortcuts, not 2: {found:?}", found.len())) }
}

/// One scratch installation, removed when dropped.
pub struct Installed {
    scratch: Scratch,
    pub folder: PathBuf,
    downloads: PathBuf,
    forge: TestForge,
    public_key: String,
}

impl Installed {
    /// Installs the test installer into `<scratch>/<folder>` for this user alone (it needs no
    /// administrator, and the tests read this user's record), with the desktop shortcut, and
    /// publishes this version's setup on a local forge.
    pub fn new(world: &World, name: &str, folder: &str) -> Result<Installed, String> {
        refuse_if_installed()?;
        let scratch = Scratch::new(&format!("installed-{name}"))?;
        watch_folder(scratch.path());
        stage("installing");
        let installed = Installed {
            folder: scratch.path().join(folder),
            // A space, quoted whole on the setup's command line.
            downloads: scratch.path().join("up dates"),
            scratch,
            forge: TestForge::start(),
            public_key: world.key.public().to_minisign(),
        };
        let log = installed.scratch.path().join("install.log");
        let mut arguments: Vec<String> = SILENT.iter().map(|flag| (*flag).to_owned()).collect();
        arguments.push("/CURRENTUSER".to_owned());
        arguments.push(format!("/DIR={}", installed.folder.display()));
        arguments.push("/TASKS=desktopicon".to_owned());
        arguments.push(format!("/LOG={}", log.display()));
        let status = run_within(Command::new(&world.setup).args(&arguments), INSTALL_LIMIT)
            .map_err(|error| format!("the installer: {error}"))?
            .status;
        if !status.success() {
            return Err(format!("the installer exited with {status}"));
        }
        installed.publish(world, &current_version())?;
        Ok(installed)
    }

    /// The forge's latest release is `version`, with the test installer as its setup, signed by the test key.
    pub fn publish(&self, world: &World, version: &semver::Version) -> Result<(), String> {
        let name = asset_name(version, Target::WindowsX86_64, Form::Setup);
        let bytes = std::fs::read(&world.setup).map_err(|e| e.to_string())?;
        let digests = digest(&bytes);
        let comment = statement(version, &name, &digests.blake3_hex());
        let signature = sign(&world.key, &digests.blake2b, &comment).map_err(|e| e.to_string())?;
        self.forge.route(SETUP_PATH, Reply::ok(bytes));
        self.forge.route("/dl/b3", Reply::ok(checksum_line(&digests, &name)));
        self.forge.route("/dl/sig", Reply::ok(signature));
        let url = |path: &str| self.forge.url(path);
        let github = json!({ "tag_name": format!("v{version}"), "html_url": url("/page"), "assets": [
            { "name": name, "browser_download_url": url(SETUP_PATH) },
            { "name": format!("{name}.b3"), "browser_download_url": url("/dl/b3") },
            { "name": format!("{name}.minisig"), "browser_download_url": url("/dl/sig") } ] });
        self.forge.route("/github", Reply::ok(github.to_string()));
        self.forge.route("/gitlab", Reply::status(503));
        Ok(())
    }

    /// What the older updater left: the record at its own version.
    pub fn set_record_version(&self, version: &str) -> Result<(), String> {
        powershell(&format!("Set-ItemProperty -Path 'HKCU:\\{}' -Name DisplayVersion -Value '{version}'", record_key()))
            .map(drop)
    }

    /// The shortcuts spelled in another case, as a change of the name's spelling leaves them.
    pub fn respell_shortcuts(&self) -> Result<(), String> {
        for shortcut in both_shortcuts()? {
            let odd = shortcut.with_file_name(format!("{}.lnk", TEST_NAME.to_lowercase()));
            let aside = shortcut.with_extension("tmp");
            std::fs::rename(&shortcut, &aside)
                .and_then(|()| std::fs::rename(&aside, &odd))
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn rename_program(&self, from: &str, to: &str) -> Result<(), String> {
        std::fs::rename(self.folder.join(from), self.folder.join(to)).map_err(|e| e.to_string())
    }

    /// Starts `program` from the installation, in the tray, as a release build that asks the local
    /// forge, trusts the test key and reads the test installation's record.
    pub fn start(&self, program: &str) -> Result<Child, String> {
        Command::new(self.folder.join(program))
            .arg("--minimized")
            .env("BURNWARDEN_HOME", self.home())
            .envs(self.overrides())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())
    }

    /// Starts the installed program under the UI test driver, with its window open.
    pub fn launch_driven(&self) -> Result<TestApp, String> {
        let environment: Vec<(&str, String)> = self.overrides();
        std::fs::create_dir_all(self.home()).map_err(|e| e.to_string())?;
        TestApp::launch_program(&self.folder.join("burnwarden.exe"), &self.home(), &environment)
    }

    fn home(&self) -> PathBuf {
        self.scratch.path().join("home")
    }

    /// A release build that asks the local forge, trusts the test key, downloads into the scratch
    /// folder, reads the test installation's record and an empty Claude Code folder (never the
    /// tester's sign-in; the copies Setup reopens inherit it).
    fn overrides(&self) -> Vec<(&'static str, String)> {
        vec![
            ("BURNWARDEN_RELEASE_TARGET", "windows-x86_64".to_owned()),
            ("BURNWARDEN_UPDATE_SOURCES", format!("{}|{}", self.forge.url("/github"), self.forge.url("/gitlab"))),
            ("BURNWARDEN_UPDATE_KEY", self.public_key.clone()),
            ("BURNWARDEN_UPDATE_DIR", self.downloads.display().to_string()),
            ("BURNWARDEN_UPDATE_RECORD", record_key()),
            ("CLAUDE_CONFIG_DIR", self.scratch.path().join("claude").display().to_string()),
        ]
    }

    pub fn downloads(&self) -> &Path {
        &self.downloads
    }

    pub fn setup_hits(&self) -> usize {
        self.forge.hits(SETUP_PATH)
    }

    /// The setup is fetched once, the app closes, and the setup reopens it from the folder.
    pub fn wait_for_refresh(&self, app: &mut Child) -> Result<(), String> {
        stage("waiting for the setup's download");
        wait_until(Duration::from_secs(60), "the setup's download", || Ok(self.forge.hits(SETUP_PATH) == 1))?;
        stage("waiting for the setup to close the app");
        wait_until(Duration::from_secs(60), "the app's close by the setup", || {
            app.try_wait().map(|status| status.is_some()).map_err(|e| e.to_string())
        })?;
        let program = self.folder.join("burnwarden.exe");
        stage("waiting for the app to open again");
        wait_until(Duration::from_secs(90), "the app's reopening", || {
            Ok(running()?.iter().any(|(path, line)| same_path(path, &program) && line.contains("--minimized")))
        })
    }

    /// The record at this version, the shortcuts spelled as the name is, the note gone, the try noted.
    pub fn expect_renewed(&self) -> Result<(), String> {
        let version = current_version().to_string();
        let recorded = powershell(&format!("(Get-ItemProperty -Path 'HKCU:\\{}').DisplayVersion", record_key()))?;
        if recorded != version {
            return Err(format!("the record says {recorded}, not {version}"));
        }
        for shortcut in both_shortcuts()? {
            let name = shortcut.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if name != format!("{TEST_NAME}.lnk") {
                return Err(format!("a shortcut kept another spelling: {name}"));
            }
        }
        if self.downloads.join(update::PENDING_NOTE).exists() {
            return Err("the setup's note was left: the setup didn't finish".to_owned());
        }
        let tried = std::fs::read_to_string(self.downloads.join("burnwarden-refresh-tried.txt")).unwrap_or_default();
        if tried.trim() != version {
            return Err(format!("the refresh wasn't noted as tried for {version}: {tried:?}"));
        }
        Ok(())
    }

    /// The reopened copy's record is right, so it fetches nothing more.
    pub fn expect_no_second_setup(&self) -> Result<(), String> {
        std::thread::sleep(Duration::from_secs(8));
        match self.forge.hits(SETUP_PATH) {
            1 => Ok(()),
            hits => Err(format!("the setup was fetched {hits} times")),
        }
    }
}

impl Drop for Installed {
    /// Every copy from the folder stopped, the installation removed, its record and shortcuts too.
    fn drop(&mut self) {
        // The setups the app started as well: one still at work would open the app again after this.
        stage("cleaning up");
        match stop_left_running(self.scratch.path()) {
            Ok(stopped) if stopped.is_empty() => {}
            Ok(stopped) => stage(&format!("stopped: {stopped}")),
            Err(error) => cleanup_failed(format!("the test's copies couldn't be stopped: {error}")),
        }
        // A stopped copy holds its running mark until it is gone, and the uninstaller refuses until then.
        let folder = self.folder.clone();
        let gone = wait_until(Duration::from_secs(15), "the test's copies' end", || {
            Ok(!running()?.iter().any(|(path, _)| Path::new(path).starts_with(&folder)))
        });
        if let Err(error) = gone {
            cleanup_failed(error);
        }
        stage("uninstalling");
        let uninstaller = self.folder.join("unins000.exe");
        if uninstaller.is_file() {
            match run_within(Command::new(&uninstaller).args(SILENT), INSTALL_LIMIT) {
                Ok(output) if output.status.success() => std::thread::sleep(Duration::from_secs(3)),
                Ok(output) => cleanup_failed(format!("the uninstaller exited with {}", output.status)),
                Err(error) => cleanup_failed(format!("the uninstaller: {error}")),
            }
        }
        // The uninstaller removes the folder; anything left would refuse the next run.
        if self.folder.join("unins000.exe").exists() || self.folder.join("burnwarden.exe").exists() {
            cleanup_failed(format!("the test installation is still in {}", self.folder.display()));
        }
        let leftovers = format!(
            "if (Test-Path 'HKCU:\\{0}') {{ Remove-Item -Path 'HKCU:\\{0}' -ErrorAction Stop }}; \
             foreach ($folder in [Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop')) {{ \
             Get-ChildItem $folder -Filter '{TEST_NAME}.lnk' | Remove-Item }}",
            record_key()
        );
        if let Err(error) = powershell(&leftovers) {
            cleanup_failed(format!("the test installation's record or shortcuts couldn't be removed: {error}"));
        }
    }
}

/// What a case's clean-up couldn't do, which `Drop` can't return: the case fails with it, as a
/// leftover installation would refuse the next run.
static CLEANUP_FAILURES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn cleanup_failed(failure: String) {
    CLEANUP_FAILURES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(failure);
}

/// The clean-up failures since the last call, taken.
pub fn take_cleanup_failures() -> Vec<String> {
    std::mem::take(&mut *CLEANUP_FAILURES.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}
