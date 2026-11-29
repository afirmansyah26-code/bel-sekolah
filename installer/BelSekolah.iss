; Script Inno Setup 6/7 untuk Bel Sekolah (Windows 10/11 64-bit)
; Cara kompilasi lokal:
;   "C:\Program Files\Inno Setup 7\ISCC.exe" installer\BelSekolah.iss
; Override versi / direktori (mis. dari GitHub Actions):
;   ISCC.exe /DMyAppVersion=0.1.0 installer\BelSekolah.iss

#define MyAppName "Bel Sekolah"
#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif
#ifndef MySourceDir
  #define MySourceDir "..\dist\BelSekolah"
#endif
#ifndef MyOutputDir
  #define MyOutputDir "..\dist"
#endif
#define MyAppPublisher "Bel Sekolah"
#define MyAppExeName "bel-sekolah.exe"

[Setup]
AppId={{8D6D47A2-4C84-4C9C-9F3B-44B7D8C71E01}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\BelSekolah
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#MyOutputDir}
OutputBaseFilename=BelSekolah-Setup-{#MyAppVersion}-win64
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Buat shortcut di Desktop"; GroupDescription: "Shortcut tambahan:"
Name: "autostart"; Description: "Jalankan Bel Sekolah otomatis saat Windows menyala"; GroupDescription: "Opsi startup:"

[Files]
Source: "{#MySourceDir}\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MySourceDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#MySourceDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist
; Jangan timpa jadwal/pengaturan/suara yang sudah diedit sekolah saat upgrade:
Source: "{#MySourceDir}\data\schedule.json"; DestDir: "{app}\data"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "{#MySourceDir}\data\theme.json"; DestDir: "{app}\data"; Flags: onlyifdoesntexist uninsneveruninstall skipifsourcedoesntexist
Source: "{#MySourceDir}\data\templates\*"; DestDir: "{app}\data\templates"; Flags: onlyifdoesntexist uninsneveruninstall recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "{#MySourceDir}\data\sounds\*"; DestDir: "{app}\data\sounds"; Flags: onlyifdoesntexist uninsneveruninstall recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "BelSekolah"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Description: "Jalankan {#MyAppName}"; Flags: nowait postinstall skipifsilent
