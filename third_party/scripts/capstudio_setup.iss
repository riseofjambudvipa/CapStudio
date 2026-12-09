; Copyright (c) 2026 CapStudio Contributors
; Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
; See LICENSE in the repository root for details.

#ifndef MyAppVersion
#define MyAppVersion "1.1.0"
#endif

[Setup]
AppName=CapStudio
AppVersion={#MyAppVersion}
AppPublisher=CapStudio Contributors
AppPublisherURL=https://github.com/riseofjambudvipa/CapStudio
AppSupportURL=https://github.com/riseofjambudvipa/CapStudio/issues
AppUpdatesURL=https://github.com/riseofjambudvipa/CapStudio/releases
AppComments=100% Offline AI Caption Studio & Video Subtitle Editor
AppContact=riseofjambudvipa@gmail.com
AppId={{8F3A1C2E-7D4B-4E9F-A2C1-B5D6E8F0A3C7}
DefaultDirName={autopf}\CapStudio
DefaultGroupName=CapStudio
OutputDir=.
OutputBaseFilename=CapStudio-Windows-x64-Setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
WizardResizable=yes
WizardSizePercent=115,115

; --- CapStudio Visual Branding & Identity ---
SetupIconFile=..\..\windows\runner\resources\app_icon.ico
WizardImageFile=installer_assets\wizard_large.bmp
WizardSmallImageFile=installer_assets\wizard_small.bmp
DisableProgramGroupPage=yes
DisableWelcomePage=no
LicenseFile=..\..\LICENSE

; Install for current user only by default — no UAC prompt required
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline
UninstallDisplayIcon={app}\CapStudio.exe,0
UninstallDisplayName=CapStudio — Offline AI Caption Studio
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany=CapStudio Contributors
VersionInfoDescription=CapStudio Setup
VersionInfoCopyright=Copyright (C) 2026 CapStudio Contributors (GPL-3.0-only)
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0

; Modern installer behavior & safety
ChangesAssociations=yes
CloseApplications=yes
RestartApplications=no
AppMutex=CapStudioAppMutex

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"

[Files]
Source: "..\..\build\windows\x64\runner\Release\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\CapStudio"; Filename: "{app}\CapStudio.exe"; WorkingDir: "{app}"; IconFilename: "{app}\CapStudio.exe"
Name: "{autodesktop}\CapStudio"; Filename: "{app}\CapStudio.exe"; WorkingDir: "{app}"; Tasks: desktopicon; IconFilename: "{app}\CapStudio.exe"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "associate_capstudio"; Description: "Associate CapStudio Project files (.capstudio)"; GroupDescription: "File Associations:"; Flags: checkedonce
Name: "associate_cappreset"; Description: "Associate CapStudio Style Preset files (.cappreset)"; GroupDescription: "File Associations:"; Flags: checkedonce
Name: "contextmenu_video"; Description: "Add 'Edit Captions in CapStudio' to video context menu"; GroupDescription: "System Integration:"

[Registry]
; Register App Paths for Windows Run dialog (Win+R -> 'capstudio') and command line
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\CapStudio.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\CapStudio.exe"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\CapStudio.exe"; ValueType: string; ValueName: "Path"; ValueData: "{app}"; Flags: uninsdeletekey

; File Association: .capstudio (CapStudio Project Bundle)
Root: HKA; Subkey: "Software\Classes\.capstudio"; ValueType: string; ValueName: ""; ValueData: "CapStudio.Project"; Flags: uninsdeletevalue; Tasks: associate_capstudio
Root: HKA; Subkey: "Software\Classes\.capstudio\OpenWithProgids"; ValueType: string; ValueName: "CapStudio.Project"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_capstudio
Root: HKA; Subkey: "Software\Classes\CapStudio.Project"; ValueType: string; ValueName: ""; ValueData: "CapStudio Project"; Flags: uninsdeletekey; Tasks: associate_capstudio
Root: HKA; Subkey: "Software\Classes\CapStudio.Project\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\CapStudio.exe,0"; Flags: uninsdeletekey; Tasks: associate_capstudio
Root: HKA; Subkey: "Software\Classes\CapStudio.Project\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\CapStudio.exe"" ""%1"""; Flags: uninsdeletekey; Tasks: associate_capstudio

; File Association: .cappreset (CapStudio Style Preset)
Root: HKA; Subkey: "Software\Classes\.cappreset"; ValueType: string; ValueName: ""; ValueData: "CapStudio.Preset"; Flags: uninsdeletevalue; Tasks: associate_cappreset
Root: HKA; Subkey: "Software\Classes\.cappreset\OpenWithProgids"; ValueType: string; ValueName: "CapStudio.Preset"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate_cappreset
Root: HKA; Subkey: "Software\Classes\CapStudio.Preset"; ValueType: string; ValueName: ""; ValueData: "CapStudio Style Preset"; Flags: uninsdeletekey; Tasks: associate_cappreset
Root: HKA; Subkey: "Software\Classes\CapStudio.Preset\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\CapStudio.exe,0"; Flags: uninsdeletekey; Tasks: associate_cappreset
Root: HKA; Subkey: "Software\Classes\CapStudio.Preset\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\CapStudio.exe"" ""%1"""; Flags: uninsdeletekey; Tasks: associate_cappreset

; Custom URL Protocol: capstudio://
Root: HKA; Subkey: "Software\Classes\capstudio"; ValueType: string; ValueName: ""; ValueData: "URL:CapStudio Protocol"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\capstudio"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\capstudio\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\CapStudio.exe,0"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\capstudio\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\CapStudio.exe"" ""%1"""; Flags: uninsdeletekey

; Windows Explorer Context Menu for Video files
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\video\shell\CapStudio"; ValueType: string; ValueName: ""; ValueData: "Edit Captions with CapStudio"; Flags: uninsdeletekey; Tasks: contextmenu_video
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\video\shell\CapStudio"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\CapStudio.exe,0"; Flags: uninsdeletekey; Tasks: contextmenu_video
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\video\shell\CapStudio\command"; ValueType: string; ValueName: ""; ValueData: """{app}\CapStudio.exe"" ""%1"""; Flags: uninsdeletekey; Tasks: contextmenu_video

[Run]
Filename: "{app}\CapStudio.exe"; Description: "{cm:LaunchProgram,CapStudio}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Clean up CapStudio support directories if empty
Type: dirifempty; Name: "{userappdata}\CapStudio\logs"
Type: dirifempty; Name: "{userappdata}\CapStudio"
Type: dirifempty; Name: "{localappdata}\CapStudio"
