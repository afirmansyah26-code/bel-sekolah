; Script Inno Setup 6/7 untuk Bel Sekolah (Windows 10/11 64-bit)
; Cara kompilasi lokal:
;   "C:\Program Files\Inno Setup 7\ISCC.exe" installer\BelSekolah.iss
; Override versi / direktori (mis. dari GitHub Actions):
;   ISCC.exe /DMyAppVersion=0.1.2 installer\BelSekolah.iss

#define MyAppName "Bel Sekolah"
#ifndef MyAppVersion
  #define MyAppVersion "0.1.2"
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
; PENTING: AppId jangan pernah diubah agar instalasi versi baru otomatis
; melakukan in-place upgrade atas instalasi sebelumnya tanpa membuat duplikat.
AppId={{8D6D47A2-4C84-4C9C-9F3B-44B7D8C71E01}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} v{#MyAppVersion}
AppPublisher={#MyAppPublisher}
VersionInfoVersion={#MyAppVersion}.0
VersionInfoProductVersion={#MyAppVersion}.0
VersionInfoProductName={#MyAppName}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=Installer {#MyAppName} v{#MyAppVersion}
DefaultDirName={localappdata}\BelSekolah
DefaultGroupName={#MyAppName}
UsePreviousAppDir=yes
UsePreviousGroup=yes
UsePreviousTasks=yes
DirExistsWarning=no
PrivilegesRequired=lowest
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
CloseApplicationsFilter=*.exe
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

[Code]
function GetInstalledVersion: String;
var
  RegPath: String;
  Ver: String;
begin
  Result := '';
  RegPath := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{8D6D47A2-4C84-4C9C-9F3B-44B7D8C71E01}_is1';
  if RegQueryStringValue(HKCU, RegPath, 'DisplayVersion', Ver) and (Ver <> '') then
    Result := Ver
  else if RegQueryStringValue(HKLM, RegPath, 'DisplayVersion', Ver) and (Ver <> '') then
    Result := Ver;
end;

procedure StopRunningBelSekolah;
var
  ResultCode: Integer;
begin
  // Bel Sekolah mengecil ke System Tray saat menerima WM_CLOSE,
  // sehingga perlu dihentikan paksa agar upgrade/uninstall tidak terkunci.
  if Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, ResultCode) then
  begin
    if ResultCode = 0 then
      Sleep(600);
  end;
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo,
  MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
var
  PrevVer: String;
  S: String;
begin
  S := '';
  PrevVer := GetInstalledVersion;
  if PrevVer <> '' then
  begin
    S := S + 'Mode Pembaruan (Upgrade):' + NewLine +
         Space + 'Versi terpasang sebelumnya : v' + PrevVer + NewLine +
         Space + 'Akan diperbarui ke         : v{#MyAppVersion}' + NewLine +
         Space + 'Jadwal bel, file audio, tema, jadwal sholat, dan PIN Anda tetap aman (tidak ditimpa).' + NewLine + NewLine;
  end
  else if FileExists(ExpandConstant('{app}\{#MyAppExeName}')) then
  begin
    S := S + 'Mode Pembaruan (Upgrade):' + NewLine +
         Space + 'Instalasi Bel Sekolah sebelumnya terdeteksi di folder tujuan.' + NewLine +
         Space + 'Aplikasi akan diperbarui ke v{#MyAppVersion} tanpa menimpa data jadwal & suara Anda.' + NewLine + NewLine;
  end;

  if MemoDirInfo <> '' then S := S + MemoDirInfo + NewLine + NewLine;
  if MemoGroupInfo <> '' then S := S + MemoGroupInfo + NewLine + NewLine;
  if MemoTasksInfo <> '' then S := S + MemoTasksInfo + NewLine + NewLine;
  Result := S;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  // Hentikan instance lama tepat saat tombol Install diklik (sebelum halaman Preparing)
  // agar Restart Manager tidak tertahan oleh aplikasi yang berada di System Tray.
  if CurPageID = wpReady then
    StopRunningBelSekolah;
  Result := True;
end;

procedure BackupUserDataBeforeUpgrade;
var
  DataDir: String;
  BackupDir: String;
  Stamp: String;
begin
  DataDir := ExpandConstant('{app}\data');
  if not DirExists(DataDir) then
    Exit;

  Stamp := GetDateTimeString('yyyymmdd-hhnnss', '-', '-');
  BackupDir := DataDir + '\backups';
  ForceDirectories(BackupDir);

  if FileExists(DataDir + '\schedule.json') then
    FileCopy(DataDir + '\schedule.json', BackupDir + '\schedule.before-upgrade-' + Stamp + '.json', False);
  if FileExists(DataDir + '\prayer_config.json') then
    FileCopy(DataDir + '\prayer_config.json', BackupDir + '\prayer_config.before-upgrade-' + Stamp + '.json', False);
  if FileExists(DataDir + '\special_dates.json') then
    FileCopy(DataDir + '\special_dates.json', BackupDir + '\special_dates.before-upgrade-' + Stamp + '.json', False);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  // Tetap hentikan instance lama untuk mode instalasi silent (/SILENT /VERYSILENT),
  // lalu buat backup otomatis jadwal sebelum upgrade berjalan.
  StopRunningBelSekolah;
  BackupUserDataBeforeUpgrade;
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopRunningBelSekolah;
  Result := True;
end;
