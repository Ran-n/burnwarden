/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:52.526714
+ Revised: 	2026/12/23 00:01:31.957639
*/

//! What the tests read and change on this computer: the test installation's record and
//! shortcuts, and the copies running, through PowerShell.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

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

/// Runs `command` to the end and returns its output, or stops it (and what it started) and fails
/// once `limit` passes, so a stuck program can't hang the run.
pub fn run_within(command: &mut Command, limit: Duration) -> Result<Output, String> {
    let child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|error| error.to_string())?;
    let id = child.id();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || drop(sender.send(child.wait_with_output())));
    match receiver.recv_timeout(limit) {
        Ok(output) => output.map_err(|error| error.to_string()),
        Err(_) => {
            let killed = Command::new("taskkill").args(["/PID", &id.to_string(), "/T", "/F"]).status();
            Err(format!("still running after {} s, stopped ({killed:?})", limit.as_secs()))
        }
    }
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
