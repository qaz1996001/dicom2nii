# PyO3 + Rust 實作評估報告

## 專案名稱：dicom2nii
## 評估日期：2026-01-22
## 版本：v2.0.0

---

## 1. 執行摘要

### 1.1 評估結論

| 評估項目 | 建議 |
|----------|------|
| **整體可行性** | **部分採用** - 建議 Rust 用於效能關鍵模組 |
| **預期效能提升** | 2-10x (取決於模組) |
| **開發複雜度** | 中等至高 |
| **維護成本** | 增加（需要 Rust 專業知識） |
| **建議優先級** | 中等 - 效能瓶頸不在 Python 層 |

### 1.2 關鍵發現

1. **主要效能瓶頸在外部工具**：核心轉換依賴 `dcm2niix` (已是 C++ 實作)
2. **I/O 密集型操作**：大部分時間花在檔案讀寫和磁碟操作
3. **適合 Rust 的模組**：DICOM 元資料解析、正規表達式匹配、影像方向計算
4. **應保持 Python 的部分**：策略模式邏輯、API 整合、報表生成

---

## 2. 專案技術分析

### 2.1 當前架構

```
┌─────────────────────────────────────────────────────────┐
│                    CLI Interface                         │
│                   (Python - argparse)                    │
└──────────────────────────┬──────────────────────────────┘
                           │
┌──────────────────────────┴──────────────────────────────┐
│                    Manager Layer                         │
│        (ConvertManager, UploadManager, etc.)            │
│                   ★ 適合保持 Python ★                   │
└──────────────────────────┬──────────────────────────────┘
                           │
        ┌──────────────────┼──────────────────┐
        │                  │                  │
┌───────┴──────┐    ┌──────┴──────┐    ┌─────┴──────┐
│  Converters  │    │  Processing │    │   Upload   │
│   (Python)   │    │ Strategies  │    │ (Python)   │
│              │    │             │    │            │
│ ★ 呼叫外部  │    │ ★ 可部分   │    │ ★ 保持    │
│   dcm2niix ★│    │   Rust 化 ★ │    │   Python ★ │
└──────────────┘    └─────────────┘    └────────────┘
                           │
┌──────────────────────────┴──────────────────────────────┐
│                    Core Services                         │
│     DICOM 解析、正規表達式、影像方向計算                 │
│              ★ 最適合 Rust 實作 ★                       │
└─────────────────────────────────────────────────────────┘
```

### 2.2 效能關鍵區域分析

| 模組 | 操作類型 | 當前效能 | Rust 潛力 |
|------|----------|----------|-----------|
| DICOM 元資料解析 | CPU 密集 | pydicom (Python/C) | **高** - 可提升 3-5x |
| 正規表達式匹配 | CPU 密集 | re (Python) | **高** - regex crate 快 2-5x |
| 影像方向計算 | 數值計算 | numpy (C) | **低** - numpy 已優化 |
| dcm2niix 轉換 | 外部程序 | C++ 實作 | **無** - 已是最佳 |
| 檔案 I/O | I/O 密集 | Python std | **中** - async Rust 可改善 |
| S3 上傳 | 網路 I/O | boto3 | **低** - 網路受限 |

---

## 3. Rust + PyO3 優勢分析

### 3.1 效能優勢

```
┌────────────────────────────────────────────────────────┐
│                   效能提升預期                          │
├────────────────────────────────────────────────────────┤
│                                                        │
│  DICOM Tag 解析:     ████████████████░░░░  3-5x        │
│  正規表達式匹配:     ████████████████████  2-5x        │
│  字串處理:           ████████████░░░░░░░░  2-3x        │
│  影像方向計算:       ████░░░░░░░░░░░░░░░░  1.2x        │
│  檔案遍歷:           ████████░░░░░░░░░░░░  1.5-2x      │
│  dcm2niix 調用:      ░░░░░░░░░░░░░░░░░░░░  0x (外部)   │
│                                                        │
└────────────────────────────────────────────────────────┘
```

### 3.2 記憶體效能

| 指標 | Python | Rust | 改善 |
|------|--------|------|------|
| 基礎物件開銷 | ~56 bytes | ~0 bytes | 100% |
| 字串處理 | GC 管理 | 零拷貝可能 | 50-80% |
| 並行處理 | GIL 限制 | 真正並行 | 2-8x (多核) |
| 記憶體峰值 | 較高 | 可控 | 30-50% |

### 3.3 PyO3 整合優勢

```rust
// 範例：Rust 實作的 DICOM Tag 解析
use pyo3::prelude::*;

#[pyclass]
struct DicomTagParser {
    exclude_tags: HashSet<String>,
}

#[pymethods]
impl DicomTagParser {
    #[new]
    fn new(exclude_tags: Vec<String>) -> Self {
        DicomTagParser {
            exclude_tags: exclude_tags.into_iter().collect(),
        }
    }

    fn should_exclude(&self, tag: &str) -> bool {
        self.exclude_tags.contains(tag)
    }
}
```

---

## 4. 建議實作模組

### 4.1 高優先級（建議 Rust 實作）

#### 4.1.1 DICOM 序列分類引擎

**現有 Python 程式碼** (`python/src/processing/base.py:224`):
```python
class ContrastProcessingStrategy(SeriesProcessingStrategy):
    contrast_pattern = re.compile(r"(\+C|C\+)", re.IGNORECASE)

    def process(self, dicom_ds: DicomDataset) -> Union[BaseEnum, ContrastEnum]:
        # 多次正規表達式匹配和字串處理
        ...
```

**建議 Rust 實作**:
```rust
use pyo3::prelude::*;
use regex::Regex;
use once_cell::sync::Lazy;

static CONTRAST_PATTERN: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)(\+C|C\+)").unwrap());

#[pyfunction]
fn detect_contrast(series_description: &str) -> bool {
    CONTRAST_PATTERN.is_match(series_description)
}
```

**預期效能提升**: 3-5x

#### 4.1.2 MR 序列識別器

16 種 MR 序列類型的識別邏輯涉及大量正規表達式匹配：

```rust
#[pyclass]
pub struct MRSequenceClassifier {
    patterns: HashMap<SequenceType, Vec<Regex>>,
}

#[pymethods]
impl MRSequenceClassifier {
    fn classify(&self, series_desc: &str, protocol: &str) -> SequenceType {
        // 並行匹配所有模式
        self.patterns
            .par_iter()
            .find_map(|(seq_type, patterns)| {
                patterns.iter()
                    .any(|p| p.is_match(series_desc) || p.is_match(protocol))
                    .then_some(*seq_type)
            })
            .unwrap_or(SequenceType::Unknown)
    }
}
```

#### 4.1.3 影像方向計算

**現有程式碼** (`python/src/processing/base.py:166-215`):
```python
def process(self, dicom_ds: DicomDataset) -> Union[BaseEnum, ImageOrientationEnum]:
    orientation_values = np.round(image_orientation.value).astype(int)
    orientation_abs = np.abs(orientation_values)
    index_sort = np.argsort(orientation_abs)
    # ...
```

**Rust 實作**:
```rust
use ndarray::Array1;

#[pyfunction]
fn calculate_orientation(values: Vec<f64>) -> Orientation {
    let arr = Array1::from(values);
    let abs_arr = arr.mapv(|x| x.abs().round() as i32);

    let mut indices: Vec<usize> = (0..6).collect();
    indices.sort_by_key(|&i| abs_arr[i]);

    match (indices[5], indices[4]) {
        (0, 5) | (5, 0) => Orientation::Coronal,
        (1, 5) | (5, 1) => Orientation::Sagittal,
        (0, 4) | (4, 0) => Orientation::Axial,
        _ => Orientation::Unknown,
    }
}
```

### 4.2 中優先級（可選 Rust 實作）

#### 4.2.1 檔案遍歷與過濾

```rust
use walkdir::WalkDir;
use rayon::prelude::*;

#[pyfunction]
fn find_dicom_files(root: &str) -> Vec<String> {
    WalkDir::new(root)
        .into_iter()
        .par_bridge()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension() == Some("dcm".as_ref()))
        .map(|e| e.path().to_string_lossy().into_owned())
        .collect()
}
```

#### 4.2.2 NIfTI 檔案後處理

```rust
#[pyfunction]
fn filter_small_files(
    directory: &str,
    pattern: &str,
    size_limit: u64
) -> PyResult<Vec<String>> {
    let re = Regex::new(pattern)?;
    let deleted: Vec<String> = std::fs::read_dir(directory)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            re.is_match(&name) && e.metadata().map(|m| m.len() < size_limit).unwrap_or(false)
        })
        .map(|e| {
            let path = e.path();
            std::fs::remove_file(&path).ok();
            path.to_string_lossy().into_owned()
        })
        .collect();

    Ok(deleted)
}
```

### 4.3 低優先級（建議保持 Python）

| 模組 | 原因 |
|------|------|
| CLI Interface | argparse 已足夠，改寫無顯著收益 |
| Manager Layer | 主要是流程控制，Python 更易維護 |
| Upload Services | 網路 I/O 受限，boto3 生態系完善 |
| 報表生成 | pandas/openpyxl 功能強大，改寫成本高 |
| 策略模式邏輯 | 業務邏輯頻繁變動，Python 更靈活 |

---

## 5. 建議專案結構

### 5.1 混合架構

```
dicom2nii/
├── python/
│   ├── src/
│   │   ├── cli/              # 保持 Python
│   │   ├── managers/         # 保持 Python
│   │   ├── processing/       # 部分調用 Rust
│   │   ├── converters/       # 保持 Python (調用 dcm2niix)
│   │   ├── upload/           # 保持 Python
│   │   └── core/             # 部分調用 Rust
│   └── pyproject.toml
│
├── rust/                     # 新增 Rust 擴展
│   ├── src/
│   │   ├── lib.rs           # PyO3 模組入口
│   │   ├── dicom_parser.rs  # DICOM 解析
│   │   ├── sequence_classifier.rs  # 序列分類
│   │   ├── orientation.rs   # 影像方向計算
│   │   └── file_ops.rs      # 檔案操作
│   ├── Cargo.toml
│   └── pyproject.toml       # maturin 配置
│
└── tests/
    ├── python/
    └── rust/
```

### 5.2 Cargo.toml 配置

```toml
[package]
name = "dicom2nii_core"
version = "0.1.0"
edition = "2021"

[lib]
name = "dicom2nii_core"
crate-type = ["cdylib"]

[dependencies]
pyo3 = { version = "0.21", features = ["extension-module"] }
regex = "1.10"
once_cell = "1.19"
rayon = "1.10"
walkdir = "2.4"
ndarray = "0.15"

[profile.release]
lto = true
codegen-units = 1
opt-level = 3
```

### 5.3 Python 整合範例

```python
# python/src/processing/base.py
try:
    from dicom2nii_core import (
        detect_contrast,
        calculate_orientation,
        classify_mr_sequence,
    )
    RUST_AVAILABLE = True
except ImportError:
    RUST_AVAILABLE = False

class ContrastProcessingStrategy(SeriesProcessingStrategy):
    def process(self, dicom_ds: DicomDataset) -> ContrastEnum:
        series_desc = dicom_ds.get((0x08, 0x103E)).value

        if RUST_AVAILABLE:
            # 使用 Rust 加速
            has_contrast = detect_contrast(series_desc)
        else:
            # 回退到 Python 實作
            has_contrast = self.contrast_pattern.search(series_desc)

        return ContrastEnum.CE if has_contrast else ContrastEnum.NE
```

---

## 6. 實作路線圖

### Phase 1: 基礎設施 (預估工時)

```
┌─────────────────────────────────────────────────────────┐
│  Task                                    │  Complexity  │
├─────────────────────────────────────────────────────────┤
│  1. 設置 Rust 專案結構                   │     低       │
│  2. 配置 PyO3 + maturin                  │     低       │
│  3. 建立 CI/CD 流程                      │     中       │
│  4. 撰寫整合測試框架                     │     中       │
└─────────────────────────────────────────────────────────┘
```

### Phase 2: 核心模組

```
┌─────────────────────────────────────────────────────────┐
│  Module                                  │  Priority    │
├─────────────────────────────────────────────────────────┤
│  1. 正規表達式引擎 (sequence_classifier) │     高       │
│  2. 影像方向計算 (orientation)           │     高       │
│  3. DICOM Tag 過濾器                     │     中       │
│  4. 檔案遍歷優化                         │     中       │
└─────────────────────────────────────────────────────────┘
```

### Phase 3: 整合與優化

```
┌─────────────────────────────────────────────────────────┐
│  Task                                    │  Priority    │
├─────────────────────────────────────────────────────────┤
│  1. Python wrapper 實作                  │     高       │
│  2. 效能基準測試                         │     高       │
│  3. 回退機制實作                         │     中       │
│  4. 文件與範例                           │     中       │
└─────────────────────────────────────────────────────────┘
```

---

## 7. 風險評估

### 7.1 技術風險

| 風險 | 影響 | 緩解措施 |
|------|------|----------|
| PyO3 版本相容性 | 中 | 固定版本，充分測試 |
| 跨平台編譯 | 高 | 使用 maturin + GitHub Actions |
| GIL 整合問題 | 中 | 仔細管理 Rust/Python 邊界 |
| 記憶體洩漏 | 低 | Rust 的所有權系統自然防護 |

### 7.2 開發風險

| 風險 | 影響 | 緩解措施 |
|------|------|----------|
| 學習曲線 | 高 | 團隊 Rust 培訓 |
| 維護複雜度增加 | 中 | 完善文件，限制 Rust 範圍 |
| 除錯困難 | 中 | 完善日誌，單元測試 |

### 7.3 效能風險

```
┌──────────────────────────────────────────────────────────┐
│                    效能風險矩陣                           │
│                                                          │
│  影響 ↑                                                  │
│       │                                                  │
│   高  │              [跨語言開銷]                        │
│       │                                                  │
│   中  │   [資料序列化]         [GIL 爭用]                │
│       │                                                  │
│   低  │       [記憶體複製]                               │
│       │                                                  │
│       └──────────────────────────────────────────→ 可能性 │
│            低           中           高                  │
└──────────────────────────────────────────────────────────┘
```

**緩解策略**:
1. 批量處理以減少跨語言調用次數
2. 使用 `PyO3::Python::allow_threads` 釋放 GIL
3. 優先使用零拷貝資料傳遞

---

## 8. 成本效益分析

### 8.1 開發成本

| 項目 | Python 維護 | Rust 重寫 |
|------|-------------|-----------|
| 初始開發 | 0 | 高 |
| 測試撰寫 | 低 | 中 |
| CI/CD 配置 | 已有 | 需擴展 |
| 文件更新 | 低 | 中 |
| 團隊培訓 | 0 | 高 |

### 8.2 效益分析

| 指標 | 改善幅度 | 業務影響 |
|------|----------|----------|
| 處理速度 | 2-5x | 中等（瓶頸在 dcm2niix） |
| 記憶體使用 | 30-50% | 低（檔案處理為主） |
| 並行效率 | 2-8x | 高（大批量處理場景） |
| 程式碼安全 | 顯著提升 | 中（類型安全） |

### 8.3 ROI 評估

```
投資報酬評估:

場景 A: 小規模使用 (< 1000 檔案/批次)
  - 開發成本: 高
  - 效能收益: 低
  - 建議: ❌ 不建議投資

場景 B: 中規模使用 (1000-10000 檔案/批次)
  - 開發成本: 高
  - 效能收益: 中
  - 建議: ⚠️ 視團隊能力決定

場景 C: 大規模使用 (> 10000 檔案/批次)
  - 開發成本: 高
  - 效能收益: 高
  - 建議: ✅ 值得投資
```

---

## 9. 替代方案比較

### 9.1 選項比較

| 方案 | 效能提升 | 開發成本 | 維護成本 | 風險 |
|------|----------|----------|----------|------|
| **現狀維護** | 0 | 低 | 低 | 低 |
| **PyO3 + Rust** | 2-5x | 高 | 中 | 中 |
| **Cython** | 1.5-3x | 中 | 中 | 低 |
| **NumPy 優化** | 1.2-2x | 低 | 低 | 低 |
| **多進程** | 2-4x | 中 | 低 | 低 |

### 9.2 建議優先順序

1. **短期**：多進程優化 (ProcessPoolExecutor 替代 ThreadPoolExecutor)
2. **中期**：NumPy 向量化優化
3. **長期**：關鍵模組 Rust 重寫

---

## 10. 結論與建議

### 10.1 核心結論

1. **主要效能瓶頸不在 Python**
   - `dcm2niix` 已是 C++ 實作，無法透過 Rust 改善
   - 大部分時間花在 I/O 操作

2. **Rust 適用於特定模組**
   - 正規表達式密集的序列分類
   - 批量檔案處理的並行優化
   - DICOM 元資料解析

3. **成本效益考量**
   - 對於當前規模，投資報酬率有限
   - 建議先嘗試 Python 層面的優化

### 10.2 最終建議

```
推薦路徑:

┌─────────────────────────────────────────────────────────┐
│                                                         │
│  1. 保持現有 Python 架構作為主體                        │
│                          ↓                              │
│  2. 優先實作 Python 層面優化                            │
│     • ProcessPoolExecutor 多進程                        │
│     • 正規表達式預編譯快取                              │
│     • 批量處理優化                                      │
│                          ↓                              │
│  3. 若效能仍不足，選擇性引入 Rust                       │
│     • 序列分類引擎 (sequence_classifier)               │
│     • 批量檔案操作 (file_ops)                          │
│                          ↓                              │
│  4. 建立完善的回退機制                                  │
│     • Rust 不可用時自動使用 Python 實作                │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

### 10.3 如果決定採用 Rust

建議的最小可行實作範圍：

| 模組 | 函數 | 預期收益 |
|------|------|----------|
| `sequence_classifier` | `classify_mr_sequence()` | 高 |
| `sequence_classifier` | `detect_contrast()` | 中 |
| `orientation` | `calculate_orientation()` | 中 |
| `file_ops` | `find_dicom_files()` | 中 |
| `file_ops` | `filter_small_files()` | 低 |

---

## 附錄 A: 參考資源

- [PyO3 使用者指南](https://pyo3.rs/)
- [maturin 建置工具](https://github.com/PyO3/maturin)
- [Rust DICOM 生態系](https://github.com/Enet4/dicom-rs)
- [regex crate 效能](https://github.com/rust-lang/regex)

## 附錄 B: 範例程式碼

完整的 Rust 模組範例請參見 `/rust/examples/` 目錄（待建立）。

---

*報告由 Claude 生成 | 2026-01-22*
