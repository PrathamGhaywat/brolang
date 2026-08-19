#Requires -Version 5.1
# brolang installer (Windows) — a sigma-certified installation procedure.
#
# Downloads a prebuilt brolang.exe from GitHub Releases, and falls back to
# `cargo install --path .` when no prebuilt is available.
#
# usage:
#   irm https://raw.githubusercontent.com/PrathamGhaywat/brolang/main/scripts/install.ps1 | iex
#   .\scripts\install.ps1 -InstallDir "$HOME\.local\bin"
#
param(
    [string]$InstallDir = "$env:LOCALAPPDATA\Programs\brolang",
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$Repo = 'PrathamGhaywat/brolang'
$BaseUrl = "https://github.com/$Repo/releases/latest/download"
$Target = 'x86_64-pc-windows-msvc'

function Write-Install-Line([string]$Message) {
    Write-Host "brolang: $Message" -ForegroundColor Cyan
}

function Install-From-Source {
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Install-Line "building brolang from source with cargo..."
        cargo install --path . --locked --root $InstallDir
        if ($LASTEXITCODE -ne 0) {
            throw "cargo install failed. install Rust from https://rust-lang.org and try again"
        }
        Write-Install-Line "installed via cargo."
        return
    }
    throw "no cargo found. install Rust from https://rust-lang.org and run this script again"
}

try {
    $archive = Join-Path $env:TEMP "brolang-$Target.zip"
    $url = "$BaseUrl/brolang-$Target.zip"

    Write-Install-Line "downloading $url"
    try {
        Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing
    } catch {
        Write-Install-Line "download failed; falling back to cargo install"
        Install-From-Source
        return
    }

    $extract = Join-Path $env:TEMP "brolang-extract"
    if (Test-Path $extract) { Remove-Item -Recurse -Force $extract }
    Expand-Archive -Path $archive -DestinationPath $extract

    $bin = Join-Path $extract "brolang.exe"
    if (-not (Test-Path $bin)) {
        throw "downloaded archive did not contain brolang.exe"
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Path $bin -Destination (Join-Path $InstallDir "brolang.exe") -Force

    Write-Install-Line "installed brolang to $InstallDir\brolang.exe"
    Write-Install-Line "make sure $InstallDir is on your PATH, then run: brolang --version"
} catch {
    Write-Host "brolang: ERROR: $_" -ForegroundColor Red
    exit 1
}