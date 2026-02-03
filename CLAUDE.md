# CLAUDE.md

## Project Overview

**Project Name**: dicom2nii
**Purpose**: DICOM medical imaging to NIfTI format conversion with intelligent MR/CT series classification and renaming
**Architecture**: Rust core library with Python (PyO3) and Node.js (NAPI-RS) bindings
**Tech Stack**:
- **Rust**: Core processing engine (dicom, nifti, rayon)
- **Python 3.11**: CLI, strategies, Orthanc/MinIO integration (pydicom, nibabel, SimpleITK)
- **Node.js**: NAPI-RS bindings for JavaScript/TypeScript applications
- **External**: dcm2niix in PATH

## Development Commands

### Python Development
```bash
# Install dependencies
uv sync

# Build with Rust acceleration (development)
uv run maturin develop --features python

# Build release wheel
uv run maturin build --release --features python

# Run conversion pipeline
python main.py --input_dicom <path> --output_dicom <path> --output_nifti <path> --work 4

# Alternative entry point
python -m python.dicom2nii.main
```

### Rust Development
```bash
# Build library
cargo build --release

# Run tests
cargo test

# Format and lint
cargo fmt
cargo clippy -- -D warnings

# Build CLI
cargo build --release --bin dicom2nii
```

### Node.js Development
```bash
# Install dependencies
npm install

# Build native module (development)
napi build --platform

# Build native module (release)
napi build --platform --release --features node

# Run tests
npm test
```

### Git Workflow
```bash
git checkout -b feature/[name]
git commit -m "type(scope): description"
# Types: feat, fix, refactor, docs, test
```

## Scripts Directory Structure

```
scripts/
├── build/
│   ├── build-python.sh / build-python.ps1    # Python + maturin build
│   ├── build-rust.sh / build-rust.ps1        # Rust library build
│   ├── build-node.sh / build-node.ps1        # Node.js NAPI-RS build
│   └── build-all.sh / build-all.ps1          # Full project build
├── test/
│   ├── test-python.sh / test-python.ps1      # pytest
│   ├── test-rust.sh / test-rust.ps1          # cargo test
│   ├── test-node.sh / test-node.ps1          # vitest/jest
│   └── test-all.sh / test-all.ps1            # All tests
├── lint/
│   ├── lint-python.sh / lint-python.ps1      # ruff + pyright
│   ├── lint-rust.sh / lint-rust.ps1          # cargo clippy + fmt
│   └── lint-all.sh / lint-all.ps1            # All linters
└── ci/
    ├── ci-check.sh / ci-check.ps1            # Pre-commit checks
    └── ci-release.sh / ci-release.ps1        # Release pipeline
```

## Verification Commands

**Core Principle**: Execute verification after every modification

### Python Verification
```bash
# Type checking
uvx pyright python/

# Lint & Format
uvx ruff check python/ --fix
uvx ruff format python/

# Tests
uv run pytest
```

### Rust Verification
```bash
# Format
cargo fmt --check

# Lint
cargo clippy -- -D warnings

# Tests
cargo test

# Build check
cargo build --release
```

### Node.js Verification
```bash
# Lint
npm run lint

# Type check
npm run typecheck

# Tests
npm test
```

### Verification Checklist
- [ ] Python: No type errors (pyright)
- [ ] Python: No lint warnings (ruff)
- [ ] Rust: No clippy warnings
- [ ] Rust: Formatted (cargo fmt)
- [ ] Rust: All tests pass
- [ ] Node.js: No lint errors
- [ ] Cross-language: Consistent results

## Anti-Patterns & Learnings

**Living Document Rule**: Record errors immediately when Claude makes mistakes

### Error Behavior Log
| Date | Error Behavior | Correct Approach |
|------|----------------|------------------|
| 2026-02-03 | T1 pattern only matches `".*(T1).*"` - missed FSPGR/SPGR series | Python uses different patterns: 3D=`".*(T1\|AX\|COR\|SAG).*"` (broad), 2D=`".*(T1).*"` (strict). Always read Python `dicom_rename_mr.py` first |
| 2026-02-03 | `is_bravo()` checks series_description for FSPGR | Only check `pulse_sequence_name` (GE private tag 0x19,0x109C), not series_description. Follow Python `get_bravo()` logic exactly |
| 2026-02-03 | Implementing Rust strategy without reading Python reference | Always read `python/dicom2nii/convert/dicom_rename_mr.py` to understand original matching logic before implementing Rust equivalent |
| 2026-02-03 | Rust regex with look-around `(?<!e)(ADC)` | Rust regex crate doesn't support look-around; use simple pattern + exclusion in helper function |
| 2026-02-03 | Using `openjp2` crate on Windows | Use `openjpeg-sys` feature instead (openjp2 uses POSIX `posix_memalign` unavailable on Windows/mingw) |
| 2026-02-03 | Manual `impl Default` for struct with all Option/Vec fields | Use `#[derive(Default)]` instead |
| 2026-02-03 | `pub fn default()` method instead of trait | Implement `impl Default for Type` trait properly |
| 2026-02-03 | Function with 8+ arguments | Create context struct to group related parameters |
| 2026-02-03 | Manual range check `if x >= min && x <= max` | Use `(min..=max).contains(&x)` |
| 2026-02-03 | Unicode box-drawing in doc comment code block | Use ` ```text` instead of ` ``` ` for non-code examples |
| 2026-02-03 | Path string comparison in tests `/output/foo` | Use `Path::join()` for cross-platform compatibility |
| 2026-02-03 | `wtr.write_record(&[...])` with unnecessary borrow | Remove `&` - `wtr.write_record([...])` is sufficient |
| 2026-02-03 | Using `.min().max()` for clamping | Use `.clamp(min, max)` instead |
| 2026-02-03 | Build script expects global `maturin` command, suggests `pip install maturin` | Use `uv run maturin` instead; maturin is a dev dependency accessed via `uv sync --all-extras` |
| 2026-02-03 | T2 FLAIR `is_t2_flair()` uses TR range (5990-10000) which Python doesn't check | Python T2 get_flair() only checks: `TE >= 80` + `Inversion Time exists` → FLAIR. Don't add TR threshold for T2 FLAIR |
| 2026-02-03 | DWI strategy adds `synthseg_DWI0_original_DWI` transformation when `is_original()` is true | Python DWI strategy returns `DWI0`/`DWI1000` directly without any synthseg transformation. The enum exists but is NOT used in Python `DwiProcessingStrategy` |

### Prohibited Actions
- Use `pip install` (use `uv add` instead)
- Develop directly on master branch
- Skip type checking
- Modify `config.py` enum without updating corresponding strategy
- Skip Rust clippy warnings
- Use `npm install -g` for project dependencies
- Use Rust regex look-around syntax (not supported)
- Use `openjp2` crate on Windows (use `openjpeg-sys` feature)
- Write platform-specific path tests with string comparison
- Implement Rust strategy without first reading Python `dicom_rename_mr.py` reference
- Modify Python strategy matching logic in Rust without explicit user approval
- Check `series_description` in `is_bravo()`/`is_cube()` (must use `pulse_sequence_name` only)
- Expect dev dependencies (maturin, pytest, ruff) to be globally installed (use `uv run <tool>` or `uvx <tool>`)
- Add enum transformations in Rust that don't exist in Python (e.g., DWI0 → synthseg_DWI0_original_DWI)

## Architecture

### Multi-Language Architecture
```
dicom2nii/
├── Cargo.toml                # Workspace config
├── pyproject.toml            # Python (maturin)
├── package.json              # Node.js (napi-rs)
│
├── rust/dicom2nii-rs/        # Rust core library
│   └── src/
│       ├── lib.rs            # Core library entry
│       ├── config/           # Enums, settings
│       ├── dicom/            # DICOM reader, metadata
│       ├── strategies/       # MR processing strategies
│       ├── manager/          # ConvertManager
│       ├── nifti/            # NIfTI converter
│       └── python/           # PyO3 bindings (feature)
│       └── node/             # NAPI-RS bindings (feature)
│
├── python/                   # Python package
│   └── dicom2nii/
│       ├── __init__.py       # Native/fallback loader
│       ├── _native.pyi       # Type hints for Rust
│       ├── cli/              # 6 CLI commands
│       ├── convert/          # Strategy implementations
│       ├── download/         # Orthanc PACS integration
│       └── upload/           # MinIO/S3 + SQL
│
└── node/                     # Node.js package
    ├── index.js              # Entry point
    ├── index.d.ts            # TypeScript definitions
    └── native.node           # Compiled binary
```

### Strategy Pattern (Python)
```
ProcessingStrategy (abstract)
└── SeriesProcessingStrategy (abstract)
    ├── ModalityProcessingStrategy (CT/MR)
    ├── ImageOrientationProcessingStrategy (SAG/COR/AXI)
    ├── ContrastProcessingStrategy (CE/NE)
    ├── MRAcquisitionTypeProcessingStrategy (2D/3D)
    ├── MRRenameSeriesProcessingStrategy -> 20+ strategies
    └── CTRenameSeriesProcessingStrategy
```

### Key Files
| File | Purpose |
|------|---------|
| `rust/dicom2nii-rs/src/lib.rs` | Rust core library entry |
| `rust/dicom2nii-rs/src/config/enums.rs` | Rust enum definitions |
| `rust/dicom2nii-rs/src/strategies/` | Rust strategy implementations |
| `python/dicom2nii/convert/base.py` | Python abstract strategy base |
| `python/dicom2nii/convert/config.py` | Python enum definitions (300+ values) |
| `python/dicom2nii/convert/dicom_rename_mr.py` | Python MR strategies + ConvertManager |

### Pipeline
1. **MR Rename** -> 2. **Post-process** -> 3. **List DICOM** -> 4. **Convert NIfTI**

### Adding New Series Types

**Python**:
1. Add enum to `config.py`
2. Create strategy in `dicom_rename_mr.py`
3. Implement `process()` method
4. Register in `ConvertManager`

**Rust**:
1. Add enum variant to `config/enums.rs`
2. Create strategy in `strategies/mr/`
3. Implement `SeriesProcessor` trait
4. Register in `manager/convert_manager.rs`

### Enums
- `ModalityEnum`: CT, MR
- `MRSeriesRenameEnum`: CVR, RESTING, DSC_RAW, DTI32D, DWI, SWAN, etc.
- `T1SeriesRenameEnum` / `T2SeriesRenameEnum`: T1/T2 with plane + contrast
- `ImageOrientationEnum`: SAG, AXI, COR (+r suffix for reformatted)
- `ContrastEnum`: CE, NE

## Concurrency

- **Python**: `ProcessPoolExecutor` via `--work` flag (default: 4)
- **Rust**: `rayon` parallel iterators with `num_cpus` detection

## Error Handling

### Common Rust Clippy Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `clippy::invalid_regex` | Regex with look-around `(?<!...)` or `(?!...)` | Remove look-around, use helper function for exclusion logic |
| `clippy::derivable_impls` | Manual `impl Default` when all fields have Default | Add `#[derive(Default)]`, use `#[default]` on enum variant |
| `clippy::should_implement_trait` | `pub fn default()` method | Rename or implement `Default` trait |
| `clippy::too_many_arguments` | Function with >7 arguments | Create context/config struct |
| `clippy::manual_range_contains` | `x >= min && x <= max` | Use `(min..=max).contains(&x)` |
| `clippy::needless_borrows_for_generic_args` | `&[]` where `[]` suffices | Remove unnecessary `&` |
| `clippy::manual_clamp` | `.min(x).max(y)` | Use `.clamp(min, max)` |

### Common Build Errors on Windows

| Error | Cause | Solution |
|-------|-------|----------|
| `undefined reference to posix_memalign` | openjp2 uses POSIX function | Use `openjpeg-sys` feature in Cargo.toml |
| `requires Rust 2024 edition` | rav1e/AVIF codec dependencies | Disable `pixeldata` feature, use `inventory-registry` only |
| Doctest with Unicode characters | Box-drawing chars in ` ``` ` blocks | Use ` ```text` for non-code blocks |

### Debugging Commands
```bash
# Check clippy with all warnings as errors
cargo clippy -- -D warnings

# Verbose build to see linker errors
cargo build -vv

# Check specific crate
cargo clippy -p dicom2nii -- -D warnings
```

## Build Targets

### Cargo Features
```toml
[features]
default = []
python = ["pyo3"]     # PyO3 bindings
node = ["napi", "napi-derive"]  # NAPI-RS bindings
```

### Build Commands
```bash
# Rust library only
cargo build --release

# Python wheel
uv run maturin build --release --features python

# Node.js native module
napi build --platform --release --features node
```
