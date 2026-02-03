#!/bin/bash
# Lint and format Rust code
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$PROJECT_ROOT"

echo "==> Linting Rust code..."

# Check if cargo is available
if ! command -v cargo &> /dev/null; then
    echo "Error: cargo not found. Install Rust from https://rustup.rs"
    exit 1
fi

# Format check
echo "Running cargo fmt..."
if [[ "$1" == "--fix" ]]; then
    cargo fmt
else
    cargo fmt --check
fi

# Clippy lint
echo "Running cargo clippy..."
cargo clippy -- -D warnings

echo "==> Rust lint complete!"
