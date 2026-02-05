# CI check script - runs all lint and tests
$ErrorActionPreference = "Continue"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  CI Check - Pre-commit Validation" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Project: $ProjectRoot"
Write-Host ""

Push-Location $ProjectRoot
try {
    $Failed = 0

    # Step 1: Rust format check
    Write-Host "[1/6] Checking Rust formatting..." -ForegroundColor Yellow
    $fmtResult = cargo fmt --check 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "       Rust format: OK" -ForegroundColor Green
    } else {
        Write-Host "       Rust format: FAILED" -ForegroundColor Red
        $Failed = 1
    }

    # Step 2: Rust clippy
    Write-Host "[2/6] Running Rust clippy..." -ForegroundColor Yellow
    cargo clippy -- -D warnings 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "       Rust clippy: OK" -ForegroundColor Green
    } else {
        Write-Host "       Rust clippy: FAILED" -ForegroundColor Red
        $Failed = 1
    }

    # Step 3: Rust tests
    Write-Host "[3/6] Running Rust tests..." -ForegroundColor Yellow
    cargo test 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "       Rust tests: OK" -ForegroundColor Green
    } else {
        Write-Host "       Rust tests: FAILED" -ForegroundColor Red
        $Failed = 1
    }

    # Step 4: Python type check
    Write-Host "[4/6] Checking Python types..." -ForegroundColor Yellow
    uvx pyright python/ 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "       Python types: OK" -ForegroundColor Green
    } else {
        Write-Host "       Python types: FAILED" -ForegroundColor Red
        $Failed = 1
    }

    # Step 5: Python lint
    Write-Host "[5/6] Running Python lint..." -ForegroundColor Yellow
    uvx ruff check python/ 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "       Python lint: OK" -ForegroundColor Green
    } else {
        Write-Host "       Python lint: FAILED" -ForegroundColor Red
        $Failed = 1
    }

    # Step 6: Python format check
    Write-Host "[6/6] Checking Python formatting..." -ForegroundColor Yellow
    uvx ruff format python/ --check 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "       Python format: OK" -ForegroundColor Green
    } else {
        Write-Host "       Python format: FAILED" -ForegroundColor Red
        $Failed = 1
    }

    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Cyan
    if ($Failed -eq 0) {
        Write-Host "  All CI checks passed!" -ForegroundColor Green
        Write-Host "==========================================" -ForegroundColor Cyan
        exit 0
    } else {
        Write-Host "  CI checks failed!" -ForegroundColor Red
        Write-Host "  Run '.\scripts\lint\lint-all.ps1 -Fix' to auto-fix issues" -ForegroundColor Yellow
        Write-Host "==========================================" -ForegroundColor Cyan
        exit 1
    }
} finally {
    Pop-Location
}
