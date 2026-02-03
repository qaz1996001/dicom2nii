#!/bin/bash
# CI check script - runs all lint and tests
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "=========================================="
echo "  CI Check - Pre-commit Validation"
echo "=========================================="
echo "Project: $PROJECT_ROOT"
echo ""

cd "$PROJECT_ROOT"

FAILED=0

# Step 1: Rust format check
echo "[1/6] Checking Rust formatting..."
if cargo fmt --check; then
    echo "       Rust format: OK"
else
    echo "       Rust format: FAILED"
    FAILED=1
fi

# Step 2: Rust clippy
echo "[2/6] Running Rust clippy..."
if cargo clippy -- -D warnings; then
    echo "       Rust clippy: OK"
else
    echo "       Rust clippy: FAILED"
    FAILED=1
fi

# Step 3: Rust tests
echo "[3/6] Running Rust tests..."
if cargo test; then
    echo "       Rust tests: OK"
else
    echo "       Rust tests: FAILED"
    FAILED=1
fi

# Step 4: Python type check
echo "[4/6] Checking Python types..."
if uvx pyright python/; then
    echo "       Python types: OK"
else
    echo "       Python types: FAILED"
    FAILED=1
fi

# Step 5: Python lint
echo "[5/6] Running Python lint..."
if uvx ruff check python/; then
    echo "       Python lint: OK"
else
    echo "       Python lint: FAILED"
    FAILED=1
fi

# Step 6: Python format check
echo "[6/6] Checking Python formatting..."
if uvx ruff format python/ --check; then
    echo "       Python format: OK"
else
    echo "       Python format: FAILED"
    FAILED=1
fi

echo ""
echo "=========================================="
if [[ $FAILED -eq 0 ]]; then
    echo "  All CI checks passed!"
    echo "=========================================="
    exit 0
else
    echo "  CI checks failed!"
    echo "  Run './scripts/lint/lint-all.sh --fix' to auto-fix issues"
    echo "=========================================="
    exit 1
fi
