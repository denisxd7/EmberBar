; Inno Setup script for the EmberBar installer.
; Built by package.ps1:  ISCC /DAppVersion=1.0.0 packaging\emberbar.iss
; Installs per user. The fast file indexer service is a
; checkbox, on by default; it asks for one admin prompt.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
; Windows wants plain numbers in the file's own version details.
#ifndef FileVersion
  #define FileVersion "0.0.0.0"
#endif
#ifndef BinDir
  #define BinDir "..\target\release"
#endif

[Setup]
AppId={{A3D9B6E4-52C7-4F18-9B0E-7E61C84D2F35}
AppName=EmberBar
AppVersion={#AppVersion}
AppVerName=EmberBar {#AppVersion}
AppPublisher=denisxd7
AppPublisherURL=https://github.com/denisxd7/EmberBar
AppSupportURL=https://github.com/denisxd7/EmberBar
AppUpdatesURL=https://github.com/denisxd7/EmberBar/releases
VersionInfoVersion={#FileVersion}
VersionInfoDescription=EmberBar Setup
VersionInfoProductName=EmberBar
PrivilegesRequired=lowest
DefaultDirName={userpf}\EmberBar
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile=..\LICENSE
SetupIconFile=emberbar.ico
UninstallDisplayIcon={app}\emberbar.exe
UninstallDisplayName=EmberBar
WizardStyle=modern
Compression=lzma2/ultra64
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=EmberBar-{#AppVersion}-x64-setup

[Tasks]
Name: "indexer"; Description: "Install the fast file search service (asks for admin). Without it, EmberBar indexes your files itself."

Name: "oldapp"; Description: "Remove Heimdall, which EmberBar replaces. Your settings and shortcuts are kept."; Check: ReplacesHeimdall

[Files]
Source: "{#BinDir}\emberbar.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\emberbar-indexer.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\EmberBar"; Filename: "{app}\emberbar.exe"

[Registry]
; EmberBar manages this value itself from start_with_windows; set it here so the
; first sign-in after install starts it, and remove it on uninstall.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "EmberBar"; ValueData: """{app}\emberbar.exe"" --background"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\emberbar.exe"; Parameters: "{code:StartParams}"; Description: "Start EmberBar (the default key to open it is Alt+Space)"; Flags: nowait postinstall

[Code]
// EmberBar passes /UPDATE when it installs a new version of itself.
function IsUpdate: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/UPDATE') = 0 then
      Result := True;
end;

// After an update EmberBar comes back in the background, as it was.
function StartParams(Param: String): String;
begin
  if IsUpdate then
    Result := '--background'
  else
    Result := '';
end;

// Heimdall, the app EmberBar grew out of, when it's installed: its uninstaller.
function HeimdallUninstaller: String;
begin
  Result := '';
  RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F0C1E52-8B7A-4C3D-9E21-4D8A5B7C2F10}_is1', 'UninstallString', Result);
  Result := RemoveQuotes(Result);
  if (Result <> '') and not FileExists(Result) then
    Result := '';
end;

function ReplacesHeimdall: Boolean;
begin
  Result := not IsUpdate and (HeimdallUninstaller <> '');
end;

procedure StopEmberBar;
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM emberbar.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

function IndexerInstalled: Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{sys}\sc.exe'), 'query EmberBarIndexer', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopEmberBar;
  Result := '';
end;

// The indexer service needs admin. Ask from here rather than [Run], so saying
// no to the prompt doesn't show an error: EmberBar then indexes by itself.
procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  // Both want the same hotkey. Its settings folder is left alone, and
  // EmberBar copies from it when it first starts.
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('oldapp') then
  begin
    WizardForm.StatusLabel.Caption := 'Removing Heimdall...';
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM heimdall.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Exec(HeimdallUninstaller, '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end;
  // An update leaves an installed service alone rather than surprise the
  // user with an admin prompt; EmberBar offers to update it instead.
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('indexer') and not (IsUpdate and IndexerInstalled) then
  begin
    WizardForm.StatusLabel.Caption := 'Installing the file indexer service...';
    ShellExec('runas', ExpandConstant('{app}\emberbar-indexer.exe'), 'install', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Code: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    StopEmberBar;
    // The "Start up faster" task, if it was turned on.
    Exec(ExpandConstant('{sys}\schtasks.exe'), ExpandConstant('/Delete /TN "EmberBar {username}" /F'), '', SW_HIDE, ewWaitUntilTerminated, Code);
    if IndexerInstalled then
      ShellExec('runas', ExpandConstant('{app}\emberbar-indexer.exe'), 'uninstall', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end;
end;
