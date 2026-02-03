# DICOM2NII 三專案整合設計

## 目標

將三個 DICOM 處理專案整合為一個統一的高性能醫學影像處理工具，支援：
- **Python** (PyO3 綁定)
- **JavaScript/Node.js** (NAPI-RS 或 WASM)
- **CLI** (Rust 原生 + Python)

---

## 來源專案

| 專案 | 位置 | 特色 |
|------|-----|-----|
| 主專案 | `claude-evaluate-pyo3-rust-Chiqg` | Python 策略模式基礎 |
| Rust 遷移 | `dicom2nii-rust-migration-qGtG7` | 高性能 Rust 核心 |
| CLI 整合 | `claud-eintegrate-dicom-cli-K3AGz` | Orthanc PACS + MinIO + 6 CLI 命令 |

---

## 目標架構

```
dicom2nii-unified/
├── Cargo.toml                    # Workspace config
├── pyproject.toml                # Python (maturin)
├── package.json                  # Node.js (napi-rs)
│
├── rust/
│   └── dicom2nii-rs/
│       ├── Cargo.toml            # 多 crate-type
│       └── src/
│           ├── lib.rs            # 核心庫
│           ├── config/
│           │   ├── enums.rs      # 統一枚舉 (300+)
│           │   └── settings.rs
│           ├── dicom/
│           │   ├── reader.rs
│           │   └── metadata.rs
│           ├── strategies/
│           │   └── mr/           # 16 MR 策略
│           ├── manager/
│           │   ├── convert_manager.rs
│           │   └── series_organizer.rs
│           ├── nifti/
│           │   └── converter.rs
│           ├── python/           # PyO3 bindings
│           │   ├── mod.rs
│           │   └── bindings.rs
│           └── node/             # NAPI-RS bindings (新增)
│               ├── mod.rs
│               └── bindings.rs
│
├── python/                       # Python 包
│   └── src/dicom2nii/
│       ├── __init__.py
│       ├── _native.pyi           # 類型提示
│       ├── cli/                  # 6 命令
│       ├── core/
│       ├── processing/           # Python fallback
│       ├── download/             # Orthanc PACS
│       └── upload/               # MinIO/S3 + SQL
│
├── node/                         # Node.js 包 (新增)
│   ├── index.js
│   ├── index.d.ts
│   └── native.node              # 編譯產物
│
└── wasm/                         # WASM 包 (可選)
    ├── pkg/
    └── src/lib.rs
```

---

## JavaScript 整合方案

### 方案 A：NAPI-RS (推薦)

**優點**：原生性能、直接調用 Rust、成熟生態

**Cargo.toml 配置**：
```toml
[lib]
crate-type = ["cdylib", "rlib", "staticlib"]

[dependencies]
napi = { version = "2.16", features = ["async", "napi8"] }
napi-derive = "2.16"

[features]
default = []
python = ["pyo3"]
node = ["napi", "napi-derive"]
```

**Rust 綁定範例** (`src/node/mod.rs`)：
```rust
#[cfg(feature = "node")]
use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi]
pub struct DicomMetadata {
    inner: crate::dicom::DicomMetadata,
}

#[napi]
impl DicomMetadata {
    #[napi(getter)]
    pub fn patient_id(&self) -> Option<String> {
        self.inner.patient_id.clone()
    }

    #[napi(getter)]
    pub fn modality(&self) -> Option<String> {
        self.inner.modality.clone()
    }
}

#[napi]
pub fn read_dicom_metadata(path: String) -> Result<DicomMetadata> {
    let inner = crate::dicom::DicomReader::read_metadata(&path)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(DicomMetadata { inner })
}

#[napi]
pub async fn convert_directory(
    input_dir: String,
    output_dir: String,
    workers: Option<u32>,
) -> Result<ConversionResult> {
    // 非同步轉換
}
```

**Node.js 使用範例**：
```javascript
const { readDicomMetadata, convertDirectory } = require('dicom2nii');

// 讀取 DICOM 元資料
const metadata = readDicomMetadata('/path/to/dicom/file.dcm');
console.log(metadata.patientId, metadata.modality);

// 轉換目錄
const result = await convertDirectory('/input', '/output', 4);
console.log(`Converted ${result.successCount} series`);
```

### 方案 B：WebAssembly (瀏覽器支援)

**優點**：瀏覽器運行、跨平台

**限制**：無檔案系統直接存取、需透過 ArrayBuffer

**wasm-bindgen 配置**：
```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"
web-sys = { version = "0.3", features = ["console"] }
```

**使用範例**：
```javascript
import init, { parseDicomBuffer, identifySeries } from 'dicom2nii-wasm';

await init();

// 從 ArrayBuffer 解析 DICOM
const response = await fetch('/dicom/file.dcm');
const buffer = await response.arrayBuffer();
const metadata = parseDicomBuffer(new Uint8Array(buffer));

// 識別序列類型
const seriesType = identifySeries(metadata);
console.log(seriesType); // "T1_AXI", "DWI1000", etc.
```

---

## 任務清單

### 階段 1：專案結構設置 (P0)

| # | 任務 | 說明 |
|---|------|-----|
| 1.1 | 創建 workspace Cargo.toml | 包含 rust/dicom2nii-rs |
| 1.2 | 複製 Rust 程式碼 | 從 rust-migration 專案 |
| 1.3 | 複製 Python CLI 模組 | 從 cli-integration 專案 |
| 1.4 | 更新 pyproject.toml | maturin 構建 |
| 1.5 | 創建 package.json | napi-rs 構建 |
| 1.6 | 更新 .gitignore | Rust + Node 產物 |

### 階段 2：Rust 策略補全 (P0)

| # | 任務 | 狀態 |
|---|------|-----|
| 2.1 | T1ProcessingStrategy | ✅ 已完成 |
| 2.2 | DwiProcessingStrategy | ✅ 已完成 |
| 2.3 | AdcProcessingStrategy | ✅ 已完成 |
| 2.4 | T2ProcessingStrategy | ⬜ 待實現 |
| 2.5 | SWANProcessingStrategy | ⬜ 待實現 |
| 2.6 | MRAProcessingStrategy (4策略) | ✅ 已完成 |
| 2.7 | ASL/DSC/DTI/CVR/Resting | ⬜ 待實現 |

### 階段 3：PyO3 Bindings (P0)

| # | 任務 |
|---|------|
| 3.1 | 創建 python/mod.rs |
| 3.2 | 綁定枚舉類型 |
| 3.3 | 綁定 DicomMetadata |
| 3.4 | 綁定 ConvertManager |
| 3.5 | 創建 _native.pyi 類型提示 |

### 階段 4：NAPI-RS Bindings (P1) - 新增

| # | 任務 |
|---|------|
| 4.1 | 創建 node/mod.rs |
| 4.2 | 綁定核心類型 (DicomMetadata, ConversionResult) |
| 4.3 | 綁定 async 函數 (convertDirectory) |
| 4.4 | 創建 index.d.ts 類型定義 |
| 4.5 | 設置 napi build 流程 |

### 階段 5：WASM 支援 (P2) - 可選

| # | 任務 |
|---|------|
| 5.1 | 創建 wasm/src/lib.rs |
| 5.2 | 綁定 buffer 處理函數 |
| 5.3 | wasm-pack build 配置 |

### 階段 6：Python 整合層 (P1)

| # | 任務 |
|---|------|
| 6.1 | 更新 __init__.py (fallback 邏輯) |
| 6.2 | 混合 ConvertManager |
| 6.3 | 整合 CLI 6 命令 |
| 6.4 | 保留 Orthanc/MinIO 功能 |

### 階段 7：測試與驗證 (P1)

| # | 任務 |
|---|------|
| 7.1 | Rust 單元測試 |
| 7.2 | Python 集成測試 |
| 7.3 | Node.js 集成測試 |
| 7.4 | 一致性測試 (跨語言結果對比) |

### 階段 8：文檔與發布 (P2)

| # | 任務 |
|---|------|
| 8.1 | 更新 README.md (多語言使用說明) |
| 8.2 | 更新 CLAUDE.md |
| 8.3 | npm publish 配置 |
| 8.4 | PyPI publish 配置 |
| 8.5 | CI/CD (GitHub Actions) |

---

## 關鍵配置檔案

### Cargo.toml (多目標)

```toml
[package]
name = "dicom2nii"
version = "3.0.0"
edition = "2021"

[lib]
name = "dicom2nii"
crate-type = ["cdylib", "rlib", "staticlib"]

[dependencies]
# 核心
dicom = "0.7"
nifti = "0.16"
rayon = "1.10"
serde = { version = "1.0", features = ["derive"] }
regex = "1.10"
anyhow = "1.0"

# Python (可選)
pyo3 = { version = "0.22", features = ["extension-module", "abi3-py39"], optional = true }

# Node.js (可選)
napi = { version = "2.16", features = ["async", "napi8"], optional = true }
napi-derive = { version = "2.16", optional = true }

# WASM (可選)
wasm-bindgen = { version = "0.2", optional = true }

[features]
default = []
python = ["pyo3"]
node = ["napi", "napi-derive"]
wasm = ["wasm-bindgen"]

[profile.release]
lto = true
opt-level = 3
```

### pyproject.toml

```toml
[build-system]
requires = ["maturin>=1.4,<2.0"]
build-backend = "maturin"

[project]
name = "dicom2nii"
version = "3.0.0"

[tool.maturin]
features = ["python"]
python-source = "python"
module-name = "dicom2nii._native"
manifest-path = "rust/dicom2nii-rs/Cargo.toml"
```

### package.json

```json
{
  "name": "dicom2nii",
  "version": "3.0.0",
  "main": "index.js",
  "types": "index.d.ts",
  "napi": {
    "name": "dicom2nii",
    "triples": {
      "defaults": true,
      "additional": [
        "x86_64-unknown-linux-musl",
        "aarch64-apple-darwin",
        "aarch64-unknown-linux-gnu"
      ]
    }
  },
  "scripts": {
    "build": "napi build --platform --release",
    "build:debug": "napi build --platform"
  },
  "devDependencies": {
    "@napi-rs/cli": "^2.18.0"
  }
}
```

---

## API 設計

### Python API

```python
from dicom2nii import ConvertManager, DicomMetadata, is_native

# 檢查是否使用 Rust
if is_native():
    print("Using Rust acceleration")

# 讀取 DICOM
metadata = DicomMetadata.from_file("/path/to/file.dcm")
print(metadata.patient_id, metadata.modality)

# 轉換目錄
manager = ConvertManager(
    input_path="/input",
    output_dicom_path="/output_dicom",
    output_nifti_path="/output_nifti",
    workers=4
)
result = manager.run()
```

### Node.js API

```javascript
const dicom2nii = require('dicom2nii');

// 讀取 DICOM
const metadata = dicom2nii.readDicomMetadata('/path/to/file.dcm');
console.log(metadata.patientId, metadata.modality);

// 轉換目錄 (async)
const result = await dicom2nii.convertDirectory({
  inputPath: '/input',
  outputDicomPath: '/output_dicom',
  outputNiftiPath: '/output_nifti',
  workers: 4
});
console.log(`Success: ${result.successCount}, Failed: ${result.failedCount}`);
```

### TypeScript 類型定義

```typescript
// index.d.ts
export interface DicomMetadata {
  patientId?: string;
  studyDate?: string;
  modality?: string;
  seriesDescription?: string;
  imageOrientation?: [number, number, number, number, number, number];
}

export interface ConversionResult {
  successCount: number;
  failedCount: number;
  series: SeriesResult[];
}

export interface ConvertOptions {
  inputPath: string;
  outputDicomPath?: string;
  outputNiftiPath?: string;
  workers?: number;
}

export function readDicomMetadata(path: string): DicomMetadata;
export function identifySeries(metadata: DicomMetadata): string;
export function convertDirectory(options: ConvertOptions): Promise<ConversionResult>;
```

---

## 構建命令

### Python (maturin)
```bash
# 開發構建
maturin develop --features python

# 發布構建
maturin build --release --features python
```

### Node.js (napi-rs)
```bash
# 安裝 CLI
npm install -g @napi-rs/cli

# 構建
napi build --platform --release --features node

# 發布到 npm
npm publish
```

### WASM
```bash
wasm-pack build --target web --features wasm
```

---

## 驗證計劃

1. **Python 構建**: `maturin develop` 成功
2. **Python 導入**: `from dicom2nii import ConvertManager` 成功
3. **Node 構建**: `napi build` 成功
4. **Node 導入**: `require('dicom2nii')` 成功
5. **CLI 驗證**: `dicom2nii convert --help` 顯示 6 命令
6. **功能驗證**: 轉換測試 DICOM 目錄
7. **跨語言一致性**: Python 與 Node 結果相同
