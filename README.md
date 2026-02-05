# dicom2nii

High-performance DICOM to NIfTI converter with intelligent MR/CT series classification.

## Features

- **High-Performance Rust Core**: Native processing with PyO3 and NAPI-RS bindings
- **Multi-Language Support**: Python, Node.js, and Rust CLI interfaces
- **Intelligent Series Classification**: 20+ MR sequence types (T1, T2, DWI, ADC, SWAN, MRA, etc.)
- **Automatic Renaming**: Smart series naming based on DICOM metadata
- **Parallel Processing**: Multi-threaded conversion using rayon (Rust) / ProcessPoolExecutor (Python)
- **PACS Integration**: Orthanc DICOM server support
- **Cloud Storage**: MinIO/S3 upload capabilities

## Installation

### Python

```bash
# From PyPI (when published)
pip install dicom2nii

# From source with uv
uv sync
maturin develop --features python

# Build wheel
maturin build --release --features python
```

### Node.js

```bash
# From npm (when published)
npm install dicom2nii

# From source
npm install
napi build --platform --release --features node
```

### Rust CLI

```bash
# From crates.io (when published)
cargo install dicom2nii

# From source
cargo build --release --bin dicom2nii
```

### Prerequisites

- **dcm2niix**: Must be installed and available in PATH
  - macOS: `brew install dcm2niix`
  - Ubuntu: `apt install dcm2niix`
  - Windows: Download from [rordenlab/dcm2niix](https://github.com/rordenlab/dcm2niix/releases)

## Usage

### Python

```python
from dicom2nii import ConvertManager, DicomMetadata, is_native

# Check if using Rust acceleration
if is_native():
    print("Using Rust acceleration")

# Read DICOM metadata
metadata = DicomMetadata.from_file("/path/to/file.dcm")
print(f"Patient: {metadata.patient_id}, Modality: {metadata.modality}")

# Convert directory
manager = ConvertManager(
    input_path="/input/dicom",
    output_dicom_path="/output/dicom",
    output_nifti_path="/output/nifti",
    workers=4
)
result = manager.run()
print(f"Converted {result.success_count} series")
```

### Python CLI

```bash
# Basic conversion
python -m dicom2nii convert \
    --input /input/dicom \
    --output-dicom /output/dicom \
    --output-nifti /output/nifti \
    --workers 4

# Available commands
python -m dicom2nii --help
```

### Node.js

```javascript
const dicom2nii = require('dicom2nii');

// Read DICOM metadata
const metadata = dicom2nii.readDicomMetadata('/path/to/file.dcm');
console.log(`Patient: ${metadata.patientId}, Modality: ${metadata.modality}`);

// Convert directory (async)
const result = await dicom2nii.convertDirectory({
    inputPath: '/input/dicom',
    outputDicomPath: '/output/dicom',
    outputNiftiPath: '/output/nifti',
    workers: 4
});
console.log(`Success: ${result.successCount}, Failed: ${result.failedCount}`);
```

### TypeScript

```typescript
import { readDicomMetadata, convertDirectory, DicomMetadata, ConversionResult } from 'dicom2nii';

const metadata: DicomMetadata = readDicomMetadata('/path/to/file.dcm');

const result: ConversionResult = await convertDirectory({
    inputPath: '/input',
    outputNiftiPath: '/output',
    workers: 4
});
```

### Rust CLI

```bash
# Convert directory
dicom2nii convert \
    --input /input/dicom \
    --output-dicom /output/dicom \
    --output-nifti /output/nifti \
    --workers 4

# Show help
dicom2nii --help
```

## Configuration

### Config File Location
CLI 自動從執行檔同路徑載入 `dicom2nii.toml`，不存在則建立預設配置。

### Priority Order (優先順序)
```
CLI 參數 > 環境變數 > --config 指定檔案 > bin 同路徑 TOML > 預設值
```

### Example Configuration
```toml
[general]
default_workers = 4
log_level = "info"

[rename]
overwrite = false
dry_run = false

[convert]
overwrite = false

[convert.postprocess]
enabled = true
cleanup_small_files = true
adc_header_correction = true

[convert.thresholds]
adc = 100      # KB
dwi = 100      # KB
swan = 800     # KB
t1 = 800       # KB
t2 = 800       # KB

[download]
orthanc_url = ""           # 或 ORTHANC_URL 環境變數
concurrency = 3
series_whitelist = ["ADC", "DWI", "DWI0", "DWI1000", "SWAN", "T1BRAVO_AXI", "T2FLAIR_AXI"]
```

See `claudedocs/unified-config-design.md` for complete TOML structure.

## Supported Series Types

### MR Sequences
| Type | Description |
|------|-------------|
| T1_AXI, T1_SAG, T1_COR | T1-weighted (axial, sagittal, coronal) |
| T1_AXI_CE, T1_SAG_CE | T1-weighted with contrast |
| T2_AXI, T2_SAG, T2_COR | T2-weighted |
| T2_FLAIR | T2 FLAIR sequence |
| DWI, DWI500, DWI1000, DWI1500, DWI2000 | Diffusion-weighted imaging |
| ADC | Apparent Diffusion Coefficient |
| SWAN, SWI | Susceptibility-weighted imaging |
| MRA, TOF_MRA | MR Angiography |
| ASL, DSC, DTI | Perfusion and diffusion tensor |
| CVR, RESTING | Cerebrovascular reactivity and resting state |

### CT Types
| Type | Description |
|------|-------------|
| CT_HEAD | Head CT |
| CT_ANGIO | CT Angiography |

## Development

### Project Structure

```
dicom2nii/
├── Cargo.toml                # Rust workspace
├── pyproject.toml            # Python build config
├── package.json              # Node.js config
├── rust/dicom2nii-rs/        # Rust core library
│   └── src/
│       ├── lib.rs            # Library entry
│       ├── config/           # Enums, settings
│       ├── dicom/            # DICOM reader
│       ├── strategies/       # Processing strategies
│       ├── manager/          # ConvertManager
│       └── nifti/            # NIfTI converter
├── python/                   # Python package
│   └── dicom2nii/
│       ├── cli/              # CLI commands
│       ├── convert/          # Strategies
│       ├── download/         # Orthanc integration
│       └── upload/           # MinIO/S3
└── scripts/                  # Build/test scripts
```

### Build Commands

```bash
# Python development
uv sync
maturin develop --features python

# Rust
cargo build --release
cargo test

# Node.js
npm install
napi build --platform --release --features node
```

### Running Tests

```bash
# All tests
./scripts/test/test-all.sh    # Unix
./scripts/test/test-all.ps1   # Windows

# Individual
cargo test                     # Rust
uv run pytest                  # Python
npm test                       # Node.js
```

### Code Quality

```bash
# Rust
cargo fmt
cargo clippy -- -D warnings

# Python
uvx ruff check python/ --fix
uvx ruff format python/
uvx pyright python/

# Node.js
npm run lint
```

## API Reference

### Python API

```python
class ConvertManager:
    def __init__(
        self,
        input_path: str,
        output_dicom_path: str | None = None,
        output_nifti_path: str | None = None,
        workers: int = 4
    ) -> None: ...

    def run(self) -> ConversionResult: ...

class DicomMetadata:
    patient_id: str | None
    study_date: str | None
    modality: str | None
    series_description: str | None
    image_orientation: tuple[float, ...] | None

    @classmethod
    def from_file(cls, path: str) -> DicomMetadata: ...

def is_native() -> bool:
    """Returns True if Rust acceleration is available."""
    ...
```

### Node.js/TypeScript API

```typescript
interface DicomMetadata {
    patientId?: string;
    studyDate?: string;
    modality?: string;
    seriesDescription?: string;
    imageOrientation?: [number, number, number, number, number, number];
}

interface ConversionResult {
    successCount: number;
    failedCount: number;
    series: SeriesResult[];
}

interface ConvertOptions {
    inputPath: string;
    outputDicomPath?: string;
    outputNiftiPath?: string;
    workers?: number;
}

function readDicomMetadata(path: string): DicomMetadata;
function identifySeries(metadata: DicomMetadata): string;
function convertDirectory(options: ConvertOptions): Promise<ConversionResult>;
```

## Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make changes and add tests
4. Run verification:
   ```bash
   cargo test && cargo clippy -- -D warnings
   uvx pyright python/ && uvx ruff check python/
   npm test && npm run lint
   ```
5. Commit: `git commit -m "feat(scope): description"`
6. Push and create PR

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- [dcm2niix](https://github.com/rordenlab/dcm2niix) - DICOM to NIfTI converter
- [dicom-rs](https://github.com/Enet4/dicom-rs) - Pure Rust DICOM library
- [PyO3](https://pyo3.rs) - Rust bindings for Python
- [NAPI-RS](https://napi.rs) - Rust bindings for Node.js

### 
```bash
.\dicom2nii.exe rename -v --input E:\pipeline\sean\rename_dicom\10516407_20231215_MR_21210200091\T1BRAVO_AXI --output E:\rename_dicom


```