; SPDX-License-Identifier: Apache-2.0
; CapStudio InnoSetup Installer Script (Windows x64 / ARM64)

#define MyAppName "CapStudio"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "CapStudio Contributors"
#define MyAppExeName "capstudio_app.exe"

[Setup]
AppId={{8E92D94D-6A7B-4C0E-9C1B-2E5A9F4D1A10}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\..\..\..\LICENSE
PrivilegesRequired=lowest
OutputBaseFilename=CapStudio-{#MyAppVersion}-Windows-Setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible arm64
ArchitecturesInstallIn64BitMode=x64compatible arm64
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\build\windows\x64\runner\Release\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\.capstudio"; ValueType: string; ValueName: ""; ValueData: "CapStudio.Project"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\CapStudio.Project"; ValueType: string; ValueName: ""; ValueData: "CapStudio Project"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\CapStudio.Project\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
