/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:52.526714
+ Revised: 	2026/12/25 01:33:07.432583
*/

//! What the tests read and change on this computer: the test installation's record and
//! shortcuts, and the copies running, through PowerShell.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::Value;

/// The installer test's identity: must equal `$TestAppGuid` and `$TestAppDisplayName` in
/// `packaging/windows/common.ps1` (checked at start).
pub const TEST_GUID: &str = "6C1D3B5E-2F47-4A8B-9E21-7D0C4F8A3B96";
pub const TEST_NAME: &str = "BurnWarden installer test";

pub fn record_key() -> String {
    format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{{{TEST_GUID}}}_is1")
}

/// The longest a PowerShell query may take before the test gives it up.
const POWERSHELL_LIMIT: Duration = Duration::from_secs(60);

/// How long a program's output is waited for once it has ended: something it started may hold it open for good.
const OUTPUT_LIMIT: Duration = Duration::from_secs(5);

/// Runs `command` to its own end and returns its output, or stops it (and what it started) and fails
/// once `limit` passes, so a stuck program can't hang the run. A program it leaves running doesn't
/// either, though it may keep the output open.
pub fn run_within(command: &mut Command, limit: Duration) -> Result<Output, String> {
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|error| error.to_string())?;
    let (stdout, stderr) = (Drained::of(child.stdout.take()), Drained::of(child.stderr.take()));
    let end = Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Ok(Output { status, stdout: stdout.take(), stderr: stderr.take() });
        }
        if Instant::now() > end {
            let killed = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).status();
            return Err(format!("still running after {} s, stopped ({killed:?})", limit.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A program's output, read as it comes on a thread of its own.
struct Drained {
    bytes: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
}

impl Drained {
    fn of(output: Option<impl Read + Send + 'static>) -> Self {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let kept = bytes.clone();
        let reader = std::thread::spawn(move || {
            let (Some(mut output), mut chunk) = (output, [0; 4096]) else { return };
            while let Ok(read @ 1..) = output.read(&mut chunk) {
                kept.lock().unwrap_or_else(PoisonError::into_inner).extend_from_slice(&chunk[..read]);
            }
        });
        Self { bytes, reader }
    }

    /// What came, once the output closes or [`OUTPUT_LIMIT`] passes.
    fn take(self) -> Vec<u8> {
        let end = Instant::now() + OUTPUT_LIMIT;
        while !self.reader.is_finished() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::mem::take(&mut *self.bytes.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Stops the tests' own programs still running, and says which, as `id (parent) command line`: those in `folder`,
/// or named with it on their command line, as a setup unpacked into the Temp folder is.
pub fn stop_left_running(folder: &Path) -> Result<String, String> {
    powershell(&format!(
        "$folder = '{}'; Get-CimInstance Win32_Process | Where-Object {{ $_.ProcessId -notin $PID, {} -and \
         (\"$($_.ExecutablePath) $($_.CommandLine)\").IndexOf($folder, [StringComparison]::OrdinalIgnoreCase) -ge 0 }} | \
         ForEach-Object {{ \"$($_.ProcessId) ($($_.ParentProcessId)) $($_.CommandLine)\"; \
         Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }}",
        folder.display().to_string().replace('\'', "''"),
        std::process::id(),
    ))
}

/// Runs a PowerShell command and returns what it printed.
pub fn powershell(script: &str) -> Result<String, String> {
    powershell_within(script, POWERSHELL_LIMIT)
}

/// [`powershell`] for a script known to take longer, such as building the installer.
pub fn powershell_within(script: &str, limit: Duration) -> Result<String, String> {
    let output = run_within(
        Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]).stdin(Stdio::null()),
        limit,
    )
    .map_err(|error| format!("powershell: {error}"))?;
    if !output.status.success() {
        return Err(format!("powershell failed: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// `(program, command line)` of every copy running, from anywhere.
pub fn running() -> Result<Vec<(String, String)>, String> {
    let printed = powershell(
        "@(Get-CimInstance Win32_Process -Filter \"Name = 'burnwarden.exe' or Name = 'claudemeter.exe'\" | \
         Select-Object ExecutablePath, CommandLine) | ConvertTo-Json -Compress",
    )?;
    let value: Value = if printed.is_empty() {
        Value::Array(Vec::new())
    } else {
        serde_json::from_str(&printed).map_err(|e| e.to_string())?
    };
    let list = if let Value::Array(list) = value { list } else { vec![value] };
    Ok(list
        .iter()
        .map(|item| {
            let text = |key: &str| item[key].as_str().unwrap_or_default().to_owned();
            (text("ExecutablePath"), text("CommandLine"))
        })
        .collect())
}

/// A test installation already there would be overwritten and then removed.
pub fn refuse_if_installed() -> Result<(), String> {
    let found = powershell(&format!("Test-Path 'HKCU:\\{}'", record_key()))?;
    if found == "True" || !shortcuts()?.is_empty() {
        return Err(format!(
            "'{TEST_NAME}' is installed on this account (left by a stopped test?); uninstall it first"
        ));
    }
    Ok(())
}

/// The test installation's shortcuts as listed on disk (a listing gives the spelling).
pub fn shortcuts() -> Result<Vec<PathBuf>, String> {
    let printed = powershell(&format!(
        "foreach ($folder in [Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop')) {{ \
         Get-ChildItem $folder -Filter '{TEST_NAME}.lnk' | ForEach-Object {{ $_.FullName }} }}"
    ))?;
    Ok(printed.lines().filter(|line| !line.trim().is_empty()).map(|line| PathBuf::from(line.trim())).collect())
}

pub fn same_path(a: &str, b: &Path) -> bool {
    a.eq_ignore_ascii_case(&b.display().to_string())
}
