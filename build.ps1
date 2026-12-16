# Builds Agent Studio. Run it from PowerShell:  .\build.ps1
# Add -Run to start the app afterwards without asking.
# If PowerShell says running scripts is disabled, use:
#   powershell -ExecutionPolicy Bypass -File .\build.ps1
param([switch]$Run)

Set-Location -LiteralPath $PSScriptRoot -ErrorAction Stop

function Fail($msg) {
    Write-Host ''
    Write-Host $msg -ForegroundColor Red
    Write-Host ''
    Read-Host 'Press Enter to close' | Out-Null
    exit 1
}

# ---- find cargo, which comes with Rust ----
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    if (-not (Test-Path (Join-Path $cargoBin 'cargo.exe'))) {
        Write-Host ''
        Write-Host 'Rust is not installed. It is needed once, to build the app.'
        $answer = Read-Host 'Install Rust now with winget? [Y/N]'
        if ($answer -notmatch '^[Yy]') { Fail 'Install Rust from https://rustup.rs, then run this script again.' }
        if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
            Fail 'winget is not available. Install Rust from https://rustup.rs, then run this script again.'
        }
        winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
        if ($LASTEXITCODE -ne 0) { Fail 'Rust could not be installed. Install it from https://rustup.rs, then run this script again.' }
    }
    $env:Path = "$cargoBin;$env:Path"
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Fail 'Rust was installed but cargo was not found. Open a new PowerShell window and run this script again.'
    }
}

# a fresh rustup install may have no toolchain picked yet
& rustup show active-toolchain *> $null
if ($LASTEXITCODE -ne 0) { & rustup default stable }

Write-Host ''
Write-Host 'Building Agent Studio. The first build downloads its parts and takes a few minutes.' -ForegroundColor Cyan
Write-Host ''
& cargo build --release
if ($LASTEXITCODE -ne 0) {
    Fail ("The build failed. Common causes:`n" +
          " - 'link.exe not found': install 'Build Tools for Visual Studio' with`n" +
          "   'Desktop development with C++' ticked, then run this script again.`n" +
          " - A network error: check your connection and run this script again.")
}

$exe = Join-Path $PSScriptRoot 'target\release\agent-studio.exe'

# ---- package a zip to share: one AgentStudio folder with the app, README and license ----
$dist = Join-Path $PSScriptRoot 'dist'
$stage = Join-Path $dist 'AgentStudio'
$zip = Join-Path $dist 'AgentStudio-windows.zip'
$zipped = $false
try {
    if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
    New-Item -ItemType Directory -Path $stage -Force | Out-Null
    Copy-Item $exe $stage
    Copy-Item (Join-Path $PSScriptRoot 'README.md') $stage
    Copy-Item (Join-Path $PSScriptRoot 'LICENSE') (Join-Path $stage 'LICENSE.txt')
    Compress-Archive -Path $stage -DestinationPath $zip -Force -ErrorAction Stop
    $zipped = $true
} catch {
    Write-Host "The zip could not be made ($($_.Exception.Message)), but the app built fine." -ForegroundColor Yellow
} finally {
    if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
}

Write-Host ''
Write-Host 'Done. The app is here:' -ForegroundColor Green
Write-Host "  $exe"
if ($zipped) {
    Write-Host 'And a zip to share is here:' -ForegroundColor Green
    Write-Host "  $zip"
}
Write-Host ''
if (-not $Run) {
    $answer = Read-Host 'Start Agent Studio now? [Y/N]'
    $Run = $answer -match '^[Yy]'
}
if ($Run) { Start-Process -FilePath $exe }
