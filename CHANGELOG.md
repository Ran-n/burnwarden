<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:23.582316
+ Revised: 	2026/12/27 22:25:46.799432
-->

# Changelog

All notable changes to BurnWarden (called claudemeter up to 0.3.1) are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.10.0] - 2026-12-27

### Added

- Added a button to an update problem's bar that opens the release page, instead of an address to type
- Added the time to a limit reset's last day once it is two days away or less

### Changed

- The license is now PBL v2.1; earlier releases stay under v2.0
- Changed About's licence name to a link to its text on GitHub, and moved the libraries' licences to a text file that **Third-party licences** opens; neither unfolds inside About any more
- Changed the messages for settings that couldn't be saved and for a refused start at logon to say what to do
- Changed the reads after a service that couldn't be reached to come within 5 minutes, whatever the interval

### Fixed

- Fixed the usage figures and the promotion staying as they were before the computer slept, for up to an hour or a day after it woke: they are read again within seconds
- Fixed the previous account's name, plan and API balance showing beside another account's usage after signing in to Claude Code with it
- Fixed a settings file in another text encoding never being replaced, so no change was ever saved again; it is now kept aside like any damaged file
- Fixed **Cancel** and the one-minute limit doing nothing while a server took an update's request and never answered
- Fixed a skipped version hiding a newer one that was still being published, and **Stop skipping** staying after a newer version was installed
- Fixed the plan still showing a promotion's multiple after the promotion ended
- Fixed BurnWarden closing with the terminal it was started from
- Fixed BurnWarden running without its tray icon when it started at logon before the taskbar: it waits for the taskbar for up to 30 seconds
- Fixed the last changes to the settings being lost when Windows shut down during an update's download
- Fixed an answer with only unreadable limits showing as a plan without limits
- Fixed screen readers reading none of the figures, messages and errors, only the buttons, and the refresh and theme choices without what they are for
- Fixed switches that are off being almost invisible
- Fixed the Credits tab writing a log line each time it was drawn

### Security

- Fixed the user's folder, with their name, being written to the log when an update couldn't be saved

## [0.9.1] - 2026-12-27

### Fixed

- Fixed a failed update check waiting 15 minutes, or for ever with automatic checks off, when the settings were saved by a newer version: it is made again after 1, 2, 4… minutes, at most an hour, until GitHub or GitLab answers
- Fixed the test of About's animations failing, and the cases after it, when an animation starts late

## [0.9.0] - 2026-12-27

### Added

- Added each language's flag beside its name where the language is chosen; a screen reader reads the name

### Changed

- Changed the automatic update check to run two seconds after every start and every hour while BurnWarden stays open, instead of once a day, so a new version shows as soon as you open it; after a failed check, or a release still going up, it asks again in 15 minutes instead of an hour
- Changed an update check that came due while the computer slept to run as soon as it wakes
- Changed the language choice in Settings to one button with the flag and name of the language in use, which opens the list of languages; *System* is no longer in it, and BurnWarden follows Windows' language until you pick one
- Changed the README's privacy notes to say when BurnWarden looks for updates, what the request holds and how to turn it off

### Security

- Updated `zbus` 6 to 6.9.0 for RUSTSEC-2026-0724; it is a Linux library that the Windows program never contains, so the dependency check ignores the same advisory in `zbus` 5, which the toolkit still asks for

## [0.8.1] - 2026-12-25

The first release with what 0.8.0 lists: 0.8.0 was tagged but never published.

### Security

- Fixed the administrator step of an all-users copy's update keeping its files in your own download folder, where another program of yours could have led them elsewhere on the computer: they are all in BurnWarden's own folder now
- Changed the administrator step to read the download once and to write and run only the bytes it checked
- Changed an all-users copy's installer to unpack itself in BurnWarden's own folder instead of your temporary folder, where another program could have put its own file in its place

### Changed

- Changed an all-users copy's update to ask for administrator permission while BurnWarden is still open: after a no, or when the step fails, it stays open at the version you have and the bar says why
- Changed an all-users copy to always update through the administrator step, also where its folder can be written

### Fixed

- Fixed the installer and the uninstaller not noticing BurnWarden open in another person's session on the same computer: they stop and say so
- Fixed an update approved with another account's password opening BurnWarden as that account: it stays closed, for you to open
- Fixed a second update clearing the files of an installer still running
- Fixed a portable copy reporting an installed copy's stopped installer as its own
- Fixed Windows' own box about a refused administrator step holding the update up: only BurnWarden's message shows, and it says that permission wasn't given also when the computer's rules refuse it without asking
- Fixed the installer opening BurnWarden a second time after it gave up on a copy still running
- Fixed one running mark that couldn't be held keeping the others from being held
- Fixed the installer closing, by force, any other program that had BurnWarden's file open at that moment, such as an antivirus or a backup: it closes only BurnWarden, and asks first when it shows its window
- Fixed the release build losing its runner, which the installer had closed for the same reason
- Fixed the release build's installed-copies test being able to hang without a word: each case has a limit, says what it is doing, and names what was running when it stuck

## [0.8.0] - 2026-12-24

### Changed

- Changed the checks to run on the PC before each push; GitHub runs them only for pull requests and by hand
- Extended the development guide with how the release build's installer test hung on 2026-12-23 and the time limits it has now
- Changed the installer to propose installing for all users, which needs administrator permission; installing only for one user is still offered. A copy already installed keeps the way it was installed when it updates
- Changed a copy installed for all users to update through its installer after one administrator prompt; a no opens BurnWarden again at the version you have, and says so

### Fixed

- Fixed the test of a crashed release source failing on a busy computer
- Fixed BurnWarden staying closed when an update's installer couldn't be started: this version opens again
- Fixed the release build's installer test hanging for good when Setup or the uninstaller stalls: it now fails after 3 minutes, naming what was still running

### Removed

- Removed Codeberg from the README, the guides and the release steps; BurnWarden is published on GitHub and GitLab only

## [0.7.0] - 2026-12-23

### Added

- Added Galician: the whole app (window, tray, dialogs and the installer) is in Galician too, chosen at **Settings › General › Language** or followed from a Galician Windows; it comes first in the list
- Added animations to About's pictures, played on a click: BurnWarden's flame flickers while its eye blinks twice to rehydrate itself, and Breren's logo forms, its huts settling and its walls tracing in from the inside out. Nothing plays when Windows asks for fewer animations

### Changed

- Changed the update and free-reset buttons to have more room around their labels
- Changed the usage promotion's line to say its multiple and count down to its end to the second, in every unit (*2× usage · 12d 4h 30m 33s left*), translated, in gold
- Changed the account line to start with the plan, its name in green and its multiple in gold; during a promotion the multiple includes it (*Max 5×* reads *Max 10×* under 2× usage)
- Changed About's layout so it fits the smallest window: Breren's logo sits beside the app's name and *Read the licence* beside the licence
- Changed the README's badges to the download button, the three forges' releases, the version and the licence
- Moved the checks CI runs into `packaging/ci.sh`, which `bash packaging/ci.sh` runs on the maintainer's PC before a push, so local and CI results match

### Fixed

- Fixed the free reset's button being refused by Anthropic's service: it is now **Use on claude.ai** and opens claude.ai's usage page, where the reset is used. BurnWarden no longer sends any request that changes the account
- Fixed the plan's name, a used reset's *Used* and the keep-on-top pin being too faint to read easily in the light theme: green on the window is a deeper green now
- Fixed a promotion notice left on months after its end counting down to the same date a year later, and being asked about every half hour for as long as it stayed: after a day past its end it is checked every twelve hours
- Fixed a reset grant whose total the answer leaves out, or gives wrongly, reading *1 of 0 left*: it says only how many are left
- Fixed a promotion multiple in brackets (*(3x)*) being skipped, and a headline with several (*2x, 3x on weekends*) reading the last one: the first now counts
- Fixed Claude Code's state file being read whole if it grew past the size limit after its size was checked
- Fixed a promotion headline with a *1x* before its real multiple showing no multiple
- Fixed answer fields of the wrong kind (a yes/no given as text, a reset total that isn't a number) being read as *no* or zero without a line in the log
- Fixed old update downloads dated in the future, after the computer's clock was set back, being kept until the clock caught up
- Fixed an account or organisation id being accepted on length alone before it went into a request; it must have a UUID's shape now
- Fixed **Skip this version** or **Stop skipping** pressed while an update check was running being undone when it finished (the version offered again, or left skipped with no offer for up to a day): such a check is asked again at once, whatever it answered
- Fixed a failed check started by newer data (the app finding a newer version on disk) not being retried: the next timed check asks again for it
- Fixed a refresh asked for while one was running going out at once even when the first had just been refused for too many requests, instead of waiting its turn
- Fixed the installer's note being left behind when the installer couldn't start, so the next start reported an update that had stopped part-way
- Fixed an update that installed fully but couldn't delete its note being reported at the next start as one that stopped part-way
- Fixed a second copy started while the installer was still updating reporting that update as stopped part-way: the installer now holds a mark while it runs, and a copy starting meanwhile leaves the update's note alone
- Fixed the promotions check giving up on a sign-in Claude Code had just renewed: like the usage requests, it reads the sign-in again once and retries
- Fixed a portable copy deleting, unreported, the note of an installed copy's update that had stopped part-way
- Fixed a usage answer whose limits had all changed shape showing as an account without limits instead of a problem
- Fixed **Settings › ←** going to the Usage tab after a restart instead of the usage tab last shown
- Fixed keep-on-top staying off for good after Windows refused it once: it is tried again at the next change
- Fixed settings that couldn't be saved on the way out being lost without a word: a message says so once the app has closed, and what to do
- Fixed a settings file far too large to be BurnWarden's being read whole: it is set aside as damaged
- Fixed the faded limits under a used-up limit's countdown being too faint to read (about 2:1): they are now in the muted text colour
- Fixed the **Dismiss** and × buttons on a red problem bar being drawn in the page's text colour, hard to read on the red: they take the bar's own
- Fixed a second problem with the app (settings not saved, logs unavailable) hiding the first: they now wait in turn, the next showing once one is dismissed
- Fixed a failed check for newer data being forgotten when a **Check now** that failed came after it
- Fixed the Spanish *a las 01:05* for times in the one o'clock hour: *a la 01:05*
- Fixed the Spanish *Úsalo antes del* for a reset's last day, which excluded that day: *Úsalo hasta el*
- Fixed the installer's log, named in the *stopped part-way* bar, being deleted with old downloads 40 minutes later
- Fixed a claudemeter copy whose takeover stopped before any file was replaced not coming back: the old program is reopened
- Fixed the update-installer note being written through whatever stood at its name
- Fixed the installer kept for an update and the note of an installed copy's first-start refresh being written through whatever stood at their names; like the updater's other files, they are created fresh
- Fixed a failure to cloak the test window being reported with an unrelated system message
- Pinned `cargo-audit` in CI and gave the checks job a time limit

## [0.6.0] - 2026-12-22

### Added

- Added a **Use reset** button: on the Resets tab, and in the Usage tab's countdown when a limit is used up and a free reset is waiting. It asks to confirm, uses the reset the service names as next, never retries, refreshes the figures, and says whether it was used, refused or not known, in English and Spanish. The request follows what Claude Code is believed to send and is untested until a first real use; a request the service doesn't understand uses nothing and says so
- Added the usage promotion on now, such as 2× usage over the holidays, in the usage tabs' bottom line, read from the same notice Claude Code shows: at start, then every three hours while none is on; while one is on, about once a day and an hour after the end its notice names
- Added the rendered tests for using a reset (used, and refused) on the test stand-in, and unit tests for the request and every kind of answer
- Added a message when the installer an update started stops part-way, with its log and the release page, and one when it can't be started at all, in English and Spanish
- Added `cargo audit` to CI, so a dependency with a known vulnerability fails the build
- Added the installed-copy tests: a real installation, updated through its installer from the banner, and finishing an older updater's update of BurnWarden and of claudemeter; the release workflow runs them

### Changed

- Changed Settings › About: **Read the licence** opens BurnWarden's licence in full, with the libraries' licences after it, in place of the Credits link
- Changed the installer to remove claudemeter's old program only once the install has finished, so a cancelled setup leaves it working
- Changed the installer test and the installed-copy tests to start every copy with an empty Claude Code folder, so they never read your sign-in or ask Anthropic anything
- Changed the release guide to say which old files Codeberg still holds
- Changed how the name is written, from Burnwarden to BurnWarden, everywhere it shows: the window, the tray, the installer, Windows' list of apps and the docs
- Changed how an installed copy updates: it runs the new version's installer without a window as it restarts, so its shortcuts, uninstaller and entry in Windows' list of apps are renewed with the program, and it comes back as it was; a portable copy still replaces its program
- Changed the first start after an in-app update made by 0.5.0 or older: an installed copy runs its own version's installer once, so the shortcuts and uninstaller the old updater left behind are renewed
- Changed the installer test to keep Setup's logs when it fails, and to cover the app's own update: waiting for the closing copy, a shortcut spelled in another case, reopening in the tray, and giving up on a copy that doesn't close

## [0.5.0] - 2026-12-20

### Added

- Added a live countdown that takes the Usage tab over when the session or the week is used up: it runs to the second until you can go on, says which limit it is, when you're back and, when extra-usage credits are on, how much of them is used, and fades the limits that don't matter until then
- Added room for warnings and update offers: they show as a bar at the top and the window grows by the bar's height, then shrinks back when it goes, so nothing is covered; the size it remembers stays yours
- Added a Credits page, opened from About, with every library the app is built from and its license to read there
- Added a way to run the real-mouse UI tests on GitHub, for when the computer is locked or busy

### Changed

- Changed the window to be lower, 460 × 280 by default (was 460 × 330) and at least 440 × 276, with every page drawn to fit it without scrolling; a size saved by an older version reopens once at the new default
- Changed the account to one line: name, e-mail, organisation and plan (*Max 5×*)
- Changed Settings to have one bar: its tabs take the place of the usage tabs in the header, with an arrow back to the tab you came from
- Changed Settings › General to hold the theme and the language too, in place of the Appearance tab
- Changed About to fit the window, with the notes that aren't about the app in small print
- Changed the two boxes of the Credits tab to be the same size
- Changed the Resets tab to show the date to use a reset by at the right, under how many are left
- Changed the times of figures and update checks from another day to say the day too
- Changed amounts of money to group their thousands the way each language does
- Changed the first start after claudemeter, while an older copy still runs, to leave all its folders in use for that run, so nothing that copy saves is lost
- Changed a second start of the app to wait for a copy that has only just started instead of saying it doesn't answer
- Changed the guides to describe the new tray icon, the reasons behind the new logo and how the takeover of claudemeter is tested

### Removed

- Removed the faint and amber arcs of the pace, with the key that explained them: a gauge shows only what is used, and *Runs out in …* stays under it
- Removed the one-minute refresh, which the usage service refuses every few reads; a copy set to it refreshes every 5 minutes

### Fixed

- Fixed start at logon being switched off, without a word, after the settings file was damaged or couldn't be read
- Fixed Settings saying *Not checked yet* after every start instead of when updates were last checked
- Fixed a skipped version staying marked as skipped, with no way back, when the check after *Stop skipping* failed
- Fixed the same problem being shown twice, for the usage and for the account, and a lone request to slow down shown for the account
- Fixed an empty plan name, or a linked API organisation without a name, hiding the one that could be shown
- Fixed old log files of claudemeter being kept for good when a day had logs under both names
- Fixed an empty `CLAUDE_CONFIG_DIR` being taken for a folder
- Fixed the path of the program, which holds the user's name, reaching the log when an update couldn't be started
- Fixed the build command in the UI tests' instructions, which named the package `Burnwarden` instead of `burnwarden`
- Fixed the rendered UI tests failing on a busy computer, where a resize or the end of the app takes longer than they waited, and when the screen is locked during a run
- Fixed the real-input tray test failing when Windows keeps the icon among the hidden icons: it now opens them, as a person would

## [0.4.0] - 2026-12-16

### Changed

- Changed the app's name from claudemeter to Burnwarden, with a new logo; the repositories moved to `Ran-n/burnwarden` on GitHub, GitLab and Codeberg, and their old addresses still lead there
- Changed where settings and logs live to the `Breren\burnwarden` folders: they move from `Breren\claudemeter` at the first start
- Changed each release to also carry its programs under claudemeter's names, signed for them, until 2027-06-15, so copies of claudemeter still find their update
- Changed the installer to take over an install of claudemeter in place: it closes and removes the old program, its shortcuts and its start-at-logon entry, which moves to the new name

## [0.3.1] - 2026-12-15

### Changed

- Changed a single "the usage service asked to slow down" refusal to pass without a warning while figures are shown: the service allows about one read every two minutes, so a one-minute interval met one every few reads; refusals in a row still show
- Changed the bottom line to say when the next try comes while the service's wait greys out Refresh now ("Updated 15:11 · next try 15:21")

### Fixed

- Fixed the amber arc of a pace that runs out first looking brown in light mode: it is now a clean amber of its own, drawn solid

## [0.3.0] - 2026-12-15

### Added

- Added the pace to each usage gauge: a faint arc to where the limit ends at reset at the speed used so far, filling the rest of the gauge in the warning colour with "Runs out in …" under it when it runs out first, and a key under the gauges
- Added a pin to the header that keeps the window above other windows with one click (the same setting as in Settings › General); it turns green while on

### Changed

- Changed the window to be smaller: 460 × 330 by default (was 560 × 380), at least 440 × 310, with smaller gauges; a size saved for the bigger window reopens at the new default
- Changed keep-on-top to be on by default for new settings; a copy that saved it off keeps it off
- Changed the Spanish reset countdown to the shorter "Reinicio en …"

### Removed

- Removed the nearest-limit bar from the Usage tab: it only repeated the fullest gauge

### Fixed

- Fixed "Invalid window handle" errors logged every time the window closed: the window is now kept, hidden, while the app runs in the tray (and comes back on the main monitor if its own was unplugged meanwhile), and closing it quits (or hides it while Keep running in the tray is on)
- Fixed a window left on another monitor than the main one reopening at Windows' default size (about 1536 × 1095) on the main monitor: it now reopens where it was, at its own size
- Fixed the administrator step of an update dropping its own log lines: it starts before logging, so it now logs to the terminal when run from one
- Fixed a usage answer with `limits: null` being read as an error instead of no limits (or, beside the older fields, as theirs), and a malformed older-style limit costing the whole answer instead of that limit
- Fixed a limit the service names other than weekly being shown as a model week
- Fixed an older-style used amount too large to hold in whole cents being shown as a huge figure instead of unknown
- Fixed an older-style extra-usage cap written with a decimal point being dropped, and older credits without a currency being dropped without a log line
- Fixed the administrator step's note being lost when it was read but couldn't be deleted
- Fixed a window that couldn't open from the tray failing silently: the app now says so and stays in the tray
- Fixed a download longer than it said being reported as one that ended early: the reason now reads "the download didn't arrive whole"
- Fixed the administrator step's signature read: it now never reads past the size limit, even when the file grows after its size was checked
- Fixed a reset less than a second away reading "0 min"
- Fixed uninstalling while a claudemeter from another folder (a portable copy) was running: the uninstaller now waits only for the copy in its own folder
- Fixed a `LOG_LEVEL` the app couldn't read silently logging warnings only: it now says so and logs at the default level
- Fixed the last log lines at quit being lost: the log is now closed after the final line
- Fixed an update note cut inside a character losing its reason, and a note that couldn't be read being left behind
- Fixed the signing tool overwriting an existing signature, leaving a half-written key or signature after a failed write, and signing a file only named like a release file

## [0.2.1] - 2026-12-11

### Changed

- Changed the log to say whether an update replaced the program directly or with administrator rights
- Changed the log line about a kept update leftover to say that a protected folder's old copy goes at the next Windows restart

### Fixed

- Fixed a command-line usage error from the administrator step being taken for a successful update: its "replaced, record not updated" exit code is now 3, not 2

## [0.2.0] - 2026-12-10

### Added

- Added a bar above the gauges for the nearest limit, the one that stops you first, with its share and reset time

### Changed

- Changed the window's title bar into the app's own header, which drags the window and holds the close button
- Changed the gauges' percentages to sit lower, near the middle of the ring
- Changed the window's default and smallest sizes to 560 × 380 and 460 × 340, so the content keeps the title bar's room; a size saved by 0.1.0 opens once at the new default, where the window was

## [0.1.0] - 2026-12-10

### Added

- Added the usage window, wide and low, with tabs for Usage, Credits, Resets and Activity, and Settings behind a gear
- Added the signed-in account on the Usage tab, with the plan's name set large and its usage multiple under it
- Added an arc gauge per limit (the session, the week, each model's week, and any limit the service adds later), side by side and evenly spread, each with a countdown to its reset
- Added the monthly extra-usage credits and the linked API organisation, with its prepaid credit balance and link date, on the Credits tab
- Added the limit resets your plan grants on the Resets tab: how many are left, the date to use them by, and which are used (claudemeter never uses one)
- Added where the week's usage went on the Activity tab, which can be switched off
- Added reading Claude Code's own sign-in, read-only, and asking the usage service `/usage` asks, under Claude Code's client name
- Added refreshing every 1, 5, 15, 30 or 60 minutes (5 by default), waiting longer when the service asks to slow down, and keeping the last figures on screen with the reason when a refresh fails
- Added the tray icon: a tooltip with the session and week, and **Open claudemeter**, **Refresh now** and **Quit**
- Added hiding to the tray, running on in the tray when the window closes, starting at logon, and one running copy at a time
- Added keeping the window above other windows
- Added light, dark and system themes in the app's own palettes, and English and Spanish
- Added the in-app updater: it checks GitHub and GitLab, verifies the signature and checksum before installing, and restarts into the new version
- Added updating a copy in a folder you can't write to, after one administrator prompt; the administrator's step installs only a newer claudemeter signed with its release key
- Added an installing step to the update bar, after which an update can no longer be cancelled; quitting while it runs still restarts into the new version
- Added an update check at once when claudemeter finds settings saved by a newer version
- Added a message when the settings file can't be read at start, which leaves the file untouched instead of saving defaults over it
- Added keeping every damaged settings file under its own dated name, and keeping the other settings when one group holds a value this version can't read
- Added moving the window back onto the main screen when the screen it was saved on is gone
- Added a dialog for problems before the window opens, such as a running copy that doesn't answer
- Added the uninstaller asking you to quit claudemeter first while it runs
- Added daily log files, the last 14 kept, holding no sign-in token, name or e-mail address
- Added Settings with General, Appearance, Updates and About tabs
- Added a portable program and a per-user installer for Windows
