/**
 * DICOM to NIfTI Converter
 *
 * High-performance DICOM to NIfTI conversion with intelligent series recognition.
 * Powered by Rust with NAPI-RS bindings.
 *
 * @module dicom2nii
 */

'use strict';

const { platform, arch } = require('os');

// Platform-specific binary selection
function getBinding() {
  const platformArch = `${platform()}-${arch()}`;

  // Try to load the native binding
  try {
    // In development, NAPI-RS creates platform-specific bindings
    switch (platformArch) {
      case 'win32-x64':
        return require('./dicom2nii.win32-x64-msvc.node');
      case 'linux-x64':
        return require('./dicom2nii.linux-x64-gnu.node');
      case 'linux-arm64':
        return require('./dicom2nii.linux-arm64-gnu.node');
      case 'darwin-x64':
        return require('./dicom2nii.darwin-x64.node');
      case 'darwin-arm64':
        return require('./dicom2nii.darwin-arm64.node');
      default:
        // Fallback: try to load from local build
        return require('./dicom2nii.node');
    }
  } catch {
    // Final fallback for local development
    try {
      return require('./dicom2nii.node');
    } catch {
      throw new Error(
        `Failed to load native binding for ${platformArch}. ` +
          'Make sure you have built the native module with: npm run build'
      );
    }
  }
}

// Load the native binding
const binding = getBinding();

// Re-export all exports from the native binding
module.exports = binding;
