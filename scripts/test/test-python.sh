#!/bin/bash
# Run Python tests with pytest
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$PROJECT_ROOT"

echo "==> Running Python tests..."

# Check if uv is available
if ! command -v uv &> /dev/null; then
    echo "Error: uv not found. Install from https://docs.astral.sh/uv/"
    exit 1
fi

# Run pytest with coverage if --coverage flag is passed
if [[ "$1" == "--coverage" ]]; then
    echo "Running with coverage..."
    uv run pytest --cov=python/dicom2nii --cov-report=term-missing --cov-report=html
else
    uv run pytest -v
fi

echo "==> Python tests complete!"
