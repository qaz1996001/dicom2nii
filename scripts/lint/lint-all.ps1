# Lint all code: Rust, Python
param(
    [switch]$Fix
)

$ErrorActionPreference = "Continue"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  Linting All Code" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan

$Failed = 0

# Lint Rust
Write-Host ""
Write-Host "[1/2] Linting Rust..." -ForegroundColor Yellow
try {
    if ($Fix) {
        & "$ScriptDir\lint-rust.ps1" -Fix
    } else {
        & "$ScriptDir\lint-rust.ps1"
    }
    Write-Host "[1/2] Rust lint: PASSED" -ForegroundColor Green
} catch {
    Write-Host "[1/2] Rust lint: FAILED" -ForegroundColor Red
    $Failed = 1
}

# Lint Python
Write-Host ""
Write-Host "[2/2] Linting Python..." -ForegroundColor Yellow
try {
    if ($Fix) {
        & "$ScriptDir\lint-python.ps1" -Fix
    } else {
        & "$ScriptDir\lint-python.ps1"
    }
    Write-Host "[2/2] Python lint: PASSED" -ForegroundColor Green
} catch {
    Write-Host "[2/2] Python lint: FAILED" -ForegroundColor Red
    $Failed = 1
}

Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
if ($Failed -eq 0) {
    Write-Host "  All lint checks passed!" -ForegroundColor Green
    Write-Host "==========================================" -ForegroundColor Cyan
    exit 0
} else {
    Write-Host "  Some lint checks failed!" -ForegroundColor Red
    Write-Host "==========================================" -ForegroundColor Cyan
    exit 1
}
