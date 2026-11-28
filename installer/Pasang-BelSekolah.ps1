param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "BelSekolah"),
    [switch]$Silent,
    [switch]$AutoStart,
    [switch]$NoLaunch
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$SourceDir = $ScriptDir
if (-not (Test-Path (Join-Path $SourceDir "bel-sekolah.exe"))) {
    $Fallback = Join-Path (Split-Path -Parent $ScriptDir) "dist\BelSekolah"
    if (Test-Path (Join-Path $Fallback "bel-sekolah.exe")) {
        $SourceDir = $Fallback
    } else {
        Write-Host "ERROR: bel-sekolah.exe tidak ditemukan di sebelah installer." -ForegroundColor Red
        exit 1
    }
}

Write-Host "=== Pemasangan Bel Sekolah ===" -ForegroundColor Cyan
Write-Host "Sumber  : $SourceDir"
Write-Host "Tujuan  : $InstallDir"

# Hentikan Bel Sekolah jika sedang berjalan agar file .exe bisa diperbarui.
$running = Get-Process bel-sekolah -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "Menghentikan Bel Sekolah yang sedang berjalan..."
    $running | Stop-Process -Force
    Start-Sleep -Milliseconds 400
}

New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $InstallDir "data\sounds") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $InstallDir "data\templates") -Force | Out-Null

# Salin executable & aset (font Roboto bawaan, ikon)
Copy-Item (Join-Path $SourceDir "bel-sekolah.exe") (Join-Path $InstallDir "bel-sekolah.exe") -Force
if (Test-Path (Join-Path $SourceDir "assets")) {
    Copy-Item (Join-Path $SourceDir "assets") $InstallDir -Recurse -Force
}

# Salin skrip pelepasan ke folder instalasi
foreach ($f in @("Lepas-BelSekolah.bat", "Lepas-BelSekolah.ps1")) {
    $src = Join-Path $SourceDir $f
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $InstallDir $f) -Force
    }
}

# Salin data awal HANYA jika belum ada (aman untuk upgrade tanpa menimpa jadwal sekolah)
foreach ($rel in @("data\schedule.json", "data\theme.json")) {
    $src = Join-Path $SourceDir $rel
    $dst = Join-Path $InstallDir $rel
    if ((Test-Path $src) -and (-not (Test-Path $dst))) {
        Copy-Item $src $dst
    }
}
foreach ($sub in @("data\templates", "data\sounds")) {
    $srcSub = Join-Path $SourceDir $sub
    $dstSub = Join-Path $InstallDir $sub
    if (Test-Path $srcSub) {
        Get-ChildItem $srcSub -File | ForEach-Object {
            $dstFile = Join-Path $dstSub $_.Name
            if (-not (Test-Path $dstFile)) {
                Copy-Item $_.FullName $dstFile
            }
        }
    }
}

# Buat shortcut Desktop & Start Menu dengan ikon tertanam
$ExeTarget = Join-Path $InstallDir "bel-sekolah.exe"
$WshShell = New-Object -ComObject WScript.Shell
$DesktopDir = [Environment]::GetFolderPath("Desktop")
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"

foreach ($lnkPath in @(
    (Join-Path $DesktopDir "Bel Sekolah.lnk"),
    (Join-Path $StartMenuDir "Bel Sekolah.lnk")
)) {
    $sc = $WshShell.CreateShortcut($lnkPath)
    $sc.TargetPath = $ExeTarget
    $sc.WorkingDirectory = $InstallDir
    $sc.IconLocation = "$ExeTarget,0"
    $sc.Description = "Bel Sekolah"
    $sc.Save()
}

Write-Host "Shortcut Desktop & Start Menu berhasil dibuat." -ForegroundColor Green

# Opsi Auto-start Windows (HKCU Run)
$enableAutoStart = $AutoStart.IsPresent
if (-not $Silent) {
    $ans = Read-Host "Aktifkan Auto-start saat Windows menyala? [Y/T] (default: Y)"
    $enableAutoStart = ($ans -eq "" -or $ans -match "^[Yy]")
}
if ($enableAutoStart) {
    Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "BelSekolah" -Value "`"$ExeTarget`""
    Write-Host "Auto-start Windows diaktifkan." -ForegroundColor Green
}

Write-Host ""
Write-Host "Pemasangan selesai! Aplikasi terpasang di:" -ForegroundColor Green
Write-Host "  $InstallDir"

if (-not $Silent -and -not $NoLaunch) {
    $runNow = Read-Host "Jalankan Bel Sekolah sekarang? [Y/T] (default: Y)"
    if ($runNow -eq "" -or $runNow -match "^[Yy]") {
        Start-Process -FilePath $ExeTarget -WorkingDirectory $InstallDir
    }
}
