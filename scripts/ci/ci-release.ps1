# CI release script - builds release artifacts for all platforms
$ErrorActionPreference = "Stop"

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $ScriptDir)

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "  CI Release - Building Artifacts" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Project: $ProjectRoot"
Write-Host ""

Push-Location $ProjectRoot
try {
    # Get version from Cargo.toml
    $CargoContent = Get-Content "Cargo.toml" -Raw
    if ($CargoContent -match 'version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
        Write-Host "Version: $Version"
    }
    Write-Host ""

    # Step 1: Run CI checks first
    Write-Host "[1/4] Running CI checks..." -ForegroundColor Yellow
    & "$ScriptDir\ci-check.ps1"
    if ($LASTEXITCODE -ne 0) {
        throw "CI checks failed"
    }

    # Step 2: Build Rust release
    Write-Host ""
    Write-Host "[2/4] Building Rust release..." -ForegroundColor Yellow
    cargo build --release
    Write-Host "       Rust binary: target/release/dicom2nii.exe" -ForegroundColor Green

    # Step 3: Build Python wheel
    Write-Host ""
    Write-Host "[3/4] Building Python wheel..." -ForegroundColor Yellow
    if (Get-Command maturin -ErrorAction SilentlyContinue) {
        maturin build --release --features python
        Write-Host "       Python wheel: target/wheels/" -ForegroundColor Green
    } else {
        Write-Host "       Skipping Python wheel (maturin not installed)" -ForegroundColor DarkGray
    }

    # Step 4: Build Node.js native module
    Write-Host ""
    Write-Host "[4/4] Building Node.js native module..." -ForegroundColor Yellow
    if ((Get-Command npm -ErrorAction SilentlyContinue) -and (Test-Path "package.json")) {
        npm run build
        Write-Host "       Node.js module: dicom2nii.*.node" -ForegroundColor Green
    } else {
        Write-Host "       Skipping Node.js module (npm not installed or no package.json)" -ForegroundColor DarkGray
    }

    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Green
    Write-Host "  Release build complete!" -ForegroundColor Green
    Write-Host "==========================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Artifacts:" -ForegroundColor Cyan
    Write-Host "  - Rust CLI: target/release/dicom2nii.exe"
    if (Test-Path "target/wheels") {
        Write-Host "  - Python wheel: target/wheels/*.whl"
    }
    $NodeModule = Get-ChildItem "dicom2nii.*.node" -ErrorAction SilentlyContinue
    if ($NodeModule) {
        Write-Host "  - Node.js module: $($NodeModule.Name)"
    }
    Write-Host ""
} finally {
    Pop-Location
}
