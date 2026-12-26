; Rusty Settings - Inno Setup installer script.
; Build (Windows, Inno Setup 6): ISCC.exe installer\RustySettings.iss
; Expects the release exe at ..\target\release\rusty-settings-v4.exe
; (CI copies/renames it to RustySettings.exe next to this script's
;  staging folder first - see .github/workflows/release.yml).
; Unsigned installer: SmartScreen shows "unknown publisher" until a
; code-signing certificate is added. Documented in README.

#define MyAppName "Rusty Settings"
#define MyAppVersion "4.2.0"
#define MyAppPublisher "Anuj Sunil Jamdar"
#define MyAppURL "https://github.com/Anuj-j96/rusty-settings"
#define MyAppExeName "RustySettings.exe"

[Setup]
AppId={{8F3A2C41-6B7D-4E9A-9C1F-2D5E7A0B4C60}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=RustySettings-Setup
SetupIconFile=..\assets\rusty-settings.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\dist\stage\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
