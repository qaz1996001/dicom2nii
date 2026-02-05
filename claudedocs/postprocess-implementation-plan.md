# Rust Postprocess 實作計畫

## 📊 現況分析

### Python 原始碼位置
- `python/dicom2nii/convert/convert_nifti_postprocess.py` - NIfTI 後處理
- `python/dicom2nii/convert/dicom_rename_mr_postprocess.py` - DICOM MR 後處理

### 進度狀態: 5%
- ✅ `PostprocessSettings` 配置結構已存在 (settings.rs:361-376)
- ✅ `FileSizeThresholds` 閾值設定已存在 (settings.rs:211-238)
- ❌ Postprocess trait 未定義
- ❌ NIfTI 後處理策略未實作 (5 個)
- ❌ DICOM 後處理策略未實作 (3 個)
- ❌ PostProcessManager 未實作

---

## 🎯 實作目標

### 模組 1: NIfTI Postprocess (convert_nifti_postprocess.py)

| 策略 | 功能 | 優先級 |
|------|------|--------|
| `ADCProcessingStrategy` | ADC header 修正 + affine 複製自 DWI0 | P0 |
| `SWANProcessingStrategy` | 刪除 <800KB 檔案 + 重命名 | P1 |
| `T1ProcessingStrategy` | 刪除 <800KB 檔案 + 重命名 | P1 |
| `T2ProcessingStrategy` | 刪除 <800KB 檔案 + 重命名 | P1 |
| `DwiProcessingStrategy` | 刪除 <100KB 檔案 + 重命名 | P1 |

### 模組 2: DICOM MR Postprocess (dicom_rename_mr_postprocess.py)

| 策略 | 功能 | 優先級 |
|------|------|-----|
| `MRProcessingStrategy` | 產生 .meta/jsonlines | 不實做 |
| `MRDicomProcessingStrategy` | 修正 Age/Time 格式 | P1  |
| `ADCProcessingStrategy` | 修正 ADC DICOM 空間 header | P0  |

---

## 📁 建議目錄結構

```
rust/dicom2nii-rs/src/
├── postprocess/
│   ├── mod.rs                    # 模組入口 + PostProcessManager
│   ├── traits.rs                 # NiftiPostprocessStrategy trait
│   ├── nifti/
│   │   ├── mod.rs
│   │   ├── adc.rs               # ADC NIfTI header 修正
│   │   ├── swan.rs              # SWAN 檔案清理 + 重命名
│   │   ├── t1.rs                # T1 檔案清理 + 重命名
│   │   ├── t2.rs                # T2 檔案清理 + 重命名
│   │   └── dwi.rs               # DWI 檔案清理 + 重命名
│   └── dicom/
│       ├── mod.rs
│       ├── mr_metadata.rs       # DICOM metadata jsonlines 產生
│       ├── age_time_fix.rs      # Age/Time 格式修正
│       └── adc_header.rs        # ADC DICOM header 修正
```

---

## 🔧 Phase 1: 基礎架構 (traits.rs)

### 1.1 NIfTI Postprocess Trait

```rust
pub trait NiftiPostprocessStrategy: Send + Sync {
    fn name(&self) -> &'static str;
    fn pattern(&self) -> &regex::Regex;
    fn suffix_pattern(&self) -> &regex::Regex;
    fn file_size_threshold(&self) -> u64;

    fn process(&self, study_path: &Path) -> Result<()>;
    fn del_file(&self, study_path: &Path) -> Result<()>;
    fn rename_file(&self, study_path: &Path) -> Result<()>;
}
```

### 1.2 DICOM Postprocess Trait

```rust
pub trait DicomPostprocessStrategy: Send + Sync {
    fn name(&self) -> &'static str;
    fn process(&self, study_path: &Path) -> Result<()>;
}
```

### 1.3 常數定義

```rust
pub const CHAR_OFFSET: u8 = 95;  // 'a'(97) - 95 = 2, 'b'(98) - 95 = 3
```

---

## 🔧 Phase 2: NIfTI Postprocess 實作

### 2.1 ADC (最複雜, P0)

**Python 邏輯摘要:**
1. 找到 ADC*.nii.gz 和 DWI0*.nii.gz
2. 如果 shape 相同，複製 DWI0 的 `pixdim` 和 `affine` 到 ADC
3. 多個 ADC 時，比對 affine 來配對 DWI0
4. 重命名 bval/bvec 檔案

**關鍵程式碼:**
```python
# Python: convert_nifti_postprocess.py:116-127
new_header["pixdim"] = dwi_nii.header["pixdim"]
new_affine = dwi_nii.affine
output_nii = nib.Nifti1Image(data, new_affine, new_header)
```

**Rust 實作需要:**
- `nifti` crate 讀寫 NIfTI
- `ndarray` 處理數據

### 2.2 SWAN / T1 / T2 / DWI (相似邏輯, P1)

**Python 邏輯摘要:**
1. `del_file()`: 刪除小於閾值的檔案 + 對應 JSON
2. `rename_file()`: 字母後綴 → 數字後綴

**Pattern 定義:**
```python
# SWAN
pattern = re.compile(r"(?<!e)(SWAN[a-z]{0,2}?)(\.nii\.gz)$", re.IGNORECASE)
FILE_SIZE = 800 * 1024

# T1
pattern = re.compile(r"(T1.*)(\.nii\.gz)$")
suffix_pattern = re.compile(r"(T1.*)(AXIr?|CORr?|SAGr?)([a-z]{0,1})(\.nii\.gz)$")

# T2
pattern = re.compile(r"(T2.*)(\.nii\.gz)$")
suffix_pattern = re.compile(r"(T2.*)(AXIr?|CORr?|SAGr?)([a-z]{0,1})(\.nii\.gz)$")

# DWI
pattern = re.compile(r"(DWI0|DWI1000)(\.nii\.gz)$")
FILE_SIZE = 100 * 1024
```

---

## 🔧 Phase 3: DICOM MR Postprocess 實作

### 3.1 Age/Time 修正 (P1)

**Python 邏輯:**
```python
# Age: "57Y" → "057Y", "57" → "057Y"
def validate_age(input_string):
    pattern = re.compile(r"^(\d{3})Y$")
    if not pattern.match(input_string):
        return True, f"{int(input_string.split('Y')[0]):03d}Y"

# Time: "141107.123" → "141107"
def validate_time(input_string):
    pattern = re.compile(r"^(\d{6})$")
    if not pattern.match(input_string):
        return True, f"{int(input_string):06d}"
```

### 3.2 ADC DICOM Header 修正 (P0)

**Python 邏輯:** 從 DWI1000 複製空間資訊到 ADC
```python
# dicom_rename_mr_postprocess.py:362-367
adc_dicom[0x28, 0x30] = dwi_dicom[0x28, 0x30]  # Pixel Spacing
adc_dicom[0x18, 0x50] = dwi_dicom[0x18, 0x50]  # Slice Thickness
adc_dicom[0x18, 0x88] = dwi_dicom[0x18, 0x88]  # Spacing Between Slices
adc_dicom[0x20, 0x1041] = dwi_dicom[0x20, 0x1041]  # Slice Location
adc_dicom[0x20, 0x32] = dwi_dicom[0x20, 0x32]  # Image Position Patient
adc_dicom[0x20, 0x37] = dwi_dicom[0x20, 0x37]  # Image Orientation Patient
```

### 3.3 Metadata Jsonlines (P2)

**Python 邏輯:** 產生 `.meta/{series_name}.jsonlines`
- 排除 79 個 DICOM tag (隱私/重複資料)
- 使用 orjson 序列化

---

## 🔧 Phase 4: Manager 整合

### 4.1 NiftiPostProcessManager

```rust
pub struct NiftiPostProcessManager {
    strategies: Vec<Box<dyn NiftiPostprocessStrategy>>,
}

impl NiftiPostProcessManager {
    pub fn new() -> Self {
        Self {
            strategies: vec![
                Box::new(DwiPostprocessStrategy::new()),
                Box::new(AdcPostprocessStrategy::new()),
                Box::new(SwanPostprocessStrategy::new()),
                Box::new(T1PostprocessStrategy::new()),
                Box::new(T2PostprocessStrategy::new()),
            ],
        }
    }

    pub fn post_process(&self, study_path: &Path) -> Result<()> {
        self.del_json_files(study_path)?;
        for strategy in &self.strategies {
            strategy.process(study_path)?;
        }
        Ok(())
    }
}
```

### 4.2 DicomPostProcessManager

```rust
pub struct DicomPostProcessManager {
    strategies: Vec<Box<dyn DicomPostprocessStrategy>>,
}
```

---

## 🔧 Phase 5: CLI 整合

### 修改 cli/commands.rs

```rust
// 在 convert 或 pipeline 命令中加入
if !args.skip_postprocess {
    let nifti_manager = NiftiPostProcessManager::new();
    nifti_manager.post_process(&output_nifti_path)?;

    let dicom_manager = DicomPostProcessManager::new();
    dicom_manager.post_process(&output_dicom_path)?;
}
```

---

## 📦 依賴需求

### Cargo.toml 新增

```toml
[dependencies]
nifti = "0.14"          # NIfTI 讀寫
ndarray = "0.15"        # 數組操作
```

---

## ✅ 驗證計畫

### 單元測試
1. `rename_file_suffix()` 字母→數字轉換
2. `validate_age()` / `validate_time()` 格式驗證
3. Pattern 匹配測試

### 整合測試
1. 準備測試 DICOM/NIfTI 資料夾
2. 執行 postprocess
3. 驗證:
   - 小檔案已刪除
   - 檔名正確重命名
   - ADC header 已修正

### CLI 測試
```bash
cargo run --bin dicom2nii -- pipeline \
  --input-dicom ./test_data \
  --output-dicom ./output_dicom \
  --output-nifti ./output_nifti
```

---

## 📅 實作優先順序

| 順序 | 模組 | 預估複雜度 |
|------|------|-----------|
| 1 | `postprocess/traits.rs` | 低 |
| 2 | `postprocess/nifti/mod.rs` + base | 中 |
| 3 | `postprocess/nifti/swan.rs` | 低 |
| 4 | `postprocess/nifti/t1.rs` | 低 |
| 5 | `postprocess/nifti/t2.rs` | 低 |
| 6 | `postprocess/nifti/dwi.rs` | 低 |
| 7 | `postprocess/nifti/adc.rs` | 高 (NIfTI header) |
| 8 | `postprocess/dicom/age_time_fix.rs` | 中 |
| 9 | `postprocess/dicom/adc_header.rs` | 高 (DICOM header) |
| 10 | `postprocess/dicom/mr_metadata.rs` | 中 |
| 11 | Manager + CLI 整合 | 中 |

---

## ⚠️ 注意事項

1. **Rust regex 不支援 look-behind** - Python `(?<!e)` 需改用排除邏輯
2. **NIfTI crate 限制** - 確認 `nifti` crate 支援 header 修改
3. **DICOM 私有 tag** - GE (0027,1041) Image Location 排序備案
4. **跨平台路徑** - 使用 `Path::join()` 而非字串拼接
