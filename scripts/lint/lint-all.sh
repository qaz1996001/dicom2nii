#!/bin/bash
# Lint all code: Rust, Python
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "=========================================="
echo "  Linting All Code"
echo "=========================================="

# Parse arguments
FIX_FLAG=""
if [[ "$1" == "--fix" ]]; then
    FIX_FLAG="--fix"
fi

FAILED=0

# Lint Rust
echo ""
echo "[1/2] Linting Rust..."
if "$SCRIPT_DIR/lint-rust.sh" $FIX_FLAG; then
    echo "[1/2] Rust lint: PASSED"
else
    echo "[1/2] Rust lint: FAILED"
    FAILED=1
fi

# Lint Python
echo ""
echo "[2/2] Linting Python..."
if "$SCRIPT_DIR/lint-python.sh" $FIX_FLAG; then
    echo "[2/2] Python lint: PASSED"
else
    echo "[2/2] Python lint: FAILED"
    FAILED=1
fi

echo ""
echo "=========================================="
if [[ $FAILED -eq 0 ]]; then
    echo "  All lint checks passed!"
    echo "=========================================="
    exit 0
else
    echo "  Some lint checks failed!"
    echo "=========================================="
    exit 1
fi
