#!/bin/bash
# Run Node.js tests
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cd "$PROJECT_ROOT"

echo "==> Running Node.js tests..."

# Check if npm is available
if ! command -v npm &> /dev/null; then
    echo "Error: npm not found. Install Node.js from https://nodejs.org"
    exit 1
fi

# Install dependencies if needed
if [[ ! -d "node_modules" ]]; then
    echo "Installing npm dependencies..."
    npm install
fi

# Run tests
if [[ "$1" == "--watch" ]]; then
    echo "Running tests in watch mode..."
    npm run test:watch
else
    npm test
fi

echo "==> Node.js tests complete!"
