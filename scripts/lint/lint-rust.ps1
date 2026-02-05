# Lint and format Rust code
param(
    [switch]$Fix
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Push-Location $ProjectRoot
try {
    Write-Host "==> Linting Rust code..." -ForegroundColor Cyan

    # Check if cargo is available
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "Error: cargo not found. Install Rust from https://rustup.rs" -ForegroundColor Red
        exit 1
    }

    # Format check
    Write-Host "Running cargo fmt..."
    if ($Fix) {
        cargo fmt
    } else {
        cargo fmt --check
    }

    # Clippy lint
    Write-Host "Running cargo clippy..."
    cargo clippy -- -D warnings

    Write-Host "==> Rust lint complete!" -ForegroundColor Green
} finally {
    Pop-Location
}
