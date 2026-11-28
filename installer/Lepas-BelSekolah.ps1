param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "BelSekolah"),
    [switch]$Silent,
    [switch]$RemoveData
)

$ErrorActionPreference = "Continue"

Write-Host "=== Pelepasan Bel Sekolah ===" -ForegroundColor Cyan

$running = Get-Process bel-sekolah -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "Menghentikan Bel Sekolah..."
    $running | Stop-Process -Force
    Start-Sleep -Milliseconds 400
}

# Hapus entri Auto-start
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "BelSekolah" -ErrorAction SilentlyContinue

# Hapus shortcut Desktop & Start Menu
$DesktopLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "Bel Sekolah.lnk"
$StartMenuLnk = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Bel Sekolah.lnk"
foreach ($lnk in @($DesktopLnk, $StartMenuLnk)) {
    if (Test-Path $lnk) {
        Remove-Item $lnk -Force -ErrorAction SilentlyContinue
    }
}
Write-Host "Shortcut dan Auto-start dihapus." -ForegroundColor Green

$deleteFolder = $RemoveData.IsPresent
if (-not $Silent -and (Test-Path $InstallDir)) {
    $ans = Read-Host "Hapus juga folder instalasi & data jadwal ($InstallDir)? [Y/T] (default: T)"
    $deleteFolder = ($ans -match "^[Yy]")
}

if ($deleteFolder -and (Test-Path $InstallDir)) {
    Remove-Item $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host "Folder $InstallDir dihapus." -ForegroundColor Yellow
} elseif (Test-Path $InstallDir) {
    Write-Host "Folder data tetap dipertahankan di: $InstallDir" -ForegroundColor Green
}

Write-Host "Selesai." -ForegroundColor Green
