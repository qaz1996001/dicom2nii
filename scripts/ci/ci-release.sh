#!/bin/bash
# CI release script - builds release artifacts for all platforms
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "=========================================="
echo "  CI Release - Building Artifacts"
echo "=========================================="
echo "Project: $PROJECT_ROOT"
echo ""

cd "$PROJECT_ROOT"

# Get version from Cargo.toml
VERSION=$(grep '^version = ' Cargo.toml | head -1 | sed 's/version = "\(.*\)"/\1/')
echo "Version: $VERSION"
echo ""

# Step 1: Run CI checks first
echo "[1/4] Running CI checks..."
"$SCRIPT_DIR/ci-check.sh"

# Step 2: Build Rust release
echo ""
echo "[2/4] Building Rust release..."
cargo build --release
echo "       Rust binary: target/release/dicom2nii"

# Step 3: Build Python wheel
echo ""
echo "[3/4] Building Python wheel..."
if command -v maturin &> /dev/null; then
    maturin build --release --features python
    echo "       Python wheel: target/wheels/"
else
    echo "       Skipping Python wheel (maturin not installed)"
fi

# Step 4: Build Node.js native module
echo ""
echo "[4/4] Building Node.js native module..."
if command -v npm &> /dev/null && [[ -f "package.json" ]]; then
    npm run build
    echo "       Node.js module: dicom2nii.*.node"
else
    echo "       Skipping Node.js module (npm not installed or no package.json)"
fi

echo ""
echo "=========================================="
echo "  Release build complete!"
echo "=========================================="
echo ""
echo "Artifacts:"
echo "  - Rust CLI: target/release/dicom2nii"
[[ -d "target/wheels" ]] && echo "  - Python wheel: target/wheels/*.whl"
[[ -f "dicom2nii.node" ]] && echo "  - Node.js module: dicom2nii.*.node"
echo ""
