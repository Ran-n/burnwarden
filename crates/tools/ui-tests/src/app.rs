/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.475143
+ Revised: 	2026/12/27 13:48:44.851962
*/

//! The app under test: one process in driver mode, talked to over stdin/stdout.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::fresh::ensure_fresh_binary;
use crate::image::Image;

const REPLY_TIMEOUT: Duration = Duration::from_secs(30);
/// Long enough for a computer busy with a build, where everything takes ten times longer; an app that
/// really hangs is still caught.
const QUIT_TIMEOUT: Duration = Duration::from_secs(60);

/// The file in the app's home that takes its error output.
const STDERR_FILE: &str = "stderr.log";

pub struct TestApp {
    child: Child,
    stdin: ChildStdin,
    lines: mpsc::Receiver<String>,
    /// Where the app's error output goes: checked for errors once it has ended.
    stderr: PathBuf,
    /// Errors the case causes on purpose, each by a part of its line: allowed, and required.
    expected_errors: Vec<String>,
}

/// The longest [`TestApp::settle`] waits for the window to stop changing.
pub const SETTLE_LIMIT: Duration = Duration::from_secs(5);

/// Stops a child that can't be left running, saying so when it can't be.
fn stop_or_say(child: &mut std::process::Child) {
    if let Err(error) = child.kill().and_then(|()| child.wait()) {
        eprintln!("the copy {} couldn't be stopped: {error}", child.id());
    }
}

/// The debug app binary next to this test's own build.
pub fn app_binary() -> PathBuf {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let name = if cfg!(windows) { "burnwarden.exe" } else { "burnwarden" };
    crate_root.join("../../../target/debug").join(name)
}

/// What GPUI logs when the person locks the screen, or a permission prompt covers it, during a run:
/// Windows then tells no program where the pointer is. Nothing the app does or could avoid.
const SCREEN_LOCKED: &str = "unable to get cursor position: Access is denied. (0x80070005)";

impl TestApp {
    /// Starts the app on `home` (seeded) with extra environment, and waits for its window.
    pub fn launch(home: &Path, environment: &[(&str, String)]) -> Result<TestApp, String> {
        let app = TestApp::start(home, environment, &[])?;
        wait_for_window(app.child.id())?;
        Ok(app)
    }

    /// Starts `program` (an installed copy of the debug program) the same way, and waits for its window.
    pub fn launch_program(program: &Path, home: &Path, environment: &[(&str, String)]) -> Result<TestApp, String> {
        let app = TestApp::start_program(program, home, environment, &[])?;
        wait_for_window(app.child.id())?;
        Ok(app)
    }

    /// Starts the app as the logon entry does; whether a window opens is the test's to find out.
    pub fn launch_minimized(home: &Path, environment: &[(&str, String)]) -> Result<TestApp, String> {
        TestApp::start(home, environment, &["--minimized"])
    }

    /// Starts the app a second time on `home`, where it should hand over and end by itself.
    pub fn launch_again(home: &Path) -> Result<ExitStatus, String> {
        let mut second = command(home)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        let deadline = Instant::now() + QUIT_TIMEOUT;
        while Instant::now() < deadline {
            match second.try_wait() {
                Ok(Some(status)) => return Ok(status),
                Ok(None) => {}
                Err(error) => {
                    // Not left running: a child isn't stopped when it is dropped.
                    stop_or_say(&mut second);
                    return Err(format!("the second copy couldn't be watched: {error}"));
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        second.kill().and_then(|()| second.wait()).map_err(|error| error.to_string())?;
        Err("the second copy kept running".to_owned())
    }

    fn start(home: &Path, environment: &[(&str, String)], arguments: &[&str]) -> Result<TestApp, String> {
        ensure_fresh_binary()?;
        TestApp::start_program(&app_binary(), home, environment, arguments)
    }

    fn start_program(
        program: &Path,
        home: &Path,
        environment: &[(&str, String)],
        arguments: &[&str],
    ) -> Result<TestApp, String> {
        let mut command = command_for(program, home);
        command
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(std::fs::File::create(home.join(STDERR_FILE)).map_err(|e| e.to_string())?));
        for (name, value) in environment {
            command.env(name, value);
        }
        let mut child = command.spawn().map_err(|error| format!("couldn't start {}: {error}", program.display()))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let lines = read_lines(child.stdout.take().ok_or("no stdout")?);
        let mut app = TestApp { child, stdin, lines, stderr: home.join(STDERR_FILE), expected_errors: Vec::new() };
        app.wait_until_loaded()?;
        Ok(app)
    }

    /// Sends one command and returns its `@@{…}` answer; a failed command is an error.
    pub fn send(&mut self, command: Value) -> Result<Value, String> {
        writeln!(self.stdin, "{command}").and_then(|()| self.stdin.flush()).map_err(|e| e.to_string())?;
        let reply = self.next_reply()?;
        if reply.get("ok") == Some(&Value::Bool(true)) {
            Ok(reply)
        } else {
            Err(format!("{command} failed: {}", reply.get("error").unwrap_or(&reply)))
        }
    }

    fn next_reply(&mut self) -> Result<Value, String> {
        let deadline = Instant::now() + REPLY_TIMEOUT;
        loop {
            let left = deadline.checked_duration_since(Instant::now()).ok_or("the app didn't answer in time")?;
            let line = self.lines.recv_timeout(left).map_err(|_| "the app didn't answer (gone or too slow)")?;
            if let Some(json) = line.strip_prefix("@@") {
                return serde_json::from_str(json).map_err(|error| format!("unreadable answer {json}: {error}"));
            }
        }
    }

    pub fn state(&mut self) -> Result<Value, String> {
        self.send(json!({ "cmd": "state" }))
    }

    /// Applies settings (merged) and a window size, then waits for the screen to settle.
    pub fn show(&mut self, settings: Value, size: (u32, u32)) -> Result<(), String> {
        self.send(json!({ "cmd": "show", "settings": settings, "size": [size.0, size.1] })).map(drop)
    }

    /// The app's process id.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// The app's window while it shows; hidden in the tray it has none to give.
    pub fn window(&self) -> Result<isize, String> {
        desktop::test_window::find_window(self.child.id()).ok_or_else(|| "the app has no window".to_owned())
    }

    /// The window's pixels, after moving its hover state to an empty bottom-left corner:
    /// Windows sends the real mouse to the invisible window too, and a hover highlight left by
    /// it would make captures depend on where the cursor happens to be.
    pub fn capture(&self) -> Result<Image, String> {
        let window = self.window()?;
        let first = desktop::test_window::capture(window).map_err(|error| error.to_string())?;
        desktop::test_window::hover(window, 2, first.height as i32 - 2).map_err(|error| error.to_string())?;
        std::thread::sleep(Duration::from_millis(150));
        let capture = desktop::test_window::capture(window).map_err(|error| error.to_string())?;
        Ok(Image { width: capture.width, height: capture.height, rgba: capture.rgba })
    }

    /// Waits until the window shows what its state says: two captures a moment apart agree. Fails
    /// if it keeps changing for [`SETTLE_LIMIT`], so a test never goes on with a half-drawn window.
    pub fn settle(&self) -> Result<(), String> {
        let deadline = Instant::now() + SETTLE_LIMIT;
        let mut last = self.capture()?;
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let next = self.capture()?;
            if next.rgba == last.rgba {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err(format!("the window kept changing for {} s", SETTLE_LIMIT.as_secs()));
            }
            last = next;
        }
    }

    /// A click at physical client coordinates, posted to the window.
    pub fn click(&self, (x, y): (i32, i32)) -> Result<(), String> {
        desktop::test_window::click(self.window()?, x, y).map_err(|error| error.to_string())
    }

    /// Escape, posted to the window.
    pub fn press_escape(&self) -> Result<(), String> {
        desktop::test_window::press_escape(self.window()?).map_err(|error| error.to_string())
    }

    /// Turns the mouse wheel over physical client coordinates; positive notches scroll down.
    pub fn scroll(&self, (x, y): (i32, i32), notches: i32) -> Result<(), String> {
        desktop::test_window::scroll(self.window()?, x, y, notches).map_err(|error| error.to_string())
    }

    /// The window's close button.
    pub fn close_window(&self) -> Result<(), String> {
        desktop::test_window::close(self.window()?).map_err(|error| error.to_string())
    }

    /// Waits for the app to end by itself; how it ended.
    pub fn wait_for_exit(&mut self) -> Result<ExitStatus, String> {
        let deadline = Instant::now() + QUIT_TIMEOUT;
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().map_err(|error| error.to_string())? {
                return self.no_errors_logged().map(|()| status);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Err(format!("the app didn't end in time; its last log lines:\n{}", self.log_tail()))
    }

    /// The last lines of the app's log file (in its home, beside the error output), to say why it
    /// didn't end.
    fn log_tail(&self) -> String {
        const SHOWN: usize = 12;
        let logs = self.stderr.with_file_name("data").join("logs");
        let newest = std::fs::read_dir(&logs)
            .map_err(|error| error.to_string())
            .map(|entries| entries.filter_map(Result::ok).map(|entry| entry.path()).max());
        match newest.map(|path| path.map(std::fs::read_to_string)) {
            Ok(Some(Ok(text))) if text.trim().is_empty() => "(the log is empty: nothing at its level)".to_owned(),
            Ok(Some(Ok(text))) => {
                let lines: Vec<String> = text.lines().map(without_colours).collect();
                lines[lines.len().saturating_sub(SHOWN)..].join("\n")
            }
            Ok(Some(Err(error))) => format!("(its log couldn't be read: {error})"),
            Ok(None) => format!("(no log in {})", logs.display()),
            Err(error) => format!("(no log folder {}: {error})", logs.display()),
        }
    }

    /// Marks an error this case causes on purpose (a part of its log line): it is then allowed when
    /// the app ends, and must have been logged.
    pub fn expect_error(&mut self, part: &str) {
        self.expected_errors.push(part.to_owned());
    }

    /// Every way the app ends must be clean: an error it (or GPUI) logged fails the case, with the
    /// lines, unless the case expected it. The tests run it at `warn`, so errors reach the file.
    pub fn no_errors_logged(&self) -> Result<(), String> {
        let text = std::fs::read_to_string(&self.stderr).map_err(|error| format!("the app's stderr: {error}"))?;
        let errors: Vec<String> =
            text.lines().map(without_colours).filter(|line| line.split_whitespace().nth(2) == Some("ERROR")).collect();
        let is_expected = |line: &String| {
            line.contains(SCREEN_LOCKED) || self.expected_errors.iter().any(|part| line.contains(part.as_str()))
        };
        let unexpected: Vec<&String> = errors.iter().filter(|line| !is_expected(line)).collect();
        if !unexpected.is_empty() {
            let lines: Vec<&str> = unexpected.iter().map(|line| line.as_str()).collect();
            return Err(format!("the app logged errors: {}", lines.join(" | ")));
        }
        match self.expected_errors.iter().find(|part| !errors.iter().any(|line| line.contains(part.as_str()))) {
            Some(missing) => Err(format!("the expected error \"{missing}\" wasn't logged")),
            None => Ok(()),
        }
    }

    /// Waits until `condition` holds for the state, or fails after `timeout`.
    pub fn wait_for(&mut self, timeout: Duration, condition: impl Fn(&Value) -> bool) -> Result<Value, String> {
        let deadline = Instant::now() + timeout;
        loop {
            let state = self.state()?;
            if condition(&state) {
                return Ok(state);
            }
            if Instant::now() > deadline {
                return Err(format!("timed out; last state: {state}"));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }

    /// The stand-in's figures have arrived.
    fn wait_until_loaded(&mut self) -> Result<(), String> {
        self.wait_for(Duration::from_secs(30), |state| state["meter"]["limits"].as_u64().unwrap_or(0) > 0).map(drop)
    }

    /// Lines the app printed after the last answer (for example what it would restart).
    pub fn quit(mut self) -> Result<Vec<String>, String> {
        // A refused write means the app already ended; waiting says how, and the write's error joins it.
        let sent = writeln!(self.stdin, "{}", json!({ "cmd": "quit" }));
        // Dropping an app that is still running kills it.
        let unsent = |error: String| match &sent {
            Err(write) => format!("{error} (the quit couldn't be sent: {write})"),
            Ok(()) => error,
        };
        let status = self.wait_for_exit().map_err(unsent)?;
        if !status.success() {
            return Err(unsent(format!("the app ended with {status} after a clean quit")));
        }
        Ok(self.lines.try_iter().collect())
    }

    pub fn has_exited(&mut self) -> bool {
        self.exit_status().is_some()
    }

    /// How the app ended, once it has.
    pub fn exit_status(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    pub fn remaining_output(&self) -> Vec<String> {
        self.lines.try_iter().collect()
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        if !self.has_exited()
            && let Err(error) = self.child.kill().and_then(|()| self.child.wait().map(drop))
        {
            eprintln!("the test app {} couldn't be stopped: {error}", self.child.id());
        }
    }
}

/// A log line without its terminal colour codes (`ESC [ … m`).
fn without_colours(line: &str) -> String {
    let mut plain = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // Skip to the code's closing letter.
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            plain.push(c);
        }
    }
    plain
}

fn command(home: &Path) -> Command {
    command_for(&app_binary(), home)
}

fn command_for(program: &Path, home: &Path) -> Command {
    let mut command = Command::new(program);
    command.env("BURNWARDEN_HOME", home).env("BURNWARDEN_UI_TEST", "1").env("LOG_LEVEL", "warn");
    command
}

fn read_lines(stdout: std::process::ChildStdout) -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    receiver
}

fn wait_for_window(pid: u32) -> Result<isize, String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Some(window) = desktop::test_window::find_window(pid) {
            return Ok(window);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("the app's window didn't appear".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_codes_are_taken_out_of_a_log_line() {
        let line = "2026-12-15 08:19:23 \u{1b}[31mERROR\u{1b}[0m : Invalid window handle.";
        assert_eq!(without_colours(line), "2026-12-15 08:19:23 ERROR : Invalid window handle.");
        assert_eq!(without_colours(line).split_whitespace().nth(2), Some("ERROR"));
    }
}
