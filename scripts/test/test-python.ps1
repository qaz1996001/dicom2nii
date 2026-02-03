# Run Python tests with pytest
param(
    [switch]$Coverage
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Push-Location $ProjectRoot
try {
    Write-Host "==> Running Python tests..." -ForegroundColor Cyan

    # Check if uv is available
    if (-not (Get-Command uv -ErrorAction SilentlyContinue)) {
        Write-Host "Error: uv not found. Install from https://docs.astral.sh/uv/" -ForegroundColor Red
        exit 1
    }

    if ($Coverage) {
        Write-Host "Running with coverage..."
        uv run pytest --cov=python/dicom2nii --cov-report=term-missing --cov-report=html
    } else {
        uv run pytest -v
    }

    Write-Host "==> Python tests complete!" -ForegroundColor Green
} finally {
    Pop-Location
}
