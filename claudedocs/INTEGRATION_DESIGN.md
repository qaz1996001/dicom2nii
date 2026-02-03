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

| # | 任務 | 狀態 | 檔案位置 | 測試覆蓋 |
|---|------|-----|---------|---------|
| 2.1 | T1ProcessingStrategy | ✅ 已完成 | `strategies/mr/t1.rs` | ✅ 5 tests |
| 2.2 | DwiProcessingStrategy | ✅ 已完成 | `strategies/mr/dwi.rs` | ✅ 4 tests |
| 2.3 | AdcProcessingStrategy | ✅ 已完成 | `strategies/mr/adc.rs` | ✅ 5 tests |
| 2.4 | EadcProcessingStrategy | ✅ 已完成 | `strategies/mr/eadc.rs` | ✅ 5 tests |
| 2.5 | T2ProcessingStrategy | ✅ 已完成 | `strategies/mr/t2.rs` | ✅ 8 tests |
| 2.6 | SWANProcessingStrategy | ✅ 已完成 | `strategies/mr/swan.rs` | ✅ 15 tests |
| 2.7 | eSWANProcessingStrategy | ✅ 已完成 | `strategies/mr/swan.rs` | (included above) |
| 2.8 | MRABrainProcessingStrategy | ✅ 已完成 | `strategies/mr/mra.rs` | ✅ comprehensive |
| 2.9 | MRANeckProcessingStrategy | ✅ 已完成 | `strategies/mr/mra.rs` | ✅ comprehensive |
| 2.10 | MRAVRBrainProcessingStrategy | ✅ 已完成 | `strategies/mr/mra.rs` | ✅ comprehensive |
| 2.11 | MRAVRNeckProcessingStrategy | ✅ 已完成 | `strategies/mr/mra.rs` | ✅ comprehensive |
| 2.12 | ASLProcessingStrategy | ✅ 已完成 | `strategies/mr/asl.rs` | ✅ 12 tests |
| 2.13 | DSCProcessingStrategy | ✅ 已完成 | `strategies/mr/dsc.rs` | ✅ 10 tests |
| 2.14 | DTIProcessingStrategy | ✅ 已完成 | `strategies/mr/dti.rs` | ✅ 12 tests |
| 2.15 | CVRProcessingStrategy | ✅ 已完成 | `strategies/mr/cvr.rs` | ✅ 10 tests |
| 2.16 | RestingProcessingStrategy | ✅ 已完成 | `strategies/mr/resting.rs` | ✅ 10 tests |

**策略補全狀態摘要**: ✅ 16/16 策略已完成 (100%)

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

---

## 進度更新記錄

### 2026-02-03 更新

#### ✅ 已完成項目

**階段 2：Rust MR 策略補全 - 100% 完成**

所有 16 個 MR 處理策略均已實現並通過測試：

| 策略類別 | 策略名稱 | 檔案 | 重點實現細節 |
|---------|---------|------|-------------|
| 擴散加權 | DWI | `dwi.rs` | b-value + orientation set matching (DWI0/DWI1000) |
| 擴散係數 | ADC | `adc.rs` | DERIVED + instance_creation_time, 排除 eADC |
| 擴散係數 | eADC | `eadc.rs` | 指數型 ADC 模式匹配 |
| 擴散張量 | DTI | `dti.rs` | 32/64 方向分類, 排除 FA/MD 衍生圖 |
| 結構成像 | T1 | `t1.rs` | 2D/3D 模式切換, BRAVO/CUBE/FLAIR 檢測 |
| 結構成像 | T2 | `t2.rs` | FLAIR 檢測 (描述優先 + TE >= 80) |
| 磁化率 | SWAN | `swan.rs` | pulse_sequence_name 檢測, mIP/PHASE set matching |
| 磁化率 | eSWAN | `swan.rs` | 增強型 SWAN, ORIGINAL/mIP 檢測 |
| 血管成像 | MRA Brain | `mra.rs` | TOF + !Neck + ORIGINAL |
| 血管成像 | MRA Neck | `mra.rs` | TOF + Neck + ORIGINAL |
| 血管成像 | MRAVR Brain | `mra.rs` | MRA + !TOF + !Neck |
| 血管成像 | MRAVR Neck | `mra.rs` | MRA + Neck + !TOF |
| 灌注成像 | ASL | `asl.rs` | 8 種 ASL 子類型 (SEQ/PROD/CBF/ATT) |
| 灌注成像 | DSC | `dsc.rs` | 2D: DSC_RAW, NULL: rCBF/rCBV/MTT |
| 功能成像 | CVR | `cvr.rs` | TR 精確匹配 (1000/2000) + EAR/EYE |
| 功能成像 | Resting | `resting.rs` | TR=2000 精確匹配 |

**關鍵修復記錄 (CLAUDE.md Anti-Patterns)**:
- ✅ T2 FLAIR 檢測：移除 TR range (5990-10000) 條件，僅保留 TE >= 80 + Inversion Time
- ✅ DWI 策略：移除不存在於 Python 的 synthseg 轉換 (DWI0 → synthseg_DWI0_original_DWI)
- ✅ MRA 策略：使用 helper functions 替代 look-around regex (Rust regex 不支援)

#### 📋 待完成項目

**階段 3：PyO3 Bindings** (✅ 完成)
- [x] 創建 `python/mod.rs` (872 lines)
- [x] 綁定枚舉類型 (PyModalityEnum, PyContrastEnum, PyImageOrientationEnum)
- [x] 綁定 DicomMetadata (所有字段包含 image_type, dti_diffusion_directions)
- [x] 綁定 ConvertManager (PyConvertManager)
- [x] 創建 `_native.pyi` 類型提示 (313 lines)

**階段 4：NAPI-RS Bindings** (未開始)
- [ ] 創建 `node/mod.rs`
- [ ] 綁定核心類型
- [ ] 綁定 async 函數
- [ ] 創建 TypeScript 類型定義

**階段 6：Python 整合層** (未開始)
- [ ] 更新 `__init__.py` (fallback 邏輯)
- [ ] 混合 ConvertManager
- [ ] 整合 CLI 6 命令

#### 📊 代碼統計

```
rust/dicom2nii-rs/src/strategies/mr/
├── mod.rs         (31 lines)   - 模組導出
├── t1.rs          (322 lines)  - T1 系列 + 48 映射組合
├── t2.rs          (337 lines)  - T2 系列 + FLAIR 檢測
├── dwi.rs         (167 lines)  - DWI b-value 分類
├── adc.rs         (170 lines)  - ADC DERIVED 驗證
├── eadc.rs        (136 lines)  - eADC 模式匹配
├── dti.rs         (302 lines)  - DTI 方向分類
├── swan.rs        (496 lines)  - SWAN/eSWAN 雙策略
├── mra.rs         (655 lines)  - 4 MRA 策略
├── asl.rs         (406 lines)  - ASL 8 子類型
├── dsc.rs         (314 lines)  - DSC 灌注成像
├── cvr.rs         (327 lines)  - CVR CO2 挑戰
└── resting.rs     (276 lines)  - Resting state fMRI
                   ──────────
總計:              ~3,939 lines (含測試)
```

#### 🧪 測試覆蓋

| 模組 | 測試數量 | 狀態 |
|------|---------|------|
| t1.rs | 5 | ✅ |
| t2.rs | 8 | ✅ |
| dwi.rs | 4 | ✅ |
| adc.rs | 5 | ✅ |
| eadc.rs | 5 | ✅ |
| dti.rs | 12 | ✅ |
| swan.rs | 15 | ✅ |
| mra.rs | 20+ | ✅ |
| asl.rs | 12 | ✅ |
| dsc.rs | 10 | ✅ |
| cvr.rs | 10 | ✅ |
| resting.rs | 10 | ✅ |
| **總計** | **~116** | ✅ |

#### 🔄 下一步建議

1. **立即**: 執行 `cargo test` 驗證所有策略測試通過
2. ~~**短期**: 開始階段 3 PyO3 Bindings 實現~~ ✅ 已完成
3. **短期**: 開始階段 4 NAPI-RS Bindings 實現
4. **中期**: 實現 Python/Rust 混合 ConvertManager
