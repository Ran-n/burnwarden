<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.580906
+ Revised: 	2026/12/27 20:21:33.453760
-->

# BurnWarden user guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md)

This guide explains what BurnWarden shows, every setting, and what to do when something goes
wrong. New here? Start with [Getting started](../README.md#getting-started) in the README.

[Before you start](#before-you-start) · [The usage tabs](#the-usage-tabs) · [The tray](#the-tray) · [Settings](#settings) · [Updates](#updates) · [Troubleshooting](#troubleshooting) · [Help](#help)

---

## Before you start

The installer puts BurnWarden in `C:\Program Files\BurnWarden` for everyone on the computer, so
installing it, and each update, asks for administrator permission. Choosing **Install for me only**
in the installer's first question puts it in `%LOCALAPPDATA%\Programs\BurnWarden` instead, and then
neither asks. A copy already installed keeps the way it was installed. The portable program installs
nothing and runs from wherever you put it.

BurnWarden reads your usage with Claude Code's sign-in, so Claude Code must be installed and
signed in on the same Windows account. It reads the file Claude Code keeps at
`%USERPROFILE%\.claude\.credentials.json` (or in `%CLAUDE_CONFIG_DIR%` when that is set). It
never changes that file and never renews the sign-in itself; Claude Code does that whenever you
use it. It also reads which Claude Code version you run (from `.claude.json` in `%CLAUDE_CONFIG_DIR%`
when that is set, otherwise `%USERPROFILE%\.claude.json`),
because it asks for your usage under Claude Code's name.

---

## The usage tabs

The window is wide and low. The tabs along the top are **Usage**, **Credits**, **Resets** and
**Activity**. On the right, the pin keeps the window above other windows. It's on from the start and green while
on; click it to turn it off or on again (it's the same setting as in Settings › General). The gear
opens Settings.

**Usage** shows:

- **Account:** in one line, your plan first, its name in green and its usage multiple in gold
  (for example *Max 5×*; during a usage promotion the multiple includes it, so *Max 5×* under 2×
  usage reads *Max 10×*), then your name, your e-mail and your organisation (left out when it is
  only the default one named after you).
- **A gauge per limit, side by side and evenly spread, all drawn the same:** the share used inside the
  arc, *used* between its ends, then the limit's name and how long until it resets. A limit not
  started yet says *Starts when used*.
  - **Session:** the rolling five-hour limit.
  - **Week:** the weekly limit across every model.
  - ***Model* week:** a model's own weekly limit (for example *Fable week*), when your plan has one.
  - Any other limit the service reports, by the service's own name.
- ***Runs out in 3 h 3 min***, under a gauge: at the speed you've used it so far in its window, that
  limit will run out before it resets. A window is judged once a tenth of it has gone by (30 minutes
  of a session, about 17 hours of a week).

**When the session or the week is used up**, the whole tab becomes a countdown, running to the
second, to when you can go on. It says which limit it is and when you're back; with both used up,
it counts to the later one. With extra-usage credits on, it says how much of them is used, since
Claude goes on with those. The other limits stay under it in small print, faded when they start
anew before the countdown ends: with the week used up, what the session stands at doesn't matter.
A model's own week used up keeps the gauges, since the other models still work.

**Credits** shows, side by side:

- **Extra-usage credits:** how much of your monthly credit cap is spent, and whether credits are on.
  When they are on, they pay for use past your plan's limits.
- **API credits:** the API (Console) organisation linked to your account, its prepaid credit
  balance, and when it was linked. A monthly credit shows in the balance once it has arrived; the
  amount and date of the next one are only on claude.ai.

**Resets** shows:

- **Limit resets:** resets your plan has granted (for example for a new model's launch). Each one
  wipes some limits once, when you use it; BurnWarden shows how many are left and the date to use
  them by, and marks used ones *Used*.
- **Use on claude.ai**, beside the title, when one can be used now. It opens claude.ai's usage page
  in your browser, where you use the reset. BurnWarden can't use one itself: no request Anthropic's
  service accepts for it with Claude Code's sign-in is known, so BurnWarden only reads. The figures here follow at the next refresh.

When a limit is used up and a reset can be used, the **Usage** tab's countdown says so too:
**Free reset available: *name*** with the same **Use on claude.ai** button.

**Activity** shows **This week by where you used Claude:** each surface's share of the weekly
limit (Claude Code, chats, …). Turning it off in **Settings › General** hides the tab too.

Under every usage tab, **Updated *time*** and **Refresh now** say when the figures came in and ask
again now. While Anthropic runs a usage promotion, such as 2× usage over the holidays, a gold line
between them says so and counts down to its end to the second, for example *2× usage · 12d 4h 30m
33s left* (*Uso 2× · 12d 4h 30m 33s* in Spanish and Galician). When the notice gives no end BurnWarden can read,
the line is Anthropic's own words instead (English only). BurnWarden checks for one at start, then every three hours while none is
on; while one is on, about once a day and an hour after the end its notice names, then every half
hour while the notice outlives its end (every twelve hours when the notice names no end it can
read, or stays on more than a day past it). A tab with
nothing to show says so.

The gauges are green and turn amber from 75 % and red from 90 % (or sooner when the service flags a limit); the credits bar follows the same colours.
When a refresh fails, the last figures stay, with their time in the bottom line, and a red bar at the top says why.
The window grows by the bar's height while it shows and shrinks back after, so nothing is covered;
the size you gave it is the one remembered.

---

## The tray

While BurnWarden runs, its icon, a flame with an eye in a dark circle, sits in the tray. Hover it for *Session … · Week …*;
click it to open the window. Its menu has **Open BurnWarden**, **Refresh now** and **Quit**.
The header is also the window's title bar: drag its empty stretch (between the tabs and the icons)
to move the window. Its icons at the right are the pin (keep the window above other windows; green while on, and on by default), Settings, hide to the tray, and the **X**, which
closes the window (it stays running in the tray when **Settings › General** says so). There is no
minimise or maximise button: double-click the header's empty stretch to maximise or restore, and
minimise from the taskbar button. **Alt+F4** closes from the keyboard.

---

## Settings

On Settings the header shows Settings' own tabs, **General**, **Updates** and **About**, with an
arrow at the left back to the usage tab you came from, remembered after a restart too (the gear
goes back too). In About the
licence's name opens its text on GitHub, and **Third-party licences** opens those of the libraries
BurnWarden is built from in your text editor, without a connection. Click BurnWarden's icon there and its flame flickers
while the eye blinks twice, closing to rehydrate itself; click Breren's logo and it forms: the
huts settle, then the walls trace in from the inside out. Neither plays when Windows' *Animation
effects* are off (Settings › Accessibility › Visual effects; read when BurnWarden starts).

| Setting | What it does |
|---|---|
| **Refresh every (minutes)** | 5 (default), 15, 30 or 60 minutes between automatic refreshes |
| **Keep the window above other windows** | The window stays on top of other windows; on by default, and the same as the header's pin |
| **Show where the week's usage went** | Shows or hides the weekly breakdown |
| **Theme** | System, Light or Dark |
| **Language** | The flag and name of the language in use; press it for the list: Galego, English or Español. Until you pick one, BurnWarden uses Windows' language (English when it isn't one of these) |
| **Keep running in the tray when I close the window** | Closing the window hides it instead of quitting |
| **Start at logon (in the tray)** | Starts BurnWarden hidden in the tray when you log on to Windows |
| **Check for updates automatically** | On by default. Looks for a new version two seconds after every start (also when it starts in the tray), then every hour while BurnWarden is open; 15 minutes later when a check fails or the new version isn't ready for download yet. When the computer wakes from sleep, a check that came due meanwhile runs right away |

Everything you change, including the window's place and size, is remembered.

---

## Updates

BurnWarden looks for a new version on GitHub and GitLab. When one is out, a bar at the top offers
**Update and restart**, **Skip this version** and ×. It downloads the update, checks its
signature and checksum, replaces itself and restarts. An installed copy downloads the new
installer instead and runs it without a window as it closes: the program, the Start menu and
desktop shortcuts, the uninstaller and the entry in Windows' list of apps are all renewed, and
BurnWarden comes back as it was (in the tray if it was there) a few seconds later. A copy
installed for all users asks for administrator permission while it is still open: after a no it
stays open at the version you have and the bar says so; after a yes it closes, and always comes back
with its window open. When the permission came from another account's password, open BurnWarden
yourself once the installer is done. While BurnWarden is also open in another person's session on
the computer, the installer waits a minute for it to close and then stops. If that
installer stops part-way, BurnWarden comes back at the old version and the bar says so, with the
installer's log. An installed copy that BurnWarden 0.5.0 or older updated in-app finishes the job
once, at the first start of the new version: it closes and reopens by itself. If BurnWarden sits in a folder you can't
write to (for example a copy someone put in `C:\Program Files`), Windows asks for an
administrator's permission once for that update; saying no leaves the old version in place (where
Windows is set to approve administrators without asking, no prompt shows; the log says
*replacing the program with administrator rights*). The old copy, renamed
`burnwarden.exe.old`, is deleted as soon as the old version has closed; after an update that
needed an administrator's permission it stays beside the program until Windows next restarts,
then Windows deletes it. If
BurnWarden finds settings saved by a newer version of itself, it looks for an update at once, even
with automatic checks off, and if that fails, again after 1, 2, 4… minutes until it gets an answer.
**Settings › Updates** shows the version,
the last check and **Check now**. A copy built from source doesn't update itself.

BurnWarden was called claudemeter up to 0.3.1. A copy of claudemeter updates itself to BurnWarden
like any other update; at its first start BurnWarden moves your settings and logs from the
`Breren\claudemeter` folders to `Breren\burnwarden`, and keeps starting at logon if you had that
on. An installed copy stays in its folder (`Programs\claudemeter`); at its first start as
BurnWarden it runs BurnWarden's installer by itself, which takes it over in place: the program
becomes `burnwarden.exe`, and the shortcuts and the uninstaller take the new name and logo.

---

## Troubleshooting

| What you see | What to do |
|---|---|
| *Claude Code isn't signed in on this computer* | Install Claude Code, run `claude` and sign in, then press **Refresh now** |
| *BurnWarden couldn't read Claude Code's sign-in file* | The file exists but can't be read or makes no sense: run `claude` and sign in again |
| *Claude Code's sign-in has expired* | Open Claude Code and send a message; it renews its sign-in and BurnWarden picks it up on its next refresh |
| *Claude Code's sign-in isn't allowed to read usage* | The sign-in lacks that permission (a token made for running Claude Code elsewhere doesn't have it): run `/login` in Claude Code |
| *The usage service asked to slow down* | Nothing: BurnWarden waits longer before the next try, and **Refresh now** stays greyed out until then (from the tray it opens the window). A single refusal passes quietly (the bottom line just adds when the next try is); the message shows only when refusals come in a row. Choose a longer interval if it shows often |
| *The usage service couldn't be reached* | Check your internet connection; BurnWarden tries again within 5 minutes |
| *…answered in a way this version doesn't understand* | Anthropic changed the service. Check **Settings › Updates** for a new version |
| *Couldn't save the settings* | The settings folder isn't writable; check `%APPDATA%\Breren\burnwarden\config` |
| *BurnWarden couldn't save your last changes to the settings* (a dialog, after it closed) | The same, found on the way out: the last changes are lost; make them again after starting BurnWarden. On a quit that installs an update it isn't shown, so the installer isn't kept waiting; the log says it |
| *Couldn't open the third-party licences* | Your user folder is full or read-only, or Windows has no program for `.txt` files; the file is `%APPDATA%\Breren\burnwarden\data\third-party-licences.txt` |
| *The settings file was damaged* | It made no sense, or was far larger (over 1 MiB) than a settings file. The defaults are in use; the old file is kept beside it as `settings.json.damaged-<date>-<time>` |
| *The settings file couldn't be read* | Another program (often a backup or antivirus tool) held it at start. BurnWarden leaves it alone and saves nothing until it restarts: quit and start it again |
| *BurnWarden is already running, but didn't answer* | Quit the running copy from its tray icon, or end it in Task Manager, then start it again |
| *BurnWarden couldn't open its log file* | Your user folder may be full or read-only; BurnWarden works, but keeps no log until that's fixed |
| More than one of the messages above | They show one at a time: dismiss one and the next shows |
| *BurnWarden couldn't start* (a dialog) | The log in `%APPDATA%\Breren\burnwarden\data\logs` says why; attach it to a report |
| *administrator permission wasn't given* (in the bar) | Nothing was installed and BurnWarden stays open. Choose **Update and restart** again when you want the new version |
| *BurnWarden is running in another person's session* (the installer or the uninstaller) | Somebody else signed in to this computer has it open: quit it there from its tray icon, then try again |
| *BurnWarden's update wasn't installed* (a dialog, after it closed) | The installer didn't start. BurnWarden opens again at the version you have; choose **Update and restart** again when you want the new one |
| The uninstaller says BurnWarden is running | Quit it from its tray icon (**Quit**), then click OK |
| The window doesn't open when you start it again | It is already running: look for its icon in the tray (it may be in the hidden icons) |

**Collecting a log for a report:** quit BurnWarden, then start it from PowerShell with
`$env:LOG_LEVEL='debug'; & "$env:ProgramFiles\BurnWarden\burnwarden.exe"` (a copy installed only
for you: `$env:LOCALAPPDATA\Programs` in place of `$env:ProgramFiles`; a portable copy: its own path; an install upgraded from claudemeter: the `Programs\claudemeter` folder), reproduce the problem, and attach the newest file from
`%APPDATA%\Breren\burnwarden\data\logs` (one file a day; the last 14 are kept). The log never
holds your sign-in token, your name or your e-mail address; of the service's answers it keeps
only the status, the reason code and the names of the fields, never their values.

---

## Help

Report a problem as described in [Reporting Bugs](../CONTRIBUTING.md#reporting-bugs), on
[GitHub](https://github.com/Ran-n/burnwarden/issues) or [GitLab](https://gitlab.com/Ran-n/burnwarden/-/issues).
