/**
 * Vitest setup file for Node.js tests
 *
 * This file runs before all tests and sets up the test environment.
 */

import { beforeAll, afterAll, vi } from 'vitest';
import path from 'path';
import fs from 'fs';

// Store the binding for global access
let binding = null;

beforeAll(async () => {
  // Try to load the native module
  try {
    binding = require('../../index.js');
    console.log(`Loaded dicom2nii v${binding.getVersion()}`);
  } catch (error) {
    console.warn('Warning: Native module not available');
    console.warn(`Error: ${error.message}`);
  }
});

afterAll(() => {
  // Cleanup if needed
  binding = null;
});

// Export helper to check if binding is available
export function getBinding() {
  return binding;
}

export function isBindingAvailable() {
  return binding !== null;
}

// Helper to get test data directory
export function getTestDataDir() {
  const possiblePaths = [
    path.join(__dirname, '..', 'test_data', 'dicom'),
    path.join(__dirname, '..', '..', 'test_data', 'dicom'),
    path.join(__dirname, 'fixtures', 'dicom'),
  ];

  for (const p of possiblePaths) {
    if (fs.existsSync(p)) {
      return p;
    }
  }

  return null;
}

// Helper to find a DICOM file for testing
export function findTestDicomFile() {
  const testDir = getTestDataDir();
  if (!testDir) {
    return null;
  }

  // Look for .dcm files
  const files = fs.readdirSync(testDir, { recursive: true });
  for (const file of files) {
    const fullPath = path.join(testDir, file);
    if (fs.statSync(fullPath).isFile()) {
      if (file.endsWith('.dcm') || !path.extname(file)) {
        return fullPath;
      }
    }
  }

  return null;
}

// Helper to create a temporary directory
export function createTempDir() {
  const os = require('os');
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'dicom2nii-test-'));
  return tmpDir;
}

// Helper to cleanup temporary directory
export function cleanupTempDir(dir) {
  if (fs.existsSync(dir)) {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}
