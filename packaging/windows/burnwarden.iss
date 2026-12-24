; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/09 17:10:31.784538
;+ Revised: 	2026/12/24 18:54:03.295346
; ------------------------------------------------------------------------------

; BurnWarden installer: for all users, into Program Files with administrator rights. The dialog, or
; /CURRENTUSER, installs for this user alone instead, into %LOCALAPPDATA%\Programs. An update keeps
; the mode and the folder the copy has. Built by build-installer.ps1, which passes /DAppVersion,
; /DSourceExe and /DOutputDir.

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\burnwarden.exe
#endif
; Windows' file version takes only numbers: X.Y.Z without a pre-release suffix.
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif
; The identity: the real one by default. The installer test builds a copy of its own
; (/DAppGuid, /DAppDisplayName) to install beside a real installation without touching it.
; AppGuid must equal APP_ID in crates/model/update/src/registration.rs.
#ifndef AppGuid
  #define AppGuid "EFEE1958-81B0-4EFF-A902-A4AD91C02B5E"
#endif
#ifndef AppDisplayName
  #define AppDisplayName "BurnWarden"
#endif
; Must equal RUNNING_MUTEX in crates/platform/desktop/src/running_mark.rs; the mutex checked is
; this name, a colon and the install folder (folder_mutex_name there).
#define RunningMutex "claudemeter-running"
; The app's name up to 0.3.1: an install of it is upgraded in place (same AppId), and what it
; left under its own name goes once the install has finished (see [Code]). Must equal LEGACY_APP in
; crates/model/update/src/target.rs.
#define LegacyName "claudemeter"
; Must equal RUN_KEY in crates/platform/desktop/src/autostart/windows.rs.
#define RunKey "Software\Microsoft\Windows\CurrentVersion\Run"
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
; Never change: a newer installer upgrades in place, and the app updates this record
; (crates/model/update/src/registration.rs checks the two agree).
AppId={{{#AppGuid}}
AppName={#AppDisplayName}
; Held while Setup runs: a copy starting meanwhile leaves the update's note to it
; (crates/platform/desktop/src/setup_mark.rs spells the same name).
SetupMutex=burnwarden-setup-running
AppVersion={#AppVersion}
; The plain name: "BurnWarden version X" would go stale after an in-app update.
AppVerName={#AppDisplayName}
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/burnwarden
AppSupportURL=https://github.com/Ran-n/burnwarden/issues
AppUpdatesURL=https://github.com/Ran-n/burnwarden/releases
; {autopf} is Program Files for an all-users install and %LOCALAPPDATA%\Programs for a per-user one. The
; display name, so the installer test's own identity gets a folder of its own there.
DefaultDirName={autopf}\{#AppDisplayName}
DisableProgramGroupPage=yes
DisableDirPage=auto
; For all users, and the dialog says so first. "dialog" has to stay: without it Setup ignores
; UsePreviousPrivileges, which keeps an existing install in its own mode and folder. A per-user copy
; updating itself would then become a second, all-users one.
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename=burnwarden-{#AppVersion}-windows-x86_64-setup
SetupIconFile=..\..\assets\icon\burnwarden.ico
UninstallDisplayIcon={app}\burnwarden.exe
UninstallDisplayName={#AppDisplayName}
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Setup closes a running copy itself (Restart Manager, forced: the copy's window is often hidden in
; the tray, and a hidden window isn't asked).
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
; Not among the translations Inno Setup ships: its user-contributed one, kept here unchanged.
Name: "galician"; MessagesFile: "languages\Galician.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The same binary as the portable download, under the plain name.
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "burnwarden.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppDisplayName}"; Filename: "{app}\burnwarden.exe"
Name: "{autodesktop}\{#AppDisplayName}"; Filename: "{app}\burnwarden.exe"; Tasks: desktopicon

[Run]
; runasoriginaluser: an all-users install runs with administrator rights, and the app must not inherit them.
Filename: "{app}\burnwarden.exe"; Description: "{cm:LaunchProgram,BurnWarden}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallDelete]
; What an update leaves beside the program (crates/platform/desktop/src/swap.rs): the old program
; set aside until the next restart, a staged copy or write test from an interrupted update, and the
; setup an administrator's run started from here (crates/model/update/src/install/helper/launching.rs).
Type: files; Name: "{app}\burnwarden.exe.old"
Type: files; Name: "{app}\burnwarden.exe.new"
Type: files; Name: "{app}\burnwarden.exe.probe"
Type: files; Name: "{app}\burnwarden-update-setup-*.exe"

; Uninstalling removes only what was installed, and this copy's start-at-logon entry (see [Code]):
; settings and logs stay in the user's data folder.

[CustomMessages]
english.StillRunning=BurnWarden is running. Quit it from its tray icon (Quit), then click OK to go on, or Cancel to stop.
spanish.StillRunning=BurnWarden está en marcha. Ciérralo desde su icono de la bandeja (Salir) y pulsa Aceptar para seguir, o Cancelar para parar.
galician.StillRunning=BurnWarden está en marcha. Péchao desde a súa icona da bandexa (Saír) e preme Aceptar para seguir, ou Cancelar para parar.

[Code]
// The running mark of a copy in this folder, as the app names it (folder_mutex_name in
// crates/platform/desktop/src/running_mark.rs): a copy running anywhere else doesn't count.
function RunningName(const Folder: String): String;
begin
  Result := Lowercase(Folder);
  StringChangeEx(Result, '\', '/', True);
  // CheckForMutexes takes a comma-separated list.
  StringChangeEx(Result, ',', ';', True);
  while (Length(Result) > 0) and (Result[Length(Result)] = '/') do
    Delete(Result, Length(Result), 1);
  Result := '{#RunningMutex}:' + Result;
end;

// The mark of a copy in the folder being installed to, or uninstalled from.
function FolderMutexName(): String;
begin
  Result := RunningName(ExpandConstant('{app}'));
end;

// claudemeter's program in this folder, running or not, is closed like this one's: Restart Manager
// only looks at the files Setup replaces, and the old program is deleted, not replaced.
procedure RegisterExtraCloseApplicationsResources;
begin
  RegisterExtraCloseApplicationsResource(False, ExpandConstant('{app}\{#LegacyName}.exe'));
end;

// Whether a shortcut starts claudemeter's program in this folder (another copy's stays).
function StartsLegacyProgram(const Shortcut: String): Boolean;
var
  Shell, Link: Variant;
begin
  Result := False;
  if not FileExists(Shortcut) then
    Exit;
  try
    Shell := CreateOleObject('WScript.Shell');
    Link := Shell.CreateShortcut(Shortcut);
    Result := CompareText(Link.TargetPath, ExpandConstant('{app}\{#LegacyName}.exe')) = 0;
  except
    Log('A shortcut could not be read: ' + Shortcut);
  end;
end;

procedure RemoveLegacyShortcut(const Shortcut: String);
begin
  if StartsLegacyProgram(Shortcut) and not DeleteFile(Shortcut) then
    Log('claudemeter''s shortcut could not be removed: ' + Shortcut);
end;

// claudemeter's start-at-logon entry for this folder becomes this program's, so the app still
// starts at logon before it first runs; another copy's entry of that name stays.
procedure MoveLegacyLogonEntry;
var
  Command: String;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, '{#RunKey}', '{#LegacyName}', Command) then
    Exit;
  if Pos(Lowercase(ExpandConstant('{app}\{#LegacyName}.exe')), Lowercase(Command)) = 0 then
    Exit;
  if not RegWriteStringValue(HKEY_CURRENT_USER, '{#RunKey}', 'burnwarden',
    '"' + ExpandConstant('{app}\burnwarden.exe') + '" --minimized') then
    Log('The start-at-logon entry could not be written.')
  else if not RegDeleteValue(HKEY_CURRENT_USER, '{#RunKey}', '{#LegacyName}') then
    Log('claudemeter''s start-at-logon entry could not be removed.');
end;

// Over an install of claudemeter (0.3.1 or older, or a copy that updated itself from one): its
// program and what an update left beside it, once this program is in place, so a setup that
// fails or is cancelled leaves the old program working. Setup closes it first
// (RegisterExtraCloseApplicationsResources).
procedure RemoveLegacyFile(const Ending: String);
var
  Path: String;
begin
  Path := ExpandConstant('{app}\{#LegacyName}.exe') + Ending;
  if FileExists(Path) and not DeleteFile(Path) then
    Log('claudemeter''s file could not be removed: ' + Path);
end;

procedure RemoveLegacyFiles;
begin
  RemoveLegacyFile('');
  RemoveLegacyFile('.old');
  RemoveLegacyFile('.new');
  RemoveLegacyFile('.probe');
end;

// A shortcut of this name whose spelling differs only in case (the name was written Burnwarden
// up to 0.5.0) keeps its old spelling when Setup writes over it: Windows sees one file.
procedure MatchShortcutName(const Folder: String);
var
  Found: TFindRec;
  OldName: String;
begin
  if not FindFirst(AddBackslash(Folder) + '{#AppDisplayName}.lnk', Found) then
    Exit;
  OldName := Found.Name;
  FindClose(Found);
  // Pascal Script compares strings with case.
  if (OldName <> '{#AppDisplayName}.lnk') and
    not RenameFile(AddBackslash(Folder) + OldName, AddBackslash(Folder) + '{#AppDisplayName}.lnk') then
    Log('A shortcut''s name could not be corrected: ' + OldName);
end;

// The app's own update runs Setup with these (crates/model/update/src/install/setup.rs):
// /WAITQUIT=<seconds> waits for the closing copy to end, /PENDING=<note> names the note to delete
// when Setup finishes, /REOPEN=window|tray starts the app again when Setup ends, finished or not.
function SwitchValue(const Name: String): String;
begin
  Result := ExpandConstant('{param:' + Name + '|}');
end;

// Setup closes a running copy itself (CloseApplications), but one that is closing to update is
// waited for, so it ends on its own and keeps its last settings.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Seconds, Waited: Integer;
begin
  Result := '';
  Seconds := StrToIntDef(SwitchValue('WAITQUIT'), 0);
  Waited := 0;
  while (Waited < Seconds * 4) and CheckForMutexes(FolderMutexName()) do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  if (Seconds > 0) and CheckForMutexes(FolderMutexName()) then
    Result := 'The running copy did not close within ' + IntToStr(Seconds) + ' seconds.';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Note: String;
begin
  if CurStep = ssDone then
  begin
    Note := SwitchValue('PENDING');
    if (Note <> '') and FileExists(Note) and not DeleteFile(Note) then
      Log('The update''s note could not be deleted: ' + Note);
    Exit;
  end;
  if CurStep <> ssPostInstall then
    Exit;
  RemoveLegacyFiles;
  RemoveLegacyShortcut(ExpandConstant('{autoprograms}\{#LegacyName}.lnk'));
  RemoveLegacyShortcut(ExpandConstant('{autodesktop}\{#LegacyName}.lnk'));
  MatchShortcutName(ExpandConstant('{autoprograms}'));
  MatchShortcutName(ExpandConstant('{autodesktop}'));
  MoveLegacyLogonEntry;
end;

// After the app's own update, finished or not, the app comes back from the folder it was in (/DIR,
// which the update always passes): one user's copy as it was, in the tray when it was there. An
// all-users setup runs elevated and the app must not, so Explorer opens it, with the user's own
// rights. Explorer passes no arguments on, so that copy comes back with its window open; one still
// running (Setup gave up on it) is left alone, as opening it again would bring its window up.
procedure DeinitializeSetup();
var
  Reopen, ProgramPath, Arguments: String;
  Code: Integer;
begin
  Reopen := SwitchValue('REOPEN');
  if Reopen = '' then
    Exit;
  ProgramPath := AddBackslash(SwitchValue('DIR')) + 'burnwarden.exe';
  // A takeover of an old-name copy that stopped before its files were in place: the old program
  // is still there, so it comes back instead.
  if not FileExists(ProgramPath) then
    ProgramPath := AddBackslash(SwitchValue('DIR')) + '{#LegacyName}.exe';
  if not FileExists(ProgramPath) then
  begin
    Log('The app could not be reopened: ' + ProgramPath + ' is missing.');
    Exit;
  end;
  Arguments := '';
  if Reopen = 'tray' then
    Arguments := '--minimized';
  if IsAdminInstallMode then
  begin
    if CheckForMutexes(RunningName(SwitchValue('DIR'))) then
      Exit;
    Arguments := '"' + ProgramPath + '"';
    ProgramPath := ExpandConstant('{win}\explorer.exe');
  end;
  if not Exec(ProgramPath, Arguments, '', SW_SHOWNORMAL, ewNoWait, Code) then
    Log('The app could not be reopened: ' + SysErrorMessage(Code));
end;

// Uninstall can't remove a running program, and Restart Manager only helps Setup: ask the user
// to quit first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
begin
  Result := True;
  while CheckForMutexes(FolderMutexName()) do
  begin
    if SuppressibleMsgBox(CustomMessage('StillRunning'), mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
  end;
end;

// The app's start-at-logon entry shares its name with a portable copy's: it is removed only when
// it starts this installed program.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command: String;
begin
  if CurUninstallStep <> usUninstall then
    Exit;
  if RegQueryStringValue(HKEY_CURRENT_USER, '{#RunKey}', 'burnwarden', Command)
    and (Pos(Lowercase(ExpandConstant('{app}\burnwarden.exe')), Lowercase(Command)) > 0) then
  begin
    if not RegDeleteValue(HKEY_CURRENT_USER, '{#RunKey}', 'burnwarden') then
      Log('The start-at-logon entry could not be removed.');
  end;
  // A copy that updated itself from claudemeter keeps that name for its entry.
  if RegQueryStringValue(HKEY_CURRENT_USER, '{#RunKey}', '{#LegacyName}', Command)
    and (Pos(Lowercase(ExpandConstant('{app}\{#LegacyName}.exe')), Lowercase(Command)) > 0) then
  begin
    if not RegDeleteValue(HKEY_CURRENT_USER, '{#RunKey}', '{#LegacyName}') then
      Log('claudemeter''s start-at-logon entry could not be removed.');
  end;
end;
