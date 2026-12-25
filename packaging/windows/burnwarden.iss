; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/09 17:10:31.784538
;+ Revised: 	2026/12/25 03:13:33.148200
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
; this name, a colon and the install folder (folder_mutex_name there), here and in every session (Global\).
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
; Setup closes a running copy itself (CloseOwnCopies below). Inno's own way would close every program that has
; one of our files open at that moment, by force: an antivirus or a backup reading it, or GitHub's own agent, which
; cost the release its runner.
CloseApplications=no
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
; set aside until the next restart, a staged copy or write test from an interrupted update, and what an
; administrator's run leaves here, never in the user's folders: the setup it started, that setup's log
; and temporary folder, and why a run stopped (crates/model/update/src/install: setup.rs, reason.rs).
Type: files; Name: "{app}\burnwarden.exe.old"
Type: files; Name: "{app}\burnwarden.exe.new"
Type: files; Name: "{app}\burnwarden.exe.probe"
Type: files; Name: "{app}\burnwarden-update-setup*"
Type: files; Name: "{app}\burnwarden-update.reason"
Type: filesandordirs; Name: "{app}\burnwarden-update-temp"

; Uninstalling removes only what was installed, and this copy's start-at-logon entry (see [Code]):
; settings and logs stay in the user's data folder.

[CustomMessages]
english.StillRunning=BurnWarden is running. Quit it from its tray icon (Quit), then click OK to go on, or Cancel to stop.
spanish.StillRunning=BurnWarden está en marcha. Ciérralo desde su icono de la bandeja (Salir) y pulsa Aceptar para seguir, o Cancelar para parar.
galician.StillRunning=BurnWarden está en marcha. Péchao desde a súa icona da bandexa (Saír) e preme Aceptar para seguir, ou Cancelar para parar.
english.Elsewhere=BurnWarden is running in another person's session on this computer. Quit it there from its tray icon (Quit), then try again.
spanish.Elsewhere=BurnWarden está en marcha en la sesión de otra persona en este ordenador. Ciérralo allí desde su icono de la bandeja (Salir) y vuelve a intentarlo.
galician.Elsewhere=BurnWarden está en marcha na sesión doutra persoa neste ordenador. Péchao alí desde a súa icona da bandexa (Saír) e volve tentalo.
english.CloseFirst=BurnWarden is running. Setup will close it and go on.
spanish.CloseFirst=BurnWarden está en marcha. El instalador lo cerrará y seguirá.
galician.CloseFirst=BurnWarden está en marcha. O instalador pecharao e seguirá.
english.NotClosed=BurnWarden is still running, so nothing was changed. Quit it from its tray icon (Quit), then try again.
spanish.NotClosed=BurnWarden sigue en marcha, así que no se ha cambiado nada. Ciérralo desde su icono de la bandeja (Salir) y vuelve a intentarlo.
galician.NotClosed=BurnWarden segue en marcha, así que non se cambiou nada. Péchao desde a súa icona da bandexa (Saír) e volve tentalo.

[Code]
type
  // RM_UNIQUE_PROCESS: an id alone could have passed to another program.
  TOwnCopy = record
    Id: DWORD;
    Started: TFileTime;
  end;

const
  PROCESS_QUERY_LIMITED_INFORMATION = $1000;
  RmForceShutdown = 1;

function OpenProcess(Access: DWORD; Inherit: BOOL; Id: DWORD): THandle;
  external 'OpenProcess@kernel32.dll stdcall setuponly';
function GetProcessTimes(Process: THandle; var Started, Ended, Kernel, User: TFileTime): BOOL;
  external 'GetProcessTimes@kernel32.dll stdcall setuponly';
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall setuponly';
function GetCurrentProcessId(): DWORD;
  external 'GetCurrentProcessId@kernel32.dll stdcall setuponly';
function ProcessIdToSessionId(Id: DWORD; var Session: DWORD): BOOL;
  external 'ProcessIdToSessionId@kernel32.dll stdcall setuponly';
function RmStartSession(var Session: DWORD; Flags: DWORD; Key: String): DWORD;
  external 'RmStartSession@rstrtmgr.dll stdcall setuponly';
function RmRegisterResources(Session: DWORD; FileCount: DWORD; Files: DWORD; ProcessCount: DWORD;
  var Process: TOwnCopy; ServiceCount: DWORD; Services: DWORD): DWORD;
  external 'RmRegisterResources@rstrtmgr.dll stdcall setuponly';
function RmShutdown(Session: DWORD; Flags: DWORD; Status: DWORD): DWORD;
  external 'RmShutdown@rstrtmgr.dll stdcall setuponly';
function RmEndSession(Session: DWORD): DWORD;
  external 'RmEndSession@rstrtmgr.dll stdcall setuponly';

function SetEnvironmentVariable(Name, Value: String): Boolean;
  external 'SetEnvironmentVariableW@kernel32.dll stdcall setuponly';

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

// A copy in the folder being installed to, or uninstalled from, that runs in this session.
function RunningHere(): Boolean;
begin
  Result := CheckForMutexes(RunningName(ExpandConstant('{app}')));
end;

// The same in any session of this computer: an all-users copy may be open in another person's.
function RunningAnywhere(): Boolean;
begin
  Result := RunningHere() or CheckForMutexes('Global\' + RunningName(ExpandConstant('{app}')));
end;

// Whether the only copy running is in another person's session, where Setup can't close it. One that is just
// ending here can lose its two marks a moment apart, so it is looked at again for up to 2 seconds.
function RunningOnlyElsewhere(): Boolean;
var
  Tries: Integer;
begin
  Tries := 0;
  repeat
    Result := RunningAnywhere() and not RunningHere();
    if Result then
      Sleep(250);
    Tries := Tries + 1;
  until not Result or (Tries = 8);
end;

// The copies running from the folder being installed to, this program's or claudemeter's: their ids, in Here those of
// this session and in Elsewhere how many others there are. Another account's are only seen by an administrator.
procedure FindOwnCopies(var Here: TArrayOfInteger; var Elsewhere: Integer);
var
  Locator, Service, Found, Item: Variant;
  Index: Integer;
  Session, Own: DWORD;
  Path: String;
begin
  SetArrayLength(Here, 0);
  Elsewhere := 0;
  try
    if not ProcessIdToSessionId(GetCurrentProcessId(), Own) then
      RaiseException('this session is unknown');
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Service := Locator.ConnectServer('.', 'root\CIMV2');
    Found := Service.ExecQuery('SELECT ProcessId, SessionId, ExecutablePath FROM Win32_Process ' +
      'WHERE Name = ''burnwarden.exe'' OR Name = ''{#LegacyName}.exe''');
    for Index := 0 to Found.Count - 1 do
    begin
      Item := Found.ItemIndex(Index);
      if VarIsNull(Item.ExecutablePath) then
        Continue;
      Path := Item.ExecutablePath;
      if CompareText(ExtractFileDir(Path), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) <> 0 then
        Continue;
      Session := Item.SessionId;
      if Session <> Own then
        Elsewhere := Elsewhere + 1
      else
      begin
        SetArrayLength(Here, GetArrayLength(Here) + 1);
        Here[GetArrayLength(Here) - 1] := Item.ProcessId;
      end;
    end;
  except
    // The running mark still says whether a copy is left.
    Log('The running copies could not be listed: ' + GetExceptionMessage);
  end;
end;

// When the program with this id started; False once it has ended.
function StartOf(Id: Integer; var OwnCopy: TOwnCopy): Boolean;
var
  Process: THandle;
  Ended, Kernel, User: TFileTime;
begin
  Result := False;
  Process := OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, Id);
  if Process = 0 then
    Exit;
  OwnCopy.Id := Id;
  Result := GetProcessTimes(Process, OwnCopy.Started, Ended, Kernel, User);
  CloseHandle(Process);
end;

// Asks those copies to quit, as when Windows shuts down, and ends one that doesn't (forced, since a window hidden in
// the tray may not answer). Restart Manager does it, given only these programs and none of our files.
procedure CloseCopies(const Ids: TArrayOfInteger);
var
  Session, Code: DWORD;
  Index: Integer;
  OwnCopy: TOwnCopy;
begin
  // The key is written there: 32 characters and the end.
  Code := RmStartSession(Session, 0, StringOfChar(' ', 33));
  if Code <> 0 then
  begin
    Log('The running copy could not be closed: ' + SysErrorMessage(Code));
    Exit;
  end;
  for Index := 0 to GetArrayLength(Ids) - 1 do
    if StartOf(Ids[Index], OwnCopy) then
    begin
      Log('Closing the running copy, process ' + IntToStr(Ids[Index]));
      Code := RmRegisterResources(Session, 0, 0, 1, OwnCopy, 0, 0);
      if Code <> 0 then
        Log('It could not be named to Restart Manager: ' + SysErrorMessage(Code));
    end;
  Code := RmShutdown(Session, RmForceShutdown, 0);
  if Code <> 0 then
    Log('Restart Manager: ' + SysErrorMessage(Code));
  RmEndSession(Session);
end;

// Closes the copies running from this folder. Returns why Setup can't go on, or nothing.
function CloseOwnCopies(): String;
var
  Here: TArrayOfInteger;
  Elsewhere, Tries: Integer;
begin
  Result := '';
  FindOwnCopies(Here, Elsewhere);
  if Elsewhere > 0 then
  begin
    Result := CustomMessage('Elsewhere');
    Exit;
  end;
  if GetArrayLength(Here) > 0 then
  begin
    if not WizardSilent() and (MsgBox(CustomMessage('CloseFirst'), mbConfirmation, MB_OKCANCEL) = IDCANCEL) then
    begin
      Result := CustomMessage('NotClosed');
      Exit;
    end;
    CloseCopies(Here);
  end;
  // One that has let its mark go may still be ending; its file can be replaced only then.
  for Tries := 1 to 40 do
  begin
    if GetArrayLength(Here) > 0 then
      FindOwnCopies(Here, Elsewhere);
    if (GetArrayLength(Here) = 0) and not RunningAnywhere() then
      Exit;
    Sleep(250);
  end;
  Result := CustomMessage('NotClosed');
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
// fails or is cancelled leaves the old program working. Setup closes it first (CloseOwnCopies).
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
// when Setup finishes, /REOPEN=window|tray starts the app again when Setup ends, finished or not (without
// it the app stays closed: the setup runs as another person than the one whose desktop this is).
function SwitchValue(const Name: String): String;
begin
  Result := ExpandConstant('{param:' + Name + '|}');
end;

// Setup closes a running copy itself (CloseOwnCopies), but one that is closing to update is
// waited for, so it ends on its own and keeps its last settings. A copy in another person's session stops
// Setup before anything changes.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Seconds, Waited: Integer;
begin
  Result := '';
  Seconds := StrToIntDef(SwitchValue('WAITQUIT'), 0);
  Waited := 0;
  while (Waited < Seconds * 4) and RunningAnywhere() do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  if RunningOnlyElsewhere() then
    Result := CustomMessage('Elsewhere')
  else if (Seconds > 0) and RunningAnywhere() then
    Result := 'The running copy did not close within ' + IntToStr(Seconds) + ' seconds.'
  else
    Result := CloseOwnCopies();
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Note: String;
begin
  if CurStep = ssDone then
  begin
    Note := SwitchValue('PENDING');
    // An administrator's setup deletes nothing in the user's folder, which any program of theirs could have made a
    // link by now. 0.8.0 names a note there all the same: the app then deletes it at its next start, and
    // sees from the installed-app record that the update finished.
    if (Note <> '') and IsAdminInstallMode then
    begin
      Log('The update''s note is left to the app: ' + Note);
      Exit;
    end;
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

// The user's own folder for temporary files, given back to the app before it is opened again: an administrator's
// run has Setup unpack in the program's folder (launch.rs in crates/platform/desktop), which the app can't write.
procedure GiveBackTemp(const Name: String);
var
  Own: String;
begin
  Own := GetEnv('BURNWARDEN_USER_' + Name);
  if (Own <> '') and not SetEnvironmentVariable(Name, Own) then
    Log('The app keeps Setup''s folder for temporary files.');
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
  if (Reopen = '') or CheckForMutexes(RunningName(SwitchValue('DIR'))) then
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
    Arguments := '"' + ProgramPath + '"';
    ProgramPath := ExpandConstant('{win}\explorer.exe');
  end;
  GiveBackTemp('TMP');
  GiveBackTemp('TEMP');
  if not Exec(ProgramPath, Arguments, '', SW_SHOWNORMAL, ewNoWait, Code) then
    Log('The app could not be reopened: ' + SysErrorMessage(Code));
end;

// Uninstall can't remove a running program, and only Setup closes one (CloseOwnCopies): ask the user
// to quit first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
var
  Message: String;
begin
  Result := True;
  while RunningAnywhere() do
  begin
    if RunningHere() then
      Message := CustomMessage('StillRunning')
    else
      Message := CustomMessage('Elsewhere');
    if SuppressibleMsgBox(Message, mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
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
