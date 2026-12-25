/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:49.010956
+ Revised: 	2026/12/25 01:33:07.138661
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The verified setup is kept until the app
//! closes, then run without a window; it waits for this copy to end, installs, and reopens the app.
//! A note left beside it says a setup was started: the setup deletes it when it finishes, so a
//! note still there at the next start means the setup stopped part-way. An all-users copy's setup
//! runs as administrator and leaves the note alone: the version then running says how it went.

use std::path::{Path, PathBuf};

use semver::Version;

use crate::registration::InstalledFor;

/// Every setup run with no window and no question: an error ends it instead of asking.
const SILENT: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

/// How long the setup waits for the closing copy to end, in seconds. It ends in a second or two;
/// past this the setup stops, changing nothing, and reopens the app.
const QUIT_WAIT_SECONDS: u32 = 60;

/// How the app comes back once the setup ends: as it was when it closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reopen {
    Window,
    Tray,
    /// It doesn't: the setup runs as another account, which would open it as theirs.
    Never,
}

impl Reopen {
    /// The setup's switch; without one it leaves the app closed.
    fn switch(self) -> Option<&'static str> {
        match self {
            Reopen::Window => Some("/REOPEN=window"),
            Reopen::Tray => Some("/REOPEN=tray"),
            Reopen::Never => None,
        }
    }
}

/// What the setup does about the copy that is running in the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunningCopy {
    /// It is closing to update: wait for it to end by itself.
    WaitForItToQuit,
    /// It stays open: close it the way any reinstall does.
    CloseIt,
}

/// One silent run of the setup.
#[derive(Debug, Clone, Copy)]
pub struct SetupRun<'a> {
    /// The folder the installed copy is in: the setup installs there, whatever it remembers.
    pub folder: &'a Path,
    /// Setup's own log, kept for a failure.
    pub log: &'a Path,
    /// The note the setup deletes when it finishes; none for an administrator's, which deletes nothing of the user's.
    pub note: Option<&'a Path>,
    pub reopen: Reopen,
    pub running: RunningCopy,
    /// Said to the setup, which would otherwise look for itself, and with both an all-users record and this
    /// user's it would take its default (all users) for either copy.
    pub installed_for: InstalledFor,
}

impl SetupRun<'_> {
    /// The setup's command line. `/WAITQUIT` makes it wait for the running copy to end before it
    /// replaces anything; `/REOPEN` starts the app again when the setup ends, finished or not.
    pub fn arguments(&self) -> Vec<String> {
        let mut arguments: Vec<String> = SILENT.iter().map(|flag| (*flag).to_owned()).collect();
        arguments.push(mode_switch(self.installed_for).to_owned());
        arguments.push(format!("/DIR={}", self.folder.display()));
        arguments.push(format!("/LOG={}", self.log.display()));
        arguments.extend(self.note.map(|note| format!("/PENDING={}", note.display())));
        if self.running == RunningCopy::WaitForItToQuit {
            arguments.push(format!("/WAITQUIT={QUIT_WAIT_SECONDS}"));
        }
        arguments.extend(self.reopen.switch().map(str::to_owned));
        arguments
    }
}

/// Setup's own switch for the mode a copy was installed in.
fn mode_switch(installed_for: InstalledFor) -> &'static str {
    match installed_for {
        InstalledFor::OneUser => "/CURRENTUSER",
        InstalledFor::AllUsers => "/ALLUSERS",
    }
}

/// The note's name in the download folder. Not a download's name, so the age-based clean-up
/// leaves it: it is read and deleted at the next start.
pub const PENDING_NOTE: &str = "burnwarden-setup-pending.txt";

/// What the note says: which version the setup was installing, its release page, and its log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSetup {
    pub version: Version,
    pub page: String,
    pub log: PathBuf,
}

impl PendingSetup {
    /// One line each: version, page, log. A forge's page with a line break in it would shift the
    /// lines, so control characters are left out of it.
    pub fn to_text(&self) -> String {
        let page: String = self.page.chars().filter(|c| !c.is_control()).collect();
        format!("{}\n{page}\n{}\n", self.version, self.log.display())
    }

    /// The note read back; `None` for anything else, which the caller logs and deletes.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim);
        let version = Version::parse(lines.next()?).ok()?;
        let page = lines.next().filter(|page| page.starts_with("https://"))?.to_owned();
        let log = PathBuf::from(lines.next().filter(|log| !log.is_empty())?);
        Some(Self { version, page, log })
    }
}

/// The setup's download name in the download folder; downloads' age-based clean-up removes it later.
pub fn staged_setup_name(version: &Version) -> String {
    format!("{}setup-{version}.exe", super::DOWNLOAD_PREFIX)
}

/// Whether `name` is one [`staged_setup_name`] gives.
pub fn is_staged_setup(name: &str) -> bool {
    name.strip_prefix(super::DOWNLOAD_PREFIX).is_some_and(|rest| rest.starts_with("setup-") && rest.ends_with(".exe"))
}

/// The log of an all-users copy's setup, in the program's own folder: an administrator's file never goes to the
/// user's download folder, which another program could turn into a link.
pub const ADMIN_LOG: &str = "burnwarden-update-setup.log";

/// Where an administrator's setup unpacks itself, in the program's own folder: in the user's Temp, any program of
/// theirs could put another folder in its place.
pub const ADMIN_TEMP: &str = "burnwarden-update-temp";

/// Its log's name, beside it.
pub fn setup_log_name(version: &Version) -> String {
    format!("{}setup-{version}.log", super::DOWNLOAD_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_with_a_line_break_cant_shift_the_note() {
        let pending = PendingSetup {
            version: Version::new(1, 2, 0),
            page: "https://example.invalid/v1.2.0\nC:\\elsewhere.log".to_owned(),
            log: PathBuf::from(r"C:\cache\setup.log"),
        };
        let read = PendingSetup::parse(&pending.to_text()).unwrap();
        assert_eq!(read.log, PathBuf::from(r"C:\cache\setup.log"));
        assert_eq!(read.page, "https://example.invalid/v1.2.0C:\\elsewhere.log");
    }

    #[test]
    fn the_setup_runs_silent_into_the_running_folder_and_reopens_the_app() {
        let run = SetupRun {
            folder: Path::new(r"C:\Users\x\AppData\Local\Programs\burnwarden"),
            log: Path::new(r"C:\cache\updates\setup.log"),
            note: Some(Path::new(r"C:\cache\updates\burnwarden-setup-pending.txt")),
            reopen: Reopen::Tray,
            running: RunningCopy::WaitForItToQuit,
            installed_for: InstalledFor::OneUser,
        };
        assert_eq!(
            run.arguments(),
            [
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/CURRENTUSER",
                r"/DIR=C:\Users\x\AppData\Local\Programs\burnwarden",
                r"/LOG=C:\cache\updates\setup.log",
                r"/PENDING=C:\cache\updates\burnwarden-setup-pending.txt",
                "/WAITQUIT=60",
                "/REOPEN=tray",
            ]
        );
        let other = SetupRun {
            reopen: Reopen::Window,
            running: RunningCopy::CloseIt,
            installed_for: InstalledFor::AllUsers,
            ..run
        }
        .arguments();
        assert_eq!(other[3], "/ALLUSERS");
        assert!(
            other.contains(&"/REOPEN=window".to_owned())
                && !other.iter().any(|argument| argument.starts_with("/WAITQUIT")),
            "{other:?}"
        );
    }

    #[test]
    fn an_administrators_setup_names_no_note_and_may_leave_the_app_closed() {
        let folder = Path::new(r"C:\Program Files\BurnWarden");
        let run = SetupRun {
            folder,
            log: &folder.join(ADMIN_LOG),
            note: None,
            reopen: Reopen::Never,
            running: RunningCopy::WaitForItToQuit,
            installed_for: InstalledFor::AllUsers,
        };
        let arguments = run.arguments();
        assert!(!arguments.iter().any(|argument| argument.starts_with("/PENDING") || argument.starts_with("/REOPEN")));
        assert!(arguments.contains(&r"/LOG=C:\Program Files\BurnWarden\burnwarden-update-setup.log".to_owned()));
    }

    #[test]
    fn the_note_reads_back_what_was_written() {
        let note = PendingSetup {
            version: Version::parse("1.2.0").unwrap(),
            page: "https://github.com/Ran-n/burnwarden/releases/tag/v1.2.0".to_owned(),
            log: PathBuf::from(r"C:\cache\updates\burnwarden-update-setup-1.2.0.log"),
        };
        assert_eq!(PendingSetup::parse(&note.to_text()), Some(note.clone()));
        assert_eq!(PendingSetup::parse(&note.to_text().replace('\n', "\r\n")), Some(note));
    }

    #[test]
    fn a_damaged_note_is_not_read() {
        for text in ["", "1.2.0", "not a version\nhttps://x\nlog", "1.2.0\nhttp://plain\nlog", "1.2.0\nhttps://x\n"] {
            assert_eq!(PendingSetup::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_setup_and_its_log_are_cleaned_like_downloads() {
        let version = Version::parse("1.2.0").unwrap();
        assert_eq!(staged_setup_name(&version), "burnwarden-update-setup-1.2.0.exe");
        assert!(is_staged_setup(&staged_setup_name(&version)));
        assert!(!is_staged_setup(&setup_log_name(&version)) && !is_staged_setup(ADMIN_LOG));
        assert_eq!(setup_log_name(&version), "burnwarden-update-setup-1.2.0.log");
        assert!(!PENDING_NOTE.starts_with(super::super::DOWNLOAD_PREFIX));
    }
}
