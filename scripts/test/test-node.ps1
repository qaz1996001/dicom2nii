# Run Node.js tests
param(
    [switch]$Watch
)

$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Push-Location $ProjectRoot
try {
    Write-Host "==> Running Node.js tests..." -ForegroundColor Cyan

    # Check if npm is available
    if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
        Write-Host "Error: npm not found. Install Node.js from https://nodejs.org" -ForegroundColor Red
        exit 1
    }

    # Install dependencies if needed
    if (-not (Test-Path "node_modules")) {
        Write-Host "Installing npm dependencies..."
        npm install
    }

    if ($Watch) {
        Write-Host "Running tests in watch mode..."
        npm run test:watch
    } else {
        npm test
    }

    Write-Host "==> Node.js tests complete!" -ForegroundColor Green
} finally {
    Pop-Location
}
