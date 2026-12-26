; Inno Setup script. Build with installer\build-installer.cmd, which passes the version.
#ifndef AppVersion
  #error Build with installer\build-installer.cmd
#endif

[Setup]
; Identifies the app across versions, so an update replaces the earlier one. Never change it.
AppId={{6E0D2A4B-3C1F-4B8E-9A57-D1243F7C9B12}
AppName=DM12 Editor
AppVersion={#AppVersion}
AppPublisher=Emmanuel Mayor
; For the current user by default, without asking for administrator rights.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\DM12 Editor
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\assets\icon\icon.ico
UninstallDisplayIcon={app}\DM12 Editor.exe
CloseApplications=yes
OutputDir=..\dist
OutputBaseFilename=DM12-Editor-{#AppVersion}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\release\dm12-browser.exe"; DestDir: "{app}"; DestName: "DM12 Editor.exe"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\assets\fonts\*-OFL.txt"; DestDir: "{app}\font-licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\DM12 Editor"; Filename: "{app}\DM12 Editor.exe"
Name: "{autodesktop}\DM12 Editor"; Filename: "{app}\DM12 Editor.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\DM12 Editor.exe"; Description: "{cm:LaunchProgram,DM12 Editor}"; Flags: nowait postinstall skipifsilent
; An update started from the app runs silently and opens the new version when done.
Filename: "{app}\DM12 Editor.exe"; Flags: nowait; Check: FromTheApp

; Nothing removes %APPDATA%\DM12 Editor: presets, banks and settings outlive the program.

[Code]
function FromTheApp: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:relaunch|0}') = '1');
end;
