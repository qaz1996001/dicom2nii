# NAPI-RS Bindings Design Document

**Phase**: 4 - NAPI-RS Bindings (P1)
**Status**: Design Complete
**Created**: 2026-02-03

---

## 1. Executive Summary

This document defines the architecture and implementation plan for Node.js bindings using NAPI-RS. The bindings will expose the Rust `dicom2nii` core library to JavaScript/TypeScript applications, enabling high-performance DICOM to NIfTI conversion in Node.js environments.

### Current State Analysis

| Component | Status | Notes |
|-----------|--------|-------|
| Rust Core Library | ✅ Complete | 20+ MR strategies, DicomMetadata, ConvertManager |
| PyO3 Bindings | ✅ Complete | Reference implementation in `src/python/mod.rs` |
| NAPI Module | ✅ Partial | Basic structure exists in `src/node/mod.rs` |
| TypeScript Types | ✅ Complete | Full definitions in `index.d.ts` |
| Native Loader | ✅ Complete | Platform detection in `index.js` |
| package.json | ✅ Complete | Build scripts and dependencies configured |

### Gap Analysis

| Feature | Python Bindings | Node.js Bindings | Gap |
|---------|-----------------|------------------|-----|
| Enum Wrappers | ✅ 3 types (Modality, Contrast, Orientation) | ❌ Not exposed | Missing |
| DicomMetadata | ✅ 21 fields + methods | ⚠️ 21 fields, some differences | `imageType` missing in Rust |
| ConvertManager | ✅ Full API | ⚠️ Core methods only | Missing streaming/progress |
| StudyConversionResult | ✅ Full API | ✅ Full API | Aligned |
| Error Handling | ✅ Python exceptions | ⚠️ Generic errors | Needs typed errors |
| Streaming/Events | N/A | ❌ Not implemented | New feature |

---

## 2. Architecture Overview

### 2.1 Module Structure

```
rust/dicom2nii-rs/src/node/
├── mod.rs              # Main entry, re-exports, module functions
├── enums.rs            # NEW: Enum wrapper types
├── metadata.rs         # NEW: JsDicomMetadata implementation
├── manager.rs          # NEW: JsConvertManager implementation
├── result.rs           # NEW: JsStudyConversionResult implementation
├── error.rs            # NEW: Error handling and types
├── progress.rs         # NEW: Progress reporting (EventEmitter pattern)
└── utils.rs            # NEW: Helper functions (sanitize_filename, etc.)
```

### 2.2 Data Flow

```
┌─────────────────────────────────────────────────────────────────┐
│                     JavaScript/TypeScript                        │
│  const manager = new ConvertManager();                          │
│  const result = await manager.processDirectory(input, output);  │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                     NAPI-RS Layer (mod.rs)                       │
│  - Type conversions (Rust ↔ JavaScript)                         │
│  - Async wrapper (tokio::spawn_blocking)                        │
│  - Error mapping (Rust anyhow → JS Error)                       │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                     Rust Core Library                            │
│  - ConvertManager::process_directory()                          │
│  - StrategyRegistry::match_dicom()                              │
│  - NiftiConverter::convert()                                    │
└─────────────────────────────────────────────────────────────────┘
```

### 2.3 Feature Gate

```toml
[features]
node = ["napi", "napi-derive", "tokio"]
```

All Node.js binding code is compiled only when `--features node` is enabled.

---

## 3. API Design

### 3.1 Module-Level Exports

```typescript
// index.d.ts - Complete API Surface

// ─────────────────────────────────────────────────────────────────
// Constants & Utilities
// ─────────────────────────────────────────────────────────────────

/** Library version string */
export function getVersion(): string;

/** Check if dcm2niix is available in PATH */
export function isDcm2niixAvailable(): boolean;

// ─────────────────────────────────────────────────────────────────
// Enums (NEW - Matching Python API)
// ─────────────────────────────────────────────────────────────────

/** Medical imaging modality */
export type Modality = 'CT' | 'MR';

/** Contrast agent status */
export type Contrast = 'CE' | 'NE';

/** Image orientation plane */
export type ImageOrientation = 'AXI' | 'SAG' | 'COR' | 'AXIr' | 'SAGr' | 'CORr';

/** MR acquisition type */
export type MRAcquisitionType = '2D' | '3D';

// ─────────────────────────────────────────────────────────────────
// Classes
// ─────────────────────────────────────────────────────────────────

/** DICOM metadata container */
export class DicomMetadata {
  // Factory method
  static fromFile(path: string): DicomMetadata;

  // Patient Information
  readonly patientId: string | null;
  readonly patientBirthDate: string | null;
  readonly patientSex: string | null;
  readonly patientAge: string | null;

  // Study Information
  readonly studyDate: string | null;
  readonly studyTime: string | null;
  readonly accessionNumber: string | null;
  readonly modality: string | null;
  readonly studyDescription: string | null;

  // Series Information
  readonly seriesDate: string | null;
  readonly seriesTime: string | null;
  readonly seriesDescription: string | null;
  readonly seriesNumber: number | null;
  readonly imageType: string[];  // MISSING in current impl

  // MR Parameters
  readonly mrAcquisitionType: string | null;
  readonly repetitionTime: number | null;
  readonly echoTime: number | null;
  readonly inversionTime: number | null;
  readonly contrastAgent: string | null;
  readonly pulseSequenceName: string | null;

  // Diffusion Parameters
  readonly bValue: number | null;
  readonly dtiDiffusionDirections: number | null;  // MISSING in current impl

  // Equipment
  readonly manufacturerModel: string | null;

  // Methods
  getModalityString(): string | null;
  getContrast(): Contrast;
  getOrientation(): ImageOrientation | null;  // NEW
  generateStudyFolder(): string;
  toJSON(): object;  // NEW - serialization support
}

/** Conversion result for a study */
export class StudyConversionResult {
  readonly studyFolder: string;
  readonly patientId: string | null;
  readonly studyDate: string | null;
  readonly totalFiles: number;
  readonly totalSeries: number;
  readonly successful: number;
  readonly failed: number;
  readonly seriesResults: SeriesResult[];  // NEW - detailed results

  isComplete(): boolean;
  successRate(): number;
  toJSON(): object;  // NEW
}

/** Result for a single series (NEW) */
export interface SeriesResult {
  readonly seriesName: string;
  readonly seriesDescription: string | null;
  readonly filesCount: number;
  readonly success: boolean;
  readonly outputPath: string | null;
  readonly error: string | null;
}

/** DICOM to NIfTI conversion manager */
export class ConvertManager {
  constructor();

  // Core Methods
  processDirectory(inputDir: string, outputDir: string): Promise<StudyConversionResult>;
  identifySeries(path: string): Promise<string>;
  strategyCount(): number;

  // NEW: Streaming API with progress
  processDirectoryWithProgress(
    inputDir: string,
    outputDir: string,
    onProgress: (progress: ConversionProgress) => void
  ): Promise<StudyConversionResult>;

  // NEW: Batch operations
  identifyMultipleSeries(paths: string[]): Promise<Map<string, string>>;

  // NEW: Configuration
  setParallelism(workers: number): void;
  getParallelism(): number;
}

/** Progress information (NEW) */
export interface ConversionProgress {
  readonly phase: 'scanning' | 'identifying' | 'converting' | 'complete';
  readonly currentSeries: string | null;
  readonly seriesIndex: number;
  readonly totalSeries: number;
  readonly percentage: number;
  readonly message: string;
}

// ─────────────────────────────────────────────────────────────────
// Convenience Functions
// ─────────────────────────────────────────────────────────────────

/** One-line conversion */
export function convertDirectory(
  inputDir: string,
  outputDir: string
): Promise<StudyConversionResult>;

/** Read metadata from file */
export function readDicomMetadata(path: string): DicomMetadata;

/** Identify series type of a file */
export function identifySeriesType(path: string): Promise<string>;
```

### 3.2 Error Handling Design

```typescript
// Custom error types for better error handling

export class DicomError extends Error {
  readonly code: DicomErrorCode;
  readonly path?: string;

  constructor(message: string, code: DicomErrorCode, path?: string);
}

export enum DicomErrorCode {
  FileNotFound = 'FILE_NOT_FOUND',
  InvalidDicom = 'INVALID_DICOM',
  ReadError = 'READ_ERROR',
  ConversionFailed = 'CONVERSION_FAILED',
  Dcm2niixNotFound = 'DCM2NIIX_NOT_FOUND',
  OutputDirectoryError = 'OUTPUT_DIRECTORY_ERROR',
  SeriesNotRecognized = 'SERIES_NOT_RECOGNIZED',
  UnknownError = 'UNKNOWN_ERROR',
}
```

**Rust Implementation Pattern:**

```rust
// src/node/error.rs

use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi(string_enum)]
pub enum DicomErrorCode {
    FileNotFound,
    InvalidDicom,
    ReadError,
    ConversionFailed,
    Dcm2niixNotFound,
    OutputDirectoryError,
    SeriesNotRecognized,
    UnknownError,
}

/// Convert anyhow errors to NAPI errors with proper codes
pub fn map_error(err: anyhow::Error) -> napi::Error {
    let msg = err.to_string();
    let code = if msg.contains("not found") || msg.contains("No such file") {
        DicomErrorCode::FileNotFound
    } else if msg.contains("not a valid DICOM") {
        DicomErrorCode::InvalidDicom
    } else if msg.contains("dcm2niix") {
        DicomErrorCode::Dcm2niixNotFound
    } else {
        DicomErrorCode::UnknownError
    };

    Error::new(
        Status::GenericFailure,
        format!("[{}] {}", code.to_string(), msg)
    )
}
```

---

## 4. Implementation Details

### 4.1 Enum Wrappers (NEW)

Unlike Python, NAPI-RS doesn't support native Rust enums as JavaScript classes. We use string enums or object constants:

```rust
// src/node/enums.rs

use napi_derive::napi;

/// Modality enum as string constants
#[napi]
pub mod Modality {
    pub const CT: &str = "CT";
    pub const MR: &str = "MR";
}

/// Contrast enum as string constants
#[napi]
pub mod Contrast {
    pub const CE: &str = "CE";
    pub const NE: &str = "NE";
}

/// Image orientation enum
#[napi]
pub mod ImageOrientation {
    pub const AXI: &str = "AXI";
    pub const SAG: &str = "SAG";
    pub const COR: &str = "COR";
    pub const AXI_R: &str = "AXIr";
    pub const SAG_R: &str = "SAGr";
    pub const COR_R: &str = "CORr";
}

/// Helper to parse modality string
#[napi]
pub fn parse_modality(value: String) -> Option<String> {
    match value.to_uppercase().as_str() {
        "CT" => Some("CT".to_string()),
        "MR" | "MRI" => Some("MR".to_string()),
        _ => None,
    }
}
```

### 4.2 DicomMetadata Enhancements

```rust
// Add missing fields to JsDicomMetadata

#[napi(js_name = "DicomMetadata")]
pub struct JsDicomMetadata {
    // ... existing fields ...

    // NEW: Missing fields from TypeScript definitions
    /// Image type (ORIGINAL, DERIVED, etc.)
    #[napi(readonly)]
    pub image_type: Vec<String>,

    /// DTI diffusion directions count
    #[napi(readonly)]
    pub dti_diffusion_directions: Option<i32>,
}

#[napi]
impl JsDicomMetadata {
    // ... existing methods ...

    /// NEW: Get the image orientation plane
    #[napi]
    pub fn get_orientation(&self) -> Option<String> {
        // Delegate to Rust core's orientation detection
        // Would need to store image_orientation array in metadata
        None // Placeholder - needs implementation
    }

    /// NEW: Serialize to JSON object
    #[napi]
    pub fn to_json(&self) -> napi::Result<serde_json::Value> {
        Ok(serde_json::json!({
            "patientId": self.patient_id,
            "patientBirthDate": self.patient_birth_date,
            // ... all fields ...
        }))
    }
}
```

### 4.3 Progress Reporting (NEW)

JavaScript/TypeScript progress callback pattern:

```rust
// src/node/progress.rs

use napi::bindgen_prelude::*;
use napi::{JsFunction, ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;

#[napi(object)]
pub struct ConversionProgress {
    pub phase: String,
    pub current_series: Option<String>,
    pub series_index: u32,
    pub total_series: u32,
    pub percentage: f64,
    pub message: String,
}

impl ConversionProgress {
    pub fn scanning(message: &str) -> Self {
        Self {
            phase: "scanning".to_string(),
            current_series: None,
            series_index: 0,
            total_series: 0,
            percentage: 0.0,
            message: message.to_string(),
        }
    }

    pub fn converting(series: &str, index: u32, total: u32) -> Self {
        Self {
            phase: "converting".to_string(),
            current_series: Some(series.to_string()),
            series_index: index,
            total_series: total,
            percentage: (index as f64 / total as f64) * 100.0,
            message: format!("Converting series {}/{}: {}", index, total, series),
        }
    }
}
```

### 4.4 ConvertManager Enhancements

```rust
// src/node/manager.rs

#[napi]
impl JsConvertManager {
    // ... existing methods ...

    /// NEW: Process with progress callback
    #[napi]
    pub async fn process_directory_with_progress(
        &self,
        input_dir: String,
        output_dir: String,
        on_progress: JsFunction,
    ) -> Result<JsStudyConversionResult> {
        // Create threadsafe callback
        let tsfn: ThreadsafeFunction<ConversionProgress, ErrorStrategy::Fatal> =
            on_progress.create_threadsafe_function(0, |ctx| {
                Ok(vec![ctx.value])
            })?;

        let result = tokio::task::spawn_blocking(move || {
            let manager = ConvertManager::new();

            // Send scanning progress
            tsfn.call(
                ConversionProgress::scanning("Scanning directory..."),
                ThreadsafeFunctionCallMode::NonBlocking,
            );

            // Process with progress updates
            manager.process_directory_with_callback(&input_dir, &output_dir, |progress| {
                tsfn.call(progress, ThreadsafeFunctionCallMode::NonBlocking);
            })
        })
        .await
        .map_err(|e| Error::new(Status::GenericFailure, format!("Task error: {}", e)))?
        .map_err(|e| Error::new(Status::GenericFailure, format!("Conversion error: {}", e)))?;

        Ok(JsStudyConversionResult::from(result))
    }

    /// NEW: Identify multiple series in parallel
    #[napi]
    pub async fn identify_multiple_series(
        &self,
        paths: Vec<String>,
    ) -> Result<std::collections::HashMap<String, String>> {
        let result = tokio::task::spawn_blocking(move || {
            let manager = ConvertManager::new();
            let mut results = std::collections::HashMap::new();

            for path in paths {
                match manager.identify_series(&path) {
                    Ok(ProcessingResult::Matched { series_name, .. }) => {
                        results.insert(path, series_name);
                    }
                    Ok(ProcessingResult::Skip { reason }) => {
                        results.insert(path, format!("skip: {}", reason));
                    }
                    Ok(ProcessingResult::NotMatched) => {
                        results.insert(path, "unknown".to_string());
                    }
                    Err(_) => {
                        results.insert(path, "error".to_string());
                    }
                }
            }

            results
        })
        .await
        .map_err(|e| Error::new(Status::GenericFailure, format!("{}", e)))?;

        Ok(result)
    }

    /// NEW: Set parallelism level
    #[napi]
    pub fn set_parallelism(&mut self, workers: u32) {
        // Would need to add config to inner manager
        // self.inner.set_parallelism(workers as usize);
    }

    /// NEW: Get current parallelism level
    #[napi]
    pub fn get_parallelism(&self) -> u32 {
        num_cpus::get() as u32
    }
}
```

### 4.5 Series Result Details (NEW)

```rust
// src/node/result.rs

#[napi(object)]
pub struct SeriesResult {
    pub series_name: String,
    pub series_description: Option<String>,
    pub files_count: u32,
    pub success: bool,
    pub output_path: Option<String>,
    pub error: Option<String>,
}

#[napi(js_name = "StudyConversionResult")]
pub struct JsStudyConversionResult {
    // ... existing fields ...

    /// NEW: Detailed results per series
    #[napi(readonly)]
    pub series_results: Vec<SeriesResult>,
}
```

---

## 5. Async Handling Strategy

### 5.1 Thread Pool Pattern

All CPU-intensive operations use `tokio::task::spawn_blocking`:

```rust
#[napi]
pub async fn process_directory(...) -> Result<JsStudyConversionResult> {
    // Move data into blocking task
    let result = tokio::task::spawn_blocking(move || {
        // Rust core operations run here (not blocking Node.js event loop)
        let manager = ConvertManager::new();
        manager.process_directory(&input_dir, &output_dir)
    })
    .await
    .map_err(|e| Error::new(Status::GenericFailure, format!("Join error: {}", e)))?
    .map_err(map_error)?;

    Ok(JsStudyConversionResult::from(result))
}
```

### 5.2 Synchronous Factory Methods

Factory methods like `DicomMetadata.fromFile()` are synchronous because:
1. DICOM header parsing is fast (~10ms)
2. Avoids Promise overhead for simple operations
3. Matches user expectations for metadata read

```rust
#[napi(factory)]
pub fn from_file(path: String) -> Result<Self> {
    // Synchronous - acceptable for fast operations
    let metadata = DicomReader::read_metadata(&path).map_err(map_error)?;
    Ok(Self::from(metadata))
}
```

### 5.3 Async Best Practices

| Operation | Sync/Async | Reason |
|-----------|------------|--------|
| `fromFile()` | Sync | Fast metadata read |
| `processDirectory()` | Async | Long-running I/O |
| `identifySeries()` | Async | File I/O + processing |
| `strategyCount()` | Sync | No I/O, just return number |
| `getVersion()` | Sync | Constant string |

---

## 6. Build Configuration

### 6.1 Cargo.toml Features

```toml
[features]
node = ["napi", "napi-derive", "tokio"]

[dependencies]
# Node.js bindings (optional)
napi = { version = "2", features = ["async", "serde-json"], optional = true }
napi-derive = { version = "2", optional = true }

# Async runtime for Node.js
tokio = { version = "1", features = ["rt-multi-thread", "sync"], optional = true }
```

### 6.2 Build Scripts

```json
// package.json scripts
{
  "scripts": {
    "build": "napi build --platform --release --features node --manifest-path rust/dicom2nii-rs/Cargo.toml",
    "build:debug": "napi build --platform --features node --manifest-path rust/dicom2nii-rs/Cargo.toml",
    "build:all": "napi build --platform --release --features node --manifest-path rust/dicom2nii-rs/Cargo.toml --target x86_64-pc-windows-msvc && napi build --platform --release --features node --manifest-path rust/dicom2nii-rs/Cargo.toml --target x86_64-unknown-linux-gnu",
    "artifacts": "napi artifacts",
    "prepublishOnly": "napi prepublish -t npm"
  }
}
```

### 6.3 Platform Targets

```json
// package.json napi config
{
  "napi": {
    "name": "dicom2nii",
    "triples": {
      "defaults": true,
      "additional": [
        "x86_64-pc-windows-msvc",
        "x86_64-unknown-linux-musl",
        "aarch64-unknown-linux-gnu",
        "aarch64-apple-darwin",
        "aarch64-pc-windows-msvc"
      ]
    }
  }
}
```

---

## 7. Testing Strategy

### 7.1 Unit Tests (Rust)

```rust
// src/node/mod.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_version() {
        let version = get_version();
        assert!(!version.is_empty());
        assert!(version.contains('.'));
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test123"), "test123");
        assert_eq!(sanitize_filename("test/file"), "test_file");
        assert_eq!(sanitize_filename("test:*?\"<>|"), "test______");
    }

    #[test]
    fn test_conversion_result_metrics() {
        let result = JsStudyConversionResult {
            study_folder: "test".to_string(),
            patient_id: None,
            study_date: None,
            total_files: 100,
            total_series: 10,
            successful: 8,
            failed: 2,
            series_results: vec![],
        };

        assert_eq!(result.success_rate(), 80.0);
        assert!(!result.is_complete());
    }

    #[test]
    fn test_progress_struct() {
        let progress = ConversionProgress::converting("T1_AXI", 3, 10);
        assert_eq!(progress.phase, "converting");
        assert_eq!(progress.series_index, 3);
        assert_eq!(progress.percentage, 30.0);
    }
}
```

### 7.2 Integration Tests (JavaScript/Vitest)

```typescript
// test/node.test.ts

import { describe, it, expect, beforeAll } from 'vitest';
import {
  getVersion,
  ConvertManager,
  DicomMetadata,
  convertDirectory
} from '../index.js';

describe('dicom2nii', () => {
  describe('getVersion', () => {
    it('returns a valid semver string', () => {
      const version = getVersion();
      expect(version).toMatch(/^\d+\.\d+\.\d+/);
    });
  });

  describe('ConvertManager', () => {
    it('creates with default strategies', () => {
      const manager = new ConvertManager();
      expect(manager.strategyCount()).toBeGreaterThan(10);
    });

    it('identifies series from file', async () => {
      const manager = new ConvertManager();
      // Note: requires test DICOM file
      // const series = await manager.identifySeries('/path/to/test.dcm');
      // expect(series).toBeTruthy();
    });
  });

  describe('DicomMetadata', () => {
    it('reads metadata from file', () => {
      // Note: requires test DICOM file
      // const metadata = DicomMetadata.fromFile('/path/to/test.dcm');
      // expect(metadata.modality).toBe('MR');
    });

    it('detects contrast from description', () => {
      // Test with mock data if possible
    });
  });
});
```

### 7.3 E2E Tests

```typescript
// test/e2e.test.ts

import { describe, it, expect } from 'vitest';
import { convertDirectory, ConvertManager } from '../index.js';
import * as fs from 'fs';
import * as path from 'path';

describe('E2E Conversion', () => {
  const testInputDir = process.env.TEST_DICOM_DIR;
  const testOutputDir = path.join(__dirname, 'output');

  it('converts a study directory', async () => {
    if (!testInputDir) {
      console.log('Skipping E2E test - TEST_DICOM_DIR not set');
      return;
    }

    const result = await convertDirectory(testInputDir, testOutputDir);

    expect(result.totalFiles).toBeGreaterThan(0);
    expect(result.successful + result.failed).toBe(result.totalSeries);
  });

  it('reports progress during conversion', async () => {
    if (!testInputDir) return;

    const manager = new ConvertManager();
    const progressEvents: any[] = [];

    const result = await manager.processDirectoryWithProgress(
      testInputDir,
      testOutputDir,
      (progress) => progressEvents.push(progress)
    );

    expect(progressEvents.length).toBeGreaterThan(0);
    expect(progressEvents[0].phase).toBe('scanning');
  });
});
```

---

## 8. Migration Path from Current Implementation

### 8.1 Phase 1: Fix Current Issues (P0)

1. **Add missing fields to JsDicomMetadata**:
   - `image_type: Vec<String>`
   - `dti_diffusion_directions: Option<i32>`

2. **Fix type alignment with index.d.ts**:
   - Update TypeScript definitions to match Rust implementation
   - Ensure camelCase ↔ snake_case mapping is consistent

### 8.2 Phase 2: API Enhancements (P1)

1. **Add convenience functions**:
   - `readDicomMetadata(path)` - sync wrapper
   - `identifySeriesType(path)` - async wrapper
   - `isDcm2niixAvailable()` - check external dependency

2. **Add serialization**:
   - `toJSON()` methods on DicomMetadata and StudyConversionResult

### 8.3 Phase 3: Advanced Features (P2)

1. **Progress reporting**:
   - Implement `processDirectoryWithProgress()`
   - Add `ConversionProgress` struct

2. **Batch operations**:
   - `identifyMultipleSeries()` for parallel identification

3. **Configuration**:
   - `setParallelism()` / `getParallelism()`

---

## 9. File Changes Summary

### New Files

| File | Purpose |
|------|---------|
| `src/node/enums.rs` | Enum constant exports |
| `src/node/error.rs` | Error types and mapping |
| `src/node/progress.rs` | Progress reporting structs |

### Modified Files

| File | Changes |
|------|---------|
| `src/node/mod.rs` | Add missing fields, new methods, module organization |
| `index.d.ts` | Align with Rust implementation, add new types |
| `package.json` | Add test scripts, update dependencies |

### Build Artifacts

| File | Platform |
|------|----------|
| `dicom2nii.win32-x64-msvc.node` | Windows x64 |
| `dicom2nii.linux-x64-gnu.node` | Linux x64 |
| `dicom2nii.darwin-x64.node` | macOS Intel |
| `dicom2nii.darwin-arm64.node` | macOS Apple Silicon |

---

## 10. API Comparison: Python vs Node.js

| Feature | Python (PyO3) | Node.js (NAPI-RS) |
|---------|---------------|-------------------|
| Enum Classes | ✅ `PyModalityEnum.CT` | ✅ `Modality.CT` (string const) |
| Metadata Read | ✅ Sync | ✅ Sync |
| Directory Convert | ✅ Sync | ✅ Async (Promise) |
| Progress Callback | ❌ Not impl | ✅ Planned |
| Error Types | ✅ Python exceptions | ✅ Typed JS errors |
| JSON Serialization | ❌ Use `__dict__` | ✅ `toJSON()` method |
| Batch Operations | ❌ Not impl | ✅ Planned |

---

## 11. Success Criteria

### Functional Requirements

- [ ] All existing TypeScript definitions have working implementations
- [ ] DicomMetadata includes all 21+ fields
- [ ] ConvertManager async methods work correctly
- [ ] Error handling provides meaningful messages
- [ ] Cross-platform builds succeed (Win, Linux, macOS)

### Performance Requirements

- [ ] Async operations don't block Node.js event loop
- [ ] Memory usage comparable to Python bindings
- [ ] Native performance (no interpreted overhead)

### Quality Requirements

- [ ] All Rust tests pass (`cargo test --features node`)
- [ ] All Vitest tests pass (`npm test`)
- [ ] TypeScript types are accurate and complete
- [ ] Documentation includes usage examples

---

## 12. Implementation Priority

| Priority | Task | Effort |
|----------|------|--------|
| P0 | Fix missing fields in JsDicomMetadata | 1h |
| P0 | Verify build on Windows | 1h |
| P1 | Add convenience functions | 2h |
| P1 | Add toJSON() serialization | 1h |
| P1 | Add error type mapping | 2h |
| P2 | Progress reporting | 4h |
| P2 | Batch operations | 2h |
| P2 | Vitest integration tests | 2h |

**Total Estimated Effort**: ~15 hours
