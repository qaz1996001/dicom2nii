#!/bin/bash
# Lint and format Python code
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$PROJECT_ROOT"

echo "==> Linting Python code..."

# Check if uvx is available
if ! command -v uvx &> /dev/null; then
    echo "Error: uvx not found. Install uv from https://docs.astral.sh/uv/"
    exit 1
fi

# Type checking with pyright
echo "Running pyright..."
uvx pyright python/

# Lint with ruff
echo "Running ruff check..."
if [[ "$1" == "--fix" ]]; then
    uvx ruff check python/ --fix
else
    uvx ruff check python/
fi

# Format with ruff
echo "Running ruff format..."
if [[ "$1" == "--fix" ]]; then
    uvx ruff format python/
else
    uvx ruff format python/ --check
fi

echo "==> Python lint complete!"
