#!/bin/bash
# Run Rust tests
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$PROJECT_ROOT"

echo "==> Running Rust tests..."

# Check if cargo is available
if ! command -v cargo &> /dev/null; then
    echo "Error: cargo not found. Install Rust from https://rustup.rs"
    exit 1
fi

# Run tests with optional flags
if [[ "$1" == "--release" ]]; then
    echo "Running release tests..."
    cargo test --release
elif [[ "$1" == "--all" ]]; then
    echo "Running all tests including ignored..."
    cargo test -- --include-ignored
else
    cargo test
fi

echo "==> Rust tests complete!"
