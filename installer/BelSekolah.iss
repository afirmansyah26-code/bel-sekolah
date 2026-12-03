; Script Inno Setup 6/7 untuk Bel Sekolah (Windows 10/11 64-bit)
; Cara kompilasi lokal:
;   "C:\Program Files\Inno Setup 7\ISCC.exe" installer\BelSekolah.iss
; Override versi / direktori (mis. dari GitHub Actions):
;   ISCC.exe /DMyAppVersion=0.1.3 installer\BelSekolah.iss

#define MyAppName "Bel Sekolah"
#ifndef MyAppVersion
  #define MyAppVersion "0.1.3"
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
PrivilegesRequiredOverridesAllowed=commandline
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
const
  UNINSTALL_SUBKEY = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{8D6D47A2-4C84-4C9C-9F3B-44B7D8C71E01}_is1';
  RUN_SUBKEY = 'Software\Microsoft\Windows\CurrentVersion\Run';

function HasCommandLineSwitch(const SwitchName: String): Boolean;
var
  I: Integer;
  Arg, Target: String;
begin
  Result := False;
  Target := Uppercase(SwitchName);
  for I := 1 to ParamCount do
  begin
    Arg := Uppercase(Trim(ParamStr(I)));
    if (Arg = Target) or (Pos(Target + '=', Arg) = 1) then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

function BuildPassthroughParams: String;
var
  I: Integer;
  Arg, UpperArg: String;
begin
  Result := '';
  for I := 1 to ParamCount do
  begin
    Arg := ParamStr(I);
    UpperArg := Uppercase(Trim(Arg));
    if (UpperArg = '/ALLUSERS') or (UpperArg = '/CURRENTUSER') then
      Continue;
    if Pos(' ', Arg) > 0 then
      Arg := AddQuotes(Arg);
    if Result <> '' then
      Result := Result + ' ';
    Result := Result + Arg;
  end;
end;

function NormalizeExistingDir(const Dir: String): String;
var
  CleanDir: String;
begin
  Result := '';
  CleanDir := Trim(Dir);
  if CleanDir = '' then
    Exit;
  CleanDir := RemoveQuotes(CleanDir);
  CleanDir := RemoveBackslashUnlessRoot(Trim(CleanDir));
  if (CleanDir <> '') and DirExists(CleanDir) and FileExists(AddBackslash(CleanDir) + '{#MyAppExeName}') then
    Result := CleanDir;
end;

function ExtractExeDirFromCommand(const Cmd: String): String;
var
  S: String;
  QEnd, ExePos: Integer;
begin
  Result := '';
  S := Trim(Cmd);
  if S = '' then
    Exit;

  if S[1] = '"' then
  begin
    Delete(S, 1, 1);
    QEnd := Pos('"', S);
    if QEnd > 0 then
      S := Copy(S, 1, QEnd - 1);
  end
  else
  begin
    ExePos := Pos('.exe', Lowercase(S));
    if ExePos > 0 then
      S := Copy(S, 1, ExePos + 3);
  end;

  Result := NormalizeExistingDir(ExtractFileDir(S));
end;

function ReadInstallDirFromUninstall(const RootKey: Integer): String;
var
  PathVal: String;
begin
  Result := '';
  if RegQueryStringValue(RootKey, UNINSTALL_SUBKEY, 'Inno Setup: App Path', PathVal) then
  begin
    Result := NormalizeExistingDir(PathVal);
    if Result <> '' then
      Exit;
  end;
  if RegQueryStringValue(RootKey, UNINSTALL_SUBKEY, 'InstallLocation', PathVal) then
    Result := NormalizeExistingDir(PathVal);
end;

function HasUninstallEntry(const RootKey: Integer): Boolean;
begin
  Result := RegKeyExists(RootKey, UNINSTALL_SUBKEY);
end;

function DetectPreviousInstallDir(var SourceKind: String): String;
var
  CmdVal: String;
begin
  SourceKind := '';

  // 1. Cek instalasi Inno Setup sebelumnya di HKCU dan HKLM (64-bit lalu 32-bit).
  Result := ReadInstallDirFromUninstall(HKCU);
  if Result <> '' then begin SourceKind := 'hkcu-inno'; Exit; end;

  Result := ReadInstallDirFromUninstall(HKLM);
  if Result <> '' then begin SourceKind := 'hklm-inno'; Exit; end;

  Result := ReadInstallDirFromUninstall(HKCU32);
  if Result <> '' then begin SourceKind := 'hkcu-inno'; Exit; end;

  Result := ReadInstallDirFromUninstall(HKLM32);
  if Result <> '' then begin SourceKind := 'hklm-inno'; Exit; end;

  // 2. Cek instalasi dari skrip portable (Pasang-BelSekolah.ps1) lewat entri Auto-start Run.
  if RegQueryStringValue(HKCU, RUN_SUBKEY, 'BelSekolah', CmdVal) then
  begin
    Result := ExtractExeDirFromCommand(CmdVal);
    if Result <> '' then begin SourceKind := 'portable-run'; Exit; end;
  end;

  if RegQueryStringValue(HKLM, RUN_SUBKEY, 'BelSekolah', CmdVal) then
  begin
    Result := ExtractExeDirFromCommand(CmdVal);
    if Result <> '' then begin SourceKind := 'portable-run'; Exit; end;
  end;

  // 3. Fallback ke lokasi bawaan instalasi portable atau Program Files.
  Result := NormalizeExistingDir(ExpandConstant('{localappdata}\BelSekolah'));
  if Result <> '' then begin SourceKind := 'portable-local'; Exit; end;

  Result := NormalizeExistingDir(ExpandConstant('{commonpf}\Bel Sekolah'));
  if Result <> '' then begin SourceKind := 'portable-pf'; Exit; end;

  Result := NormalizeExistingDir(ExpandConstant('{commonpf}\BelSekolah'));
  if Result <> '' then begin SourceKind := 'portable-pf'; Exit; end;
end;

function FormatExeVersion(const RawVer: String): String;
var
  Len: Integer;
begin
  Result := Trim(RawVer);
  Len := Length(Result);
  if (Len > 2) and (Copy(Result, Len - 1, 2) = '.0') then
    Result := Copy(Result, 1, Len - 2);
end;

function GetInstalledVersionForDir(const TargetDir: String): String;
var
  Ver, ExePath: String;
begin
  Result := '';

  if RegQueryStringValue(HKCU, UNINSTALL_SUBKEY, 'DisplayVersion', Ver) and (Trim(Ver) <> '') then
    Result := Trim(Ver)
  else if RegQueryStringValue(HKLM, UNINSTALL_SUBKEY, 'DisplayVersion', Ver) and (Trim(Ver) <> '') then
    Result := Trim(Ver)
  else if RegQueryStringValue(HKCU32, UNINSTALL_SUBKEY, 'DisplayVersion', Ver) and (Trim(Ver) <> '') then
    Result := Trim(Ver)
  else if RegQueryStringValue(HKLM32, UNINSTALL_SUBKEY, 'DisplayVersion', Ver) and (Trim(Ver) <> '') then
    Result := Trim(Ver);

  if Result <> '' then
    Exit;

  if Trim(TargetDir) <> '' then
  begin
    ExePath := AddBackslash(RemoveBackslashUnlessRoot(Trim(TargetDir))) + '{#MyAppExeName}';
    if FileExists(ExePath) and GetVersionNumbersString(ExePath, Ver) then
      Result := FormatExeVersion(Ver);
  end;
end;

function InitializeSetup(): Boolean;
var
  ErrCode: Integer;
  Params: String;
begin
  Result := True;

  // Jika versi lama (mis. v0.1.0/v0.1.1) terpasang di mode All Users (HKLM) dan tidak ada di HKCU,
  // jalankan ulang installer dengan /ALLUSERS agar folder & entri uninstall HKLM diperbarui in-place.
  if (not IsAdminInstallMode) and
     (not HasUninstallEntry(HKCU)) and (not HasUninstallEntry(HKCU32)) and
     (HasUninstallEntry(HKLM) or HasUninstallEntry(HKLM32)) and
     (not HasCommandLineSwitch('/ALLUSERS')) and (not HasCommandLineSwitch('/CURRENTUSER')) then
  begin
    Params := '/ALLUSERS';
    if BuildPassthroughParams <> '' then
      Params := Params + ' ' + BuildPassthroughParams;
    if ShellExec('runas', ExpandConstant('{srcexe}'), Params, '', SW_SHOW, ewNoWait, ErrCode) then
      Result := False;
  end;
end;

procedure InitializeWizard();
var
  PrevDir, SourceKind, PrevVer, VerText: String;
begin
  PrevDir := DetectPreviousInstallDir(SourceKind);
  if PrevDir = '' then
    Exit;

  // Jika Inno Setup belum mengisi folder tujuan ke lokasi instalasi yang ada, arahkan ke folder lama.
  if NormalizeExistingDir(WizardForm.DirEdit.Text) = '' then
    WizardForm.DirEdit.Text := PrevDir;

  PrevVer := GetInstalledVersionForDir(PrevDir);
  if PrevVer <> '' then
    VerText := ' (v' + PrevVer + ')'
  else
    VerText := '';

  WizardForm.WelcomeLabel2.Caption :=
    WizardForm.WelcomeLabel2.Caption + #13#10#13#10 +
    'Instalasi Bel Sekolah lama terdeteksi' + VerText + ' di:' + #13#10 +
    PrevDir + #13#10#13#10 +
    'Setup akan memperbarui aplikasi ke v{#MyAppVersion} tanpa menimpa jadwal, audio, tema, jadwal sholat, dan PIN Anda.';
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
  TargetDir, PrevVer, S: String;
begin
  S := '';
  TargetDir := WizardDirValue;
  PrevVer := GetInstalledVersionForDir(TargetDir);
  if PrevVer <> '' then
  begin
    S := S + 'Mode Pembaruan (Upgrade):' + NewLine +
         Space + 'Versi terpasang sebelumnya : v' + PrevVer + NewLine +
         Space + 'Akan diperbarui ke         : v{#MyAppVersion}' + NewLine +
         Space + 'Jadwal bel, file audio, tema, jadwal sholat, dan PIN Anda tetap aman (tidak ditimpa).' + NewLine + NewLine;
  end
  else if FileExists(AddBackslash(TargetDir) + '{#MyAppExeName}') then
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
