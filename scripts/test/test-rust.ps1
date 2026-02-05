# Run Rust tests
param(
    [switch]$Release,
    [switch]$All
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Push-Location $ProjectRoot
try {
    Write-Host "==> Running Rust tests..." -ForegroundColor Cyan

    # Check if cargo is available
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "Error: cargo not found. Install Rust from https://rustup.rs" -ForegroundColor Red
        exit 1
    }

    if ($Release) {
        Write-Host "Running release tests..."
        cargo test --release
    } elseif ($All) {
        Write-Host "Running all tests including ignored..."
        cargo test -- --include-ignored
    } else {
        cargo test
    }

    Write-Host "==> Rust tests complete!" -ForegroundColor Green
} finally {
    Pop-Location
}
