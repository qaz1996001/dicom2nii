#!/bin/bash
# Run all tests: Rust, Python, Node.js
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "=========================================="
echo "  Running All Tests"
echo "=========================================="

FAILED=0

# Run Rust tests
echo ""
echo "[1/3] Running Rust tests..."
if "$SCRIPT_DIR/test-rust.sh"; then
    echo "[1/3] Rust tests: PASSED"
else
    echo "[1/3] Rust tests: FAILED"
    FAILED=1
fi

# Run Python tests
echo ""
echo "[2/3] Running Python tests..."
if "$SCRIPT_DIR/test-python.sh"; then
    echo "[2/3] Python tests: PASSED"
else
    echo "[2/3] Python tests: FAILED"
    FAILED=1
fi

# Run Node.js tests
echo ""
echo "[3/3] Running Node.js tests..."
if "$SCRIPT_DIR/test-node.sh"; then
    echo "[3/3] Node.js tests: PASSED"
else
    echo "[3/3] Node.js tests: FAILED"
    FAILED=1
fi

echo ""
echo "=========================================="
if [[ $FAILED -eq 0 ]]; then
    echo "  All tests passed!"
    echo "=========================================="
    exit 0
else
    echo "  Some tests failed!"
    echo "=========================================="
    exit 1
fi
