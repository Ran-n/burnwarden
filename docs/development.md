<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.533941
+ Revised: 	2026/12/27 20:21:33.406982
-->

# BurnWarden development guide

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md)

How BurnWarden is laid out, built, tested and released. New here? Read [Repository layout](#repository-layout), then run the commands in [Build and test](#build-and-test).

[Clone](#clone) · [Repository layout](#repository-layout) · [Build and test](#build-and-test) · [Rendered UI tests](#rendered-ui-tests) · [App icon](#app-icon) · [Releases](#releases)

---

## Clone

| Forge | HTTPS | SSH |
| --- | --- | --- |
| GitHub | `https://github.com/Ran-n/burnwarden.git` | `git@github.com:Ran-n/burnwarden.git` |
| GitLab | `https://gitlab.com/Ran-n/burnwarden.git` | `git@gitlab.com:Ran-n/burnwarden.git` |

---

## Repository layout

One Cargo workspace; crates are grouped by layer (see [design decisions D1](design-decisions.md#d1-project-layout)).

| Crate | Package | What it does |
| --- | --- | --- |
| `app/burnwarden` | `burnwarden` | Composition root: CLI, logging, wiring, the window's life, the tray, the updater's OS pieces, the test driver |
| `model/usage` | `burnwarden-usage` | The usage service: tolerant parsing of limits, credits and account; the HTTPS client with the sign-in; the refresh back-off |
| `model/settings` | `burnwarden-settings` | Every setting, and the JSON settings file |
| `model/update` | `burnwarden-update` | The in-app updater's rules: release check, signatures, verified download, self-replacement, installed-app record |
| `platform/sign-in` | `burnwarden-sign-in` | Reads Claude Code's credentials file, read-only, never printing the token |
| `platform/network` | `burnwarden-network` | A small direct HTTPS client with named failures |
| `platform/desktop` | `burnwarden-desktop` | Program swap, detached launch, installed-app record, start at logon, keeping the window on top, test-window capture |
| `platform/tray` | `burnwarden-tray` | The tray icon and its menu |
| `platform/single-instance` | `burnwarden-single-instance` | One running copy per user |
| `ui/session` | `burnwarden-ui-session` | The running state: latest usage, refresh timer, settings, hidden mode |
| `ui/meter` | `burnwarden-ui-meter` | The usage tabs: Usage, Credits, Resets, Activity |
| `ui/settings` | `burnwarden-ui-settings` | Settings' pages: General, Updates and About |
| `ui/updates` | `burnwarden-ui-updates` | The update banner and Settings › Updates |
| `ui/workspace` | `burnwarden-ui-workspace` | The window shell: header, the bars that make the window taller, theme, on top |
| `ui/shared` | `burnwarden-ui-shared` | Translations, formats, theme, small controls |
| `tools/sign` | `burnwarden-sign` | Release signing |
| `tools/asset-name` | `burnwarden-asset-name` | Release file names for CI |
| `tools/ui-tests` | `burnwarden-ui-tests` | Rendered UI tests and the README screenshots |
| `tools/test-forge` | `burnwarden-test-forge` | A local stand-in for GitHub and GitLab |

Other folders: `assets/icon` (the icon's SVG source and its renders), `assets/theme` (the light and dark palettes), `assets/branding` (Breren's logo), `assets/badges` and `assets/screenshots` (the README's images), `assets/flags` (the languages' flags), `assets/credits` (the libraries' licences About opens), `packaging/windows` (Inno Setup script, build and test scripts), `packaging/icon` (icon renderer), `packaging/credits` (licence text renderer), `packaging/ci.sh` (the checks CI runs), `.github/workflows/` (`ci.yml` on every pull request and when started by hand, `release.yml` on a tag, `desktop-real.yml` the real-input tests when started by hand).

---

## Build and test

```sh
bash packaging/ci.sh                        # run before every push: format, Clippy, cargo audit, licence texts, tests (GitHub runs it for pull requests)
cargo run                                   # the app (a build from source: it never updates itself)
cargo test --workspace                      # every unit and integration test
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p burnwarden-ui-tests --test rendered --test desktop_real --test installed -- -D warnings   # --all-targets skips test = false targets
cargo fmt --all                             # width 120, see rustfmt.toml
cargo audit                                 # known vulnerabilities fail; "unmaintained" notices are read at each release
```

The command line (`--help`, `--version`, `--minimized` and its errors) is in English only: it's for scripts and developers, while everything a user meets in the window, the tray and the start-up dialogs is translated (`ui/shared/src/i18n/texts.rs`, English, Spanish and Galician side by side; Galician is real Galician, never Spanish with tweaks). The installer takes Inno Setup's own English and Spanish, and Galician from `packaging/windows/languages/Galician.isl`, Inno Setup's user-contributed translation kept unchanged (Inno ships no Galician). The English is British (*organisation*, *cancelled*, *licence* for the noun); names keep their own spelling, so the label reads *Licence: PayBack License (PBL) v2.1*.

A debug build opens a terminal beside its window, for the log; a release build (what the releases ship) opens none (`windows_subsystem` in `crates/app/burnwarden/src/main.rs`).

`BURNWARDEN_HOME=<folder>` keeps the app's settings, logs and cache under that folder instead of your own (`CLAUDEMETER_HOME`, its name up to 0.3.1, is still read when it isn't set, so a portable copy kept apart that way stays apart after updating itself). `LOG_LEVEL=debug` logs more.

Debug builds also read these, so the updater and the UI can be tested end to end; release builds ignore them:

| Variable | Effect |
| --- | --- |
| `BURNWARDEN_RELEASE_TARGET=windows-x86_64` | act as a release build |
| `BURNWARDEN_UPDATE_SOURCES=<github-url>\|<gitlab-url>` | ask these instead of the forges; plain HTTP allowed |
| `BURNWARDEN_UPDATE_KEY=<public key>` | trust this key (minisign form or hex) instead of the built-in ones |
| `BURNWARDEN_UPDATE_DIR=<folder>` | download updates here |
| `BURNWARDEN_UPDATE_REPLACE=<file>` | an update replaces this file instead of the running program, and the restart is reported, not done |
| `BURNWARDEN_UI_TEST=1` | the rendered UI test driver: stand-in usage and a fixed clock, no automatic update checks, no tray icon, the logon entry left alone |
| `BURNWARDEN_UI_TEST_NOW=<RFC 3339 time>` | with the driver: fix the clock at this time instead of the fixture's (an invalid time is logged and ignored) |
| `BURNWARDEN_UI_TEST_REFUSE_AFTER=<count>` | with the driver: the stand-in answers this many usage reads, then refuses each later one as a service asking to slow down (a count that isn't a number is logged and ignored) |
| `BURNWARDEN_UI_TEST_SIGN_OUT_AFTER=<count>` | with the driver: the stand-in answers this many usage reads, then finds Claude Code signed out on each later one |
| `BURNWARDEN_UI_TEST_USED_UP=session\|weekly\|session-on-credits` | with the driver: the stand-in shows that limit at 100 %, for the countdown; the last also turns the extra-usage credits on |
| `BURNWARDEN_UI_TEST_MOTION=off` | with the driver: animations are off, as with Windows' *Animation effects* off (the driver otherwise plays them whatever this computer's setting) |
| `BURNWARDEN_UI_TEST_CHECKS=on` | with the driver: the automatic update checks run, for the test of the check at start |
| `BURNWARDEN_UI_TEST_PROMOTION=on` | with the driver: the stand-in's flags hold the holiday 2× notice (`crates/model/usage/tests/fixtures/flags.json`) |
| `BURNWARDEN_UPDATE_RECORD=<registry key>` | read and write this per-user key as the installed-app record instead of the installer's (the installed-copy tests' own installation) |
| `BURNWARDEN_UI_TEST_TRAY=1` | with the driver: show the real tray icon, for the real-input tests that click it |

The clean-code limits (functions 40 lines, 4 parameters, nesting, no boolean flag parameters, reasons on every `#[expect]`) are Clippy lints, set in `Cargo.toml` and `clippy.toml`.

---

## Rendered UI tests

The real app in its test-driver mode, showing the stand-in usage (`crates/model/usage/tests/fixtures/`, with a made-up account) at a fixed time shown in UTC, in a scratch folder under `%PUBLIC%\burnwarden-tests`, never under your profile. Its window is cloaked: it renders and takes clicks but never shows, takes the focus or appears in the taskbar. Clicks are posted to the window, never made with the real mouse; captures use `PrintWindow`. The updater cases reach only a local stand-in for GitHub and GitLab. Windows only.

```sh
cargo build -p burnwarden                                       # the tests refuse an app older than its source
cargo test -p burnwarden-ui-tests --test rendered               # every case
cargo test -p burnwarden-ui-tests --test rendered -- hidden     # only cases whose name contains "hidden"
```

A case that fails part-way with *the app binary is older than its source* means a source file was saved during the run, for example by another session working in the same folder: nothing is wrong with the case; build and run it again once the folder is quiet.

| Variable | Effect |
| --- | --- |
| `BURNWARDEN_SHOW_TEST_WINDOW=1` | show the window while the tests run |
| `BURNWARDEN_UPDATE_BASELINES=1` | rewrite the baselines instead of comparing |

What runs: every tab (Usage, Credits, Resets, Activity, and Settings' General, Updates and About) in light and dark at the default and the minimum size, and in Spanish and Galician (both also at the minimum size, where the longer words clip first), each checking the window's size, the language in use, the scheme's background, text contrast of at least 4.5:1, the header's controls and nothing past the right edge, plus a baseline in `crates/tools/ui-tests/baselines/`; the gauges' figures centred on their arcs and the gauges evenly spread, measured on the capture; the About pictures, and each playing its animation when clicked and coming back to rest as it was (every channel within 8), and neither moving with animations off; the pace forecast running out, in light English and dark Spanish (*Runs out in …*, at an earlier clock); a used-up session and week, with the countdown in the gauges' place; a problem's bar making the window taller by its own height and giving it back, with the size remembered unchanged; a lone refusal from a service asking to slow down passing without a warning, the footer saying when the next try comes, in light English and dark Spanish; clicking the header's tabs, gear and keep-on-top pin (green while on), Settings' arrow back and tabs, and Refresh; the language list in light, dark and the smallest window, each language picked from it, and Escape and a press elsewhere closing it; a usage promotion's line in the bottom line in gold, with the time it has left and the plan's boosted multiple (`BURNWARDEN_UI_TEST_PROMOTION=on`), in light English and dark Spanish at the smallest size; the free reset offered in a used-up session's countdown, its button seen but not clicked, since it opens claude.ai in the browser; hidden mode (the button, closing, clicking the X, the tray's events, `--minimized`, a second launch); and the updater (Settings before a check, the check at start with a last check a moment old, none with automatic checks off, the check for settings from a newer version made again a minute after it fails with them off (so this case takes over a minute), the offer, install and restart, skip, cancel and quit mid-download, quit during a hanging check, Stop skipping while a check runs, wrong signature, wrong checksum, the installer an update started stopping part-way). Every case also fails when its app logged an error it didn't expect, and when the app doesn't quit cleanly.

The driver shows version 0.0.0 and a fixed clock, so nothing in a capture changes by itself, and a comparison allows only a few dozen changed pixels: a changed word fails.

A failed comparison writes `<name>-actual.png` and `<name>-diff.png` under `target/ui-test-output/`. To approve an intended change, rerun with `BURNWARDEN_UPDATE_BASELINES=1` and open every rewritten baseline: only the intended part changed, no text is clipped or overlapping, nothing personal is on screen. Then regenerate the README screenshots from them: `BURNWARDEN_UPDATE_BASELINES=1 cargo test -p burnwarden-ui-tests --lib` (a test fails while they differ).

**Real input (opt-in).** What only the real mouse and keyboard can prove runs in its own binary, never by default: the system's title-bar drag and border resize (and that the window reopens there), a real click on the header's X closing it, the first click on a window without the focus, the gear's tooltip on hover, and the tray icon's left click and menu. It shows the window, moves the real pointer for about a minute (put back afterwards) and refuses to press anywhere but over the app's window, the taskbar or its hidden icons. Run it before every release, with nobody at the computer:

```sh
cargo build -p burnwarden && cargo test -p burnwarden-ui-tests --test desktop_real
```

When the computer is locked or nobody can leave it alone, run the same on GitHub instead: `gh workflow run desktop-real.yml --ref main --repo Ran-n/burnwarden` (Actions → *desktop-real*, about 5 minutes). The hosted Windows runner signs in to an active console session with a taskbar, so the real pointer and the tray work there; all six cases passed on it on 2026-12-20, the tray icon included. A locked screen can't run them: Windows gives no cursor position and takes no input there.

The tray case works wherever Windows puts the icon. A program at a new path can start on the taskbar and land among the hidden icons moments later, and Windows gives an icon there no place (`Shell_NotifyIconGetRect` fails, so the state's `tray_area` is null) until their flyout is open. The case then clicks the taskbar's *Show hidden icons* button, reads the place again before every press (the flyout closes when another window takes the focus), and closes the flyout when it ends. It fails as *unverified* where the icon is in neither place. The flyout's window names are Windows 10's; Windows 11's haven't been tried, so there the icon may have to be dragged onto the taskbar first.

**Installed copies (opt-in).** A real installation updating itself, in its own binary because it installs: it builds the installer test's own installer (`-TestIdentity`, so your installation is never touched) from the debug program, installs it into a scratch folder under `%PUBLIC%\burnwarden-tests`, points the program at a local forge and a test key, and uninstalls it at the end, pass or fail; every copy it starts reads an empty Claude Code folder (`CLAUDE_CONFIG_DIR`), never your sign-in, as does every copy `test-installer.ps1` starts. Three cases (D15): *Update and restart* on an installed copy downloads the setup (never the portable file), keeps it checked and would run it at the restart; an installed copy whose program an older updater swapped (record at another version, shortcuts spelled the old way) fetches its own setup at its first start, is closed and reopened in the tray by it, with the record, the shortcuts' spelling and the notes right and no second setup; and claudemeter's installed `claudemeter.exe`, swapped the same way, is taken over (D18). Needs Inno Setup 6; about a minute and a half. The `release` workflow runs it on its clean Windows runner. There, on 2026-12-24, the step hung for over 15 minutes and left no log. The runner itself was gone: Setup closed every program that had `burnwarden.exe` open, by force, and at times that was GitHub's own agent (`provjobd`). Repeated on both Windows runners, 4 of 29 runs lost theirs, each right after Setup's log named the agent among the programs to close. Setup now closes only BurnWarden's own copies (design decisions, D15), and 144 runs in a row passed and kept theirs. The test's own waits are also limited: output is waited for only 5 seconds past a program's end, the clean-up also stops a setup the app started, every case has 5 minutes (`tests/installed/watch.rs`) after which it names and stops what was running, each stage is printed as it starts, and the step has 20 minutes and sends the output to a file that a later step prints.

```sh
cargo build -p burnwarden && cargo test -p burnwarden-ui-tests --test installed
```

The driver (`crates/app/burnwarden/src/driver.rs`) exists only in debug builds started with `BURNWARDEN_UI_TEST=1`; it reads one JSON command per line, answers `@@{…}`, and refuses to report any state that names the person running the tests.

---

## App icon

`assets/icon/burnwarden.svg` is the source (why it looks as it does: design decisions, D18). After changing it, run `python packaging/icon/render.py` (needs Inkscape on PATH and Pillow) to redraw `burnwarden-256.png`, `burnwarden-512.png` and `burnwarden.ico`, then rerun the rendered UI tests (About shows the icon; its eye's pale white is the test's marker). The build embeds the `.ico` as icon resource 1 (`crates/app/burnwarden/build.rs`), which GPUI uses for the window and taskbar; the tray uses the 256 px PNG. The same resource gives the program its details in Explorer (version, *Breren* as company): `resources/windows/burnwarden.rc` is a template whose `@VERSION@`-style fields `build.rs` fills from the manifest, and the installer test checks them. It has no file header: the resource compiler reads `#` lines as directives.

`python packaging/credits/render.py` writes `assets/credits/licenses.txt` (the licence of every library in the Windows program), which About's **Third-party licences** writes to the data folder and opens in the text editor. Run it after `cargo update` or a new dependency; CI fails on a stale file (`--check`).

---

## Releases

BurnWarden supports Windows only, so each release has two programs, each with a `.b3` checksum and a `.minisig` signature, and, until 2027-06-15 (`update::BRIDGE_UNTIL`), the same two programs again under claudemeter's name, the app's name up to 0.3.1, each with its own `.b3` and `.minisig`: 12 files. Copies of claudemeter ask only for that name; see design decisions, D18. Dropping the bridge copies is the user's call: ask first.

| Runner | Target | Portable | Installer |
| --- | --- | --- | --- |
| `windows-2022` | `windows-x86_64` | `burnwarden-X.Y.Z-windows-x86_64-portable.exe` | `burnwarden-X.Y.Z-windows-x86_64-setup.exe` (Inno Setup 6, for all users unless told otherwise) |

The names come from one function (`update::asset_name`, and `update::bridge_asset_name` for the old names); CI gets them from `burnwarden-asset-name <target> portable|setup [--bridge]` and copies each program to its old name byte for byte. A release build is compiled with `BURNWARDEN_RELEASE_TARGET=windows-x86_64`.

**The installer, locally** (Inno Setup 6: `winget install JRSoftware.InnoSetup --version 6.7.1`, the version the release workflow uses; Inno Setup 7 changed calls the script makes):

```powershell
$env:BURNWARDEN_RELEASE_TARGET = 'windows-x86_64'; cargo build --release -p burnwarden
powershell -File packaging\windows\build-installer.ps1      # → dist\…-setup.exe
powershell -File packaging\windows\test-installer.ps1       # install, reinstall, over a running copy, the app's own update, uninstall; checks each
powershell -File packaging\windows\test-installer.ps1 -Previous <older setup.exe>   # also: upgrade that release in place
```

The test script installs into a scratch folder under `target/`, for the current user, and deletes nothing outside `target/`; your own start-at-logon entry is put back. With administrator rights, as on the release runner, it also installs with no choice made, which must be for all users, in Program Files, and uninstalls that. Without BurnWarden installed it tests the given installer, with the real installed-app record and shortcuts while it runs, and removes them. With BurnWarden installed (running or not), it builds its own copy of the installer from the same program (`build-installer.ps1 -TestIdentity`: another id, and the name *BurnWarden installer test* for the record and shortcuts) and tests that, so your installation is never touched; the running mark is per folder, so neither your copy nor the rendered tests' hold up its uninstall. It also starts the installed program on a scratch home (in the tray, with its window open, and with its window closed to the tray), to check that Setup closes a running copy cleanly in each, and that Uninstall refuses until it quits. It runs Setup the way the app's own update does (D15): with the copy running, Setup must wait until it ends, then install, delete the note, give the shortcuts their spelling back (the test renames them to lower case first) and reopen the app in the tray; with `/WAITQUIT=2` and a copy that stays open, Setup must stop, keep the note and leave the copy running. A copy open in another person's session is stood in for by its computer-wide mark: Setup and the uninstaller must stop. The all-users install must keep an update's note it is passed, and its uninstall must take what an administrator's run leaves beside the program. A failed run keeps Setup's logs in `target/installer-test-logs`. On 2026-12-21 one run failed with *setup exited with 5* (Setup cancelled during the install, which `/SUPPRESSMSGBOXES` answers on a file it couldn't replace) and wasn't seen again in three runs in a row; its cause is unknown, so read the kept logs if it comes back. On 2026-12-22 one run failed with *the uninstaller exited with 1*: killing the copy Setup had reopened answered *Access is denied*, so it kept running and held the uninstall up; the next run passed. A refused kill is now retried by id, and a copy that still runs fails the test at that step, naming its id. On 2026-12-23 the release workflow's installer step hung for 50 minutes until GitHub lost the runner, most likely for the reason found a day later in the installed-copies test: Setup closing the runner's own agent. A program that only has the installed one open while Setup runs must now still be running afterwards. Setup and the uninstaller are now each given 3 minutes (the test waits for the process itself, since `-Wait` also waits for every process it starts, such as a copy it reopens), and when one overruns, the test names what was still running; the step is capped at 20 minutes. A failed run can leave the test identity installed: remove its record (`HKCU\…\Uninstall\{6C1D3B5E-…}_is1`) and its two shortcuts before rerunning, as the test asks. With `-Previous <older setup>` it also installs that release, starts it with its window open, and checks that this one upgrades it in place; that step is skipped beside a real installation, since the older installer has the real identity. The takeover of claudemeter (D18) is also checked without an older installer: a stand-in, this program copied to `claudemeter.exe` in the install folder, runs while Setup closes and removes it; its shortcuts and logon entry are included only when nothing is really installed, since yours could share those names. The installed program is a release build; it reads an empty Claude Code folder (`CLAUDE_CONFIG_DIR`), so it runs signed out and never uses your sign-in.

**Steps:**

1. Run every test group (`cargo test --workspace`, the rendered tests, the real-input tests, the installed-copy tests and `test-installer.ps1`), update `CHANGELOG.md`, bump the version in `Cargo.toml`, commit, and push the tag `vX.Y.Z` to GitHub.
2. The `release` workflow checks the tag against `Cargo.toml` and that `CHANGELOG.md` has its section, builds, builds and tests the installer, writes and checks the `.b3` files with a pinned `b3sum`, attests the build provenance, and opens a **draft** release with the version's changelog section (it fails on a missing section or a file count other than 8: the two programs and their bridge copies, each with its `.b3`).
3. Download the draft's files; `b3sum --check` each `.b3` and `gh attestation verify <file> --repo Ran-n/burnwarden` each program (it prints nothing when its output isn't a terminal: go by the exit code, 0 is verified). Sign nothing that fails either check.

   Then look at the draft as a user would, before publishing it: install the setup, start the installed and the portable program from cold while capturing the screen many times a second, and check that no blank or default window shows first and that the icon is right on the program, the window's taskbar button and the tray, in light and dark. With the computer locked, a throwaway workflow on a trial branch can do it on GitHub's `windows-2022` runner, as was done for 0.5.0: `gh release download` sees a draft only with `contents: write`; `CopyFromScreen` captures the desktop; upload the captures as an artifact, then delete the branch. No one is signed in to Claude Code there, so the red *isn't signed in* bar is expected. The 0.5.0 look covered the light scheme only; the 0.6.0 look, done locally, covered only the portable program, started cold on a scratch home with no sign-in, in the dark scheme (no blank frame), since installing the setup here would have upgraded the maintainer's own copy.
4. From the tag's checkout, sign all four programs, the bridge copies included (not the `.b3` files), then check them. A bridge copy's signature states its own (old) name, which is what claudemeter's copies check:

   ```sh
   files=$(ls dist/*-X.Y.Z-* | grep -v -e '\.b3$' -e '\.minisig$')
   gpg --batch -q --pinentry-mode error -d ~/.release-keys/claudemeter-release-signing.key.gpg \
     | cargo run -q -p burnwarden-sign -- sign - $files
   cargo run -q -p burnwarden-sign -- verify $files
   ```

   The key files keep the app's old name: the keys didn't change with it, and must not (claudemeter's copies trust only them).

   Another maintainer keeping the key in KeePassXC pipes it instead: `keepassxc-cli show -s -a Password <db> "<entry>" | burnwarden-sign sign - …`. Sign from Bash, not Windows PowerShell 5.1 (it re-encodes piped text). The tool never overwrites a `.minisig`: remove it to sign again.
5. Upload the four `.minisig` files to the draft, attach the full set of 12 files to the GitLab release (GitLab must have everything: the updater asks it on every check), then publish the GitHub draft. The updater only sees published releases, and offers nothing without its `.minisig`.

**The elevated helper.** `burnwarden --replace-installed <download>` is what the app runs with administrator rights when its folder isn't writable. It takes nothing on trust: it replaces only its own program, and only with a download whose `.minisig` a built-in release key signed for a newer version of this build's portable file, or, for an all-users copy, starts that version's setup, checked the same way (design decisions, D15). It exits 0 (done, or the setup started), 1 (refused or failed) or 3 (swapped, but the all-users installed-app record wasn't updated; 2 stays the usage error), writing the reason to `burnwarden-update.reason` in the program's folder for 1 and 3; it writes nothing in the download's folder. An all-users copy's update always goes through it, whether or not its folder can be written; its setup's log is `burnwarden-update-setup.log`, beside the program. It isn't for people to run.

**Release keys.** The two public keys are built into the app (`crates/model/update/src/signature/keys.rs`, signing key first) and published in the README, which a test compares. The signing key's secret lives only GPG-encrypted in `~/.release-keys/` and in the maintainer's password manager; the backup key's secret only in the password manager. Neither ever goes in the repo, CI or a forge. If the signing key is lost or stolen: sign the next release with the backup key, and in that release replace the built-in keys with the backup key and a new one; ship it at once.
