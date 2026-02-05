# Lint and format Python code
param(
    [switch]$Fix
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Push-Location $ProjectRoot
try {
    Write-Host "==> Linting Python code..." -ForegroundColor Cyan

    # Check if uvx is available
    if (-not (Get-Command uvx -ErrorAction SilentlyContinue)) {
        Write-Host "Error: uvx not found. Install uv from https://docs.astral.sh/uv/" -ForegroundColor Red
        exit 1
    }

    # Type checking with pyright
    Write-Host "Running pyright..."
    uvx pyright python/

    # Lint with ruff
    Write-Host "Running ruff check..."
    if ($Fix) {
        uvx ruff check python/ --fix
    } else {
        uvx ruff check python/
    }

    # Format with ruff
    Write-Host "Running ruff format..."
    if ($Fix) {
        uvx ruff format python/
    } else {
        uvx ruff format python/ --check
    }

    Write-Host "==> Python lint complete!" -ForegroundColor Green
} finally {
    Pop-Location
}
