# Run all tests: Rust, Python, Node.js
$ErrorActionPreference = "Continue"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  Running All Tests" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan

$Failed = 0

# Run Rust tests
Write-Host ""
Write-Host "[1/3] Running Rust tests..." -ForegroundColor Yellow
try {
    & "$ScriptDir\test-rust.ps1"
    Write-Host "[1/3] Rust tests: PASSED" -ForegroundColor Green
} catch {
    Write-Host "[1/3] Rust tests: FAILED" -ForegroundColor Red
    $Failed = 1
}

# Run Python tests
Write-Host ""
Write-Host "[2/3] Running Python tests..." -ForegroundColor Yellow
try {
    & "$ScriptDir\test-python.ps1"
    Write-Host "[2/3] Python tests: PASSED" -ForegroundColor Green
} catch {
    Write-Host "[2/3] Python tests: FAILED" -ForegroundColor Red
    $Failed = 1
}

# Run Node.js tests
Write-Host ""
Write-Host "[3/3] Running Node.js tests..." -ForegroundColor Yellow
try {
    & "$ScriptDir\test-node.ps1"
    Write-Host "[3/3] Node.js tests: PASSED" -ForegroundColor Green
} catch {
    Write-Host "[3/3] Node.js tests: FAILED" -ForegroundColor Red
    $Failed = 1
}

Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
if ($Failed -eq 0) {
    Write-Host "  All tests passed!" -ForegroundColor Green
    Write-Host "==========================================" -ForegroundColor Cyan
    exit 0
} else {
    Write-Host "  Some tests failed!" -ForegroundColor Red
    Write-Host "==========================================" -ForegroundColor Cyan
    exit 1
}
