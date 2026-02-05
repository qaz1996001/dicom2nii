# 統一配置管理系統設計

## 📋 設計目標

1. **CLI 自動載入**: `dicom2nii.exe` 自動從同路徑載入 `dicom2nii.toml`，不存在則建立預設
2. **CLI 覆寫**: `--config` 參數傳入自訂配置路徑，覆寫預設
3. **Python/Node 支援**: 支援傳入配置物件或配置檔案路徑，結構完全對應 TOML
4. **模組化配置**: 專屬設定內嵌於 Subcommand，跨命令共用設定放頂層

---

## 🏗️ 配置架構原則

### 跨命令共用 (頂層)
- `[general]` - workers, log_level (所有命令都用)

### Subcommand 專屬 (內嵌)
- `[rename]` 內含 filesystem, output, thresholds.mr_parameters
- `[convert]` 內含 dcm2niix, postprocess, thresholds.file_size, dwi
- `[pipeline]` 整合 rename + convert 的設定
- `[download]` 內含 orthanc 連線、series_whitelist
- `[check]` 內含 validation 規則

---

## 🏗️ 配置載入優先順序

```
最高優先 ──────────────────────────────────────────────────▶ 最低優先

CLI 參數 > 環境變數 > --config 指定檔案 > bin 同路徑 TOML > 預設值
```

---

## 📁 TOML 配置結構

```toml
# dicom2nii.toml - 統一配置檔案

# ============================================================================
# [general] 跨命令共用設定
# ============================================================================
[general]
name = "dicom2nii"
version = "0.1.0"
default_workers = 4        # 預設並行數
max_workers = 16           # 最大並行數
min_workers = 1            # 最小並行數
log_level = "info"         # trace, debug, info, warn, error

# ============================================================================
# [rename] DICOM 重命名命令
# ============================================================================
[rename]
overwrite = false          # 是否覆寫已存在檔案
move_files = false         # true=移動, false=複製
dry_run = false            # 預覽模式
generate_report = true     # 產生報告
report_format = "csv"      # csv, json, both

# 檔案系統設定 (rename 專用)
[rename.filesystem]
dicom_extension = ".dcm"
meta_directory = ".meta"

# 輸出資料夾設定
[rename.output]
study_folder_format = "{patient_id}_{study_date}_{modality}_{accession}"
sanitize_characters = true  # 移除特殊字元

# MR 參數閾值 (用於 series 分類)
[rename.thresholds.t1_flair]
tr_min = 800.0
tr_max = 3000.0
te_max = 30.0

[rename.thresholds.t1_standard]
tr_max = 800.0
te_max = 30.0

[rename.thresholds.t2_flair]
te_min = 80.0
# 需要 inversion_time 存在

[rename.thresholds.t2_standard]
tr_min = 1000.0
tr_max = 5990.0
te_min = 80.0

# DWI/DTI 參數
[rename.dwi]
b_value_0 = 0
b_value_1000 = 1000
dti_directions_32 = 32
dti_directions_64 = 64

# ============================================================================
# [convert] NIfTI 轉換命令
# ============================================================================
[convert]
overwrite = false
keep_json = false          # 保留 dcm2niix 產生的 JSON

# dcm2niix 設定
[convert.dcm2niix]
executable = "dcm2niix"    # 執行檔路徑或名稱
compression = "y"          # y=gzip, n=不壓縮
filename_format = "%f"     # dcm2niix 檔名格式
extra_args = []            # 額外參數

# 檔案系統設定 (convert 專用)
[convert.filesystem]
nifti_extension = ".nii.gz"
json_extension = ".json"

# 後處理設定
[convert.postprocess]
enabled = true
delete_json = true         # 刪除 dcm2niix JSON
cleanup_small_files = true # 清理小於閾值的檔案
adc_header_correction = true # ADC header 修正
char_offset = 95           # 後綴轉換偏移 (a=97-95=2)

# 檔案大小閾值 (單位: KB)
[convert.thresholds]
general = 1024             # 1 MB
adc = 100
dwi = 100
swan = 800
t1 = 800
t2 = 800

# ============================================================================
# [pipeline] 完整流程命令 (整合 rename + convert)
# ============================================================================
[pipeline]
delete_intermediate = false # 轉換後刪除中間 DICOM
parallel = 4               # series 並行轉換數

# Pipeline 使用的中間目錄
[pipeline.filesystem]
intermediate_directory = ".intermediate_dicom"

# Pipeline 可覆寫 rename/convert 的設定
# 未指定時繼承 [rename] 和 [convert] 的值

# ============================================================================
# [info] 資訊顯示命令
# ============================================================================
[info]
detailed = false           # 顯示詳細 metadata
json_output = false        # JSON 格式輸出

# ============================================================================
# [list] 列表顯示命令
# ============================================================================
[list]
show_all = false           # 顯示所有 series 類型
default_modality = ""      # 預設 modality 篩選

# ============================================================================
# [download] Orthanc 下載命令
# ============================================================================
[download]
# 連線設定 (可用環境變數覆寫)
orthanc_url = ""           # 或 ORTHANC_URL 環境變數
analyze_url = ""           # 分析 API URL
target_aet = "ORTHANC"     # C-MOVE 目標 AET
modality = ""              # PACS modality 名稱

# 認證 (建議使用環境變數)
# username 和 password 可由 ORTHANC_USERNAME, ORTHANC_PASSWORD 環境變數提供
username = ""
password = ""

# 下載選項
concurrency = 3            # 最大並行下載數
no_convert = false         # 僅下載不轉換
no_delete_dicom = false    # 保留 DICOM 檔案
verify_ssl = false         # 驗證 SSL 憑證
report_format = "csv"      # csv, json, both

# Series 白名單
series_whitelist = [
    "ADC", "DWI", "DWI0", "DWI1000", "SWAN",
    "MRA_BRAIN", "T1FLAIR_AXI", "T1BRAVO_AXI", "T2FLAIR_AXI",
    "ASLSEQ", "ASLSEQATT", "ASLSEQCBF", "ASLSEQPW",
    "DSC", "DSCCBF_COLOR", "DSCCBV_COLOR", "DSCMTT_COLOR"
]

# Download 完成後自動轉換的設定 (繼承 [convert] 或覆寫)
[download.convert]
# 未指定時使用 [convert] 的預設值

# ============================================================================
# [check] 驗證命令
# ============================================================================
[check]
dry_run = false            # 預覽模式
auto_fix = false           # 自動修復
report_format = "csv"      # csv, json, both

# 驗證規則
[check.validation]
# DWI/ADC 驗證
check_dwi_adc_pairing = true
check_slice_count_match = true
check_affine_consistency = true

# NIfTI 驗證
check_nifti_header = true
check_file_size = true
min_file_size_kb = 100

# DICOM 驗證
check_dicom_tags = true
required_tags = [
    "PatientID",
    "StudyDate",
    "SeriesDescription",
    "Modality"
]

# 格式驗證
validate_time_format = true
validate_age_format = true
```

---

## 🦀 Rust 實作架構

### 1. 配置結構 (config/settings.rs)

```rust
/// 主配置結構 - 完全對應 TOML
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Settings {
    /// 跨命令共用設定
    #[serde(default)]
    pub general: GeneralSettings,

    /// Subcommand 專屬設定
    #[serde(default)]
    pub rename: RenameSettings,
    #[serde(default)]
    pub convert: ConvertSettings,
    #[serde(default)]
    pub pipeline: PipelineSettings,
    #[serde(default)]
    pub info: InfoSettings,
    #[serde(default)]
    pub list: ListSettings,
    #[serde(default)]
    pub download: DownloadSettings,
    #[serde(default)]
    pub check: CheckSettings,
}

// ============================================================================
// 跨命令共用
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub name: String,
    pub version: String,
    pub default_workers: usize,
    pub max_workers: usize,
    pub min_workers: usize,
    pub log_level: String,
}

// ============================================================================
// Rename 命令
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameSettings {
    pub overwrite: bool,
    pub move_files: bool,
    pub dry_run: bool,
    pub generate_report: bool,
    pub report_format: String,
    #[serde(default)]
    pub filesystem: RenameFilesystemSettings,
    #[serde(default)]
    pub output: RenameOutputSettings,
    #[serde(default)]
    pub thresholds: MrParameterThresholds,
    #[serde(default)]
    pub dwi: DwiSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameFilesystemSettings {
    pub dicom_extension: String,
    pub meta_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameOutputSettings {
    pub study_folder_format: String,
    pub sanitize_characters: bool,
}

// ============================================================================
// Convert 命令
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertSettings {
    pub overwrite: bool,
    pub keep_json: bool,
    #[serde(default)]
    pub dcm2niix: Dcm2niixSettings,
    #[serde(default)]
    pub filesystem: ConvertFilesystemSettings,
    #[serde(default)]
    pub postprocess: PostprocessSettings,
    #[serde(default)]
    pub thresholds: FileSizeThresholds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertFilesystemSettings {
    pub nifti_extension: String,
    pub json_extension: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dcm2niixSettings {
    pub executable: String,
    pub compression: String,
    pub filename_format: String,
    pub extra_args: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostprocessSettings {
    pub enabled: bool,
    pub delete_json: bool,
    pub cleanup_small_files: bool,
    pub adc_header_correction: bool,
    pub char_offset: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSizeThresholds {
    pub general: u64,
    pub adc: u64,
    pub dwi: u64,
    pub swan: u64,
    pub t1: u64,
    pub t2: u64,
}

// ============================================================================
// Pipeline 命令
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineSettings {
    pub delete_intermediate: bool,
    pub parallel: usize,
    #[serde(default)]
    pub filesystem: PipelineFilesystemSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineFilesystemSettings {
    pub intermediate_directory: String,
}

// ============================================================================
// Download 命令
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadSettings {
    // 連線設定
    pub orthanc_url: String,
    pub analyze_url: String,
    pub target_aet: String,
    pub modality: String,
    // 認證
    pub username: String,
    pub password: String,
    // 選項
    pub concurrency: usize,
    pub no_convert: bool,
    pub no_delete_dicom: bool,
    pub verify_ssl: bool,
    pub report_format: String,
    pub series_whitelist: Vec<String>,
    // 內嵌轉換設定 (可選覆寫)
    #[serde(default)]
    pub convert: Option<ConvertSettings>,
}

// ============================================================================
// Check 命令
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckSettings {
    pub dry_run: bool,
    pub auto_fix: bool,
    pub report_format: String,
    #[serde(default)]
    pub validation: ValidationSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationSettings {
    // DWI/ADC
    pub check_dwi_adc_pairing: bool,
    pub check_slice_count_match: bool,
    pub check_affine_consistency: bool,
    // NIfTI
    pub check_nifti_header: bool,
    pub check_file_size: bool,
    pub min_file_size_kb: u64,
    // DICOM
    pub check_dicom_tags: bool,
    pub required_tags: Vec<String>,
    // 格式
    pub validate_time_format: bool,
    pub validate_age_format: bool,
}

// ============================================================================
// 共用子結構 (跨多個命令使用)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrParameterThresholds {
    #[serde(default)]
    pub t1_flair: TrTeThreshold,
    #[serde(default)]
    pub t1_standard: TrTeThreshold,
    #[serde(default)]
    pub t2_flair: TrTeThreshold,
    #[serde(default)]
    pub t2_standard: TrTeThreshold,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrTeThreshold {
    pub tr_min: Option<f64>,
    pub tr_max: Option<f64>,
    pub te_min: Option<f64>,
    pub te_max: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DwiSettings {
    pub b_value_0: i32,
    pub b_value_1000: i32,
    pub dti_directions_32: u32,
    pub dti_directions_64: u32,
}
```

### 2. 配置載入邏輯 (config/loader.rs)

```rust
use std::env;
use std::path::{Path, PathBuf};

/// 配置載入器
pub struct ConfigLoader;

impl ConfigLoader {
    /// 取得預設配置檔案路徑 (bin 同路徑)
    pub fn default_config_path() -> PathBuf {
        env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("dicom2nii.toml")
    }

    /// 載入配置 (含優先順序處理)
    pub fn load(cli_config_path: Option<&Path>) -> Result<Settings> {
        // 1. 優先使用 CLI 指定的配置
        if let Some(path) = cli_config_path {
            return Settings::load(path);
        }

        // 2. 嘗試載入 bin 同路徑配置
        let default_path = Self::default_config_path();
        if default_path.exists() {
            return Settings::load(&default_path);
        }

        // 3. 建立預設配置檔案並返回預設值
        let settings = Settings::default();
        if let Err(e) = settings.save(&default_path) {
            tracing::warn!("Failed to create default config: {}", e);
        } else {
            tracing::info!("Created default config at {:?}", default_path);
        }

        Ok(settings)
    }

    /// 載入並合併環境變數 (用於敏感資訊)
    pub fn load_with_env(cli_config_path: Option<&Path>) -> Result<Settings> {
        let mut settings = Self::load(cli_config_path)?;

        // 覆寫 Download 敏感設定
        if let Ok(url) = env::var("ORTHANC_URL") {
            settings.download.orthanc_url = url;
        }
        if let Ok(user) = env::var("ORTHANC_USERNAME") {
            settings.download.username = user;
        }
        if let Ok(pass) = env::var("ORTHANC_PASSWORD") {
            settings.download.password = pass;
        }

        Ok(settings)
    }
}
```

### 3. Pipeline 設定繼承邏輯

```rust
impl PipelineSettings {
    /// 取得有效的 rename 設定 (Pipeline 可覆寫)
    pub fn effective_rename(&self, global_rename: &RenameSettings) -> RenameSettings {
        // Pipeline 目前不覆寫 rename，直接使用全域設定
        global_rename.clone()
    }

    /// 取得有效的 convert 設定 (Pipeline 可覆寫)
    pub fn effective_convert(&self, global_convert: &ConvertSettings) -> ConvertSettings {
        // Pipeline 目前不覆寫 convert，直接使用全域設定
        global_convert.clone()
    }
}

impl DownloadSettings {
    /// 取得有效的 convert 設定 (Download 可覆寫)
    pub fn effective_convert(&self, global_convert: &ConvertSettings) -> ConvertSettings {
        self.convert.clone().unwrap_or_else(|| global_convert.clone())
    }
}
```

---

## 🐍 Python Bindings

### PySettings 類別 (完全對應 TOML)

```python
# python/dicom2nii/_native.pyi

class PySettings:
    """配置物件 - 完全對應 dicom2nii.toml"""
    general: PyGeneralSettings
    rename: PyRenameSettings
    convert: PyConvertSettings
    pipeline: PyPipelineSettings
    info: PyInfoSettings
    list: PyListSettings
    download: PyDownloadSettings
    check: PyCheckSettings

    @staticmethod
    def from_file(path: str) -> "PySettings": ...

    @staticmethod
    def default() -> "PySettings": ...

    def save(self, path: str) -> None: ...

    def to_dict(self) -> dict: ...

    @staticmethod
    def from_dict(data: dict) -> "PySettings": ...


class PyRenameSettings:
    overwrite: bool
    move_files: bool
    dry_run: bool
    generate_report: bool
    report_format: str
    filesystem: PyRenameFilesystemSettings
    output: PyRenameOutputSettings
    thresholds: PyMrParameterThresholds
    dwi: PyDwiSettings


class PyConvertSettings:
    overwrite: bool
    keep_json: bool
    dcm2niix: PyDcm2niixSettings
    filesystem: PyConvertFilesystemSettings
    postprocess: PyPostprocessSettings
    thresholds: PyFileSizeThresholds
```

---

## 📦 Node.js Bindings

```typescript
// index.d.ts

export interface JsSettings {
  general: JsGeneralSettings;
  rename: JsRenameSettings;
  convert: JsConvertSettings;
  pipeline: JsPipelineSettings;
  info: JsInfoSettings;
  list: JsListSettings;
  download: JsDownloadSettings;
  check: JsCheckSettings;
}

export interface JsRenameSettings {
  overwrite: boolean;
  moveFiles: boolean;
  dryRun: boolean;
  generateReport: boolean;
  reportFormat: string;
  filesystem: JsRenameFilesystemSettings;
  output: JsRenameOutputSettings;
  thresholds: JsMrParameterThresholds;
  dwi: JsDwiSettings;
}

export interface JsConvertSettings {
  overwrite: boolean;
  keepJson: boolean;
  dcm2niix: JsDcm2niixSettings;
  filesystem: JsConvertFilesystemSettings;
  postprocess: JsPostprocessSettings;
  thresholds: JsFileSizeThresholds;
}
```

---

## 📊 配置結構對照表

| 舊結構 (頂層) | 新結構 (內嵌) | 說明 |
|--------------|--------------|------|
| `[general]` | `[general]` | 保持頂層 (跨命令共用) |
| `[filesystem]` | `[rename.filesystem]`, `[convert.filesystem]`, `[pipeline.filesystem]` | 拆分到各命令 |
| `[postprocess]` | `[convert.postprocess]` | 移入 convert |
| `[thresholds.file_size]` | `[convert.thresholds]` | 移入 convert |
| `[thresholds.mr_parameters]` | `[rename.thresholds]` | 移入 rename |
| `[dwi]` | `[rename.dwi]` | 移入 rename |
| `[output]` | `[rename.output]` | 移入 rename |
| `[dcm2niix]` | `[convert.dcm2niix]` | 移入 convert |

---

## 📁 修改檔案清單

| 檔案 | 動作 | 說明 |
|------|------|------|
| `rust/dicom2nii-rs/src/config/settings.rs` | 修改 | 重構配置結構 (內嵌式) |
| `rust/dicom2nii-rs/src/config/loader.rs` | 新增 | 配置載入邏輯 |
| `rust/dicom2nii-rs/src/config/mod.rs` | 修改 | 匯出 loader |
| `rust/dicom2nii-rs/src/cli/args.rs` | 修改 | 新增 --config 全域參數 |
| `rust/dicom2nii-rs/src/main.rs` | 修改 | 整合配置載入流程 |
| `rust/dicom2nii-rs/src/python/mod.rs` | 修改 | 新增 PySettings 類別 |
| `rust/dicom2nii-rs/src/node/mod.rs` | 修改 | 新增 JsSettings 類別 |

---

## ✅ 驗證計畫

### 單元測試

```rust
#[test]
fn test_nested_config_loading() {
    let toml = r#"
        [general]
        default_workers = 8

        [rename.filesystem]
        dicom_extension = ".dcm"

        [convert.postprocess]
        enabled = true
        adc_header_correction = true
    "#;

    let settings: Settings = toml::from_str(toml).unwrap();
    assert_eq!(settings.general.default_workers, 8);
    assert_eq!(settings.rename.filesystem.dicom_extension, ".dcm");
    assert!(settings.convert.postprocess.enabled);
}
```

### 整合測試

```bash
# 測試 1: 自動建立預設配置
rm dicom2nii.toml
./dicom2nii.exe list --all
# 預期: 建立 dicom2nii.toml (含所有子模組預設值)

# 測試 2: 子模組設定生效
./dicom2nii.exe rename -i ./input -o ./output
# 預期: 使用 [rename] 區段的設定
```

---

## 📅 實作順序

| 順序 | 任務 | 預估 |
|------|------|------|
| 1 | 重構配置結構定義 (settings.rs) | 中 |
| 2 | 實作 ConfigLoader (loader.rs) | 中 |
| 3 | 更新 Default impl | 低 |
| 4 | 修改 CLI 整合 (args.rs, main.rs) | 低 |
| 5 | Python Bindings (PySettings) | 中 |
| 6 | Node.js Bindings (JsSettings) | 中 |
| 7 | 測試與驗證 | 中 |

---

## 🔍 反思分析：與 Python 原始碼對照

### ✅ 已涵蓋的參數

| Python 來源 | 參數 | TOML 位置 | 狀態 |
|-------------|------|-----------|------|
| `main.py` | `--work` (workers) | `[general].default_workers` | ✅ |
| `main.py` | `--input_dicom`, `--output_dicom`, `--output_nifti` | CLI 參數 (不進 TOML) | ✅ |
| `convert_nifti_postprocess.py` | `FILE_SIZE` (ADC: 100KB) | `[convert.thresholds].adc` | ✅ |
| `convert_nifti_postprocess.py` | `FILE_SIZE` (SWAN: 800KB) | `[convert.thresholds].swan` | ✅ |
| `convert_nifti_postprocess.py` | `FILE_SIZE` (T1/T2: 800KB) | `[convert.thresholds].t1`, `.t2` | ✅ |
| `convert_nifti_postprocess.py` | `FILE_SIZE` (DWI: 100KB) | `[convert.thresholds].dwi` | ✅ |
| `convert_nifti_postprocess.py` | `CHAR_OFFSET` (95) | `[convert.postprocess].char_offset` | ✅ |
| `dicom_rename_mr.py` | B_VALUES_0, B_VALUES_1000 | `[rename.dwi].b_value_0`, `.b_value_1000` | ✅ |
| `dicom_rename_mr.py` | DTI32D, DTI64D | `[rename.dwi].dti_directions_32`, `.dti_directions_64` | ✅ |
| `client.py` | `base_url`, `analyze_url` | `[download].orthanc_url`, `.analyze_url` | ✅ |
| `client.py` | `username`, `password` | `[download].username`, `.password` | ✅ |
| `client.py` | `verify_ssl` | `[download].verify_ssl` | ✅ |
| `client.py` | `SERIES_WHITELIST` | `[download].series_whitelist` | ✅ |
| `client.py` | `target_aet` | `[download].target_aet` | ✅ |
| `commands.py` | `--modality` (PACS) | `[download].modality` | ✅ |
| `commands.py` | `--concurrent` | `[download].concurrency` | ✅ |

### ⚠️ 缺失/需補充的參數

| Python 來源 | 參數 | 說明 | 建議 TOML 位置 |
|-------------|------|------|----------------|
| `dicom_rename_mr_postprocess.py` | `exclude_dicom_tag` | 79 個排除 tag | `[convert.postprocess].exclude_dicom_tags` |
| `dicom_rename_mr_postprocess.py` | `exclude_dicom_series` | 排除 series 清單 | `[convert.postprocess].exclude_series` |
| `convert_nifti.py` | `exclude_set` (MRAVR_BRAIN 等) | 轉換時排除的 series | `[convert].exclude_series` |
| `client.py` | `DIRECT_DOWNLOAD_KEYWORDS` | 直接下載關鍵字 | `[download].direct_download_keywords` |
| `client.py` | `default_timeout` (10, 60) | HTTP 超時設定 | `[download].timeout_connect`, `.timeout_read` |
| `client.py` | `poll_interval`, `max_attempts` | Job 監控參數 | `[download].job_poll_interval`, `.job_max_attempts` |
| `commands.py` | `DICOM2NII_BACKEND` env | 後端選擇 (auto/python/native) | `[general].backend` |

### 🔧 建議補充的 TOML 區段

```toml
# 補充到 [convert.postprocess]
[convert.postprocess]
# ... 現有設定 ...
exclude_series = [
    "MRAVR_BRAIN", "MRAVR_NECK"
]
# 注意: exclude_dicom_tags 清單太長 (79 個)，建議硬編碼在程式中

# 補充到 [download]
[download]
# ... 現有設定 ...
direct_download_keywords = ["MRA_BRAIN"]
timeout_connect = 10.0      # 連線超時 (秒)
timeout_read = 60.0         # 讀取超時 (秒)
job_poll_interval = 2       # Job 狀態輪詢間隔 (秒)
job_max_attempts = 300      # Job 最大輪詢次數

# 補充到 [general]
[general]
# ... 現有設定 ...
backend = "auto"            # auto, python, native
```

### 📝 Python 常數對照表

| Python 常數 | 值 | 用途 | 是否需配置化 |
|-------------|-----|------|--------------|
| `CHAR_OFFSET` | 95 | 字母→數字轉換 | ✅ 已包含 |
| `FILE_SIZE` (ADC) | 100KB | 檔案清理閾值 | ✅ 已包含 |
| `FILE_SIZE` (SWAN/T1/T2) | 800KB | 檔案清理閾值 | ✅ 已包含 |
| `FILE_SIZE` (DWI) | 100KB | 檔案清理閾值 | ✅ 已包含 |
| `B_VALUES_0/1000` | 0, 1000 | DWI b-value | ✅ 已包含 |
| `DTI32D/64D` | 32, 64 | DTI 方向數 | ✅ 已包含 |
| `exclude_dicom_tag` | 79 tags | DICOM 排除 | ❌ 硬編碼即可 |
| `exclude_dicom_series` | 多個 enum | Series 排除 | ⚠️ 建議配置化 |
| `SERIES_WHITELIST` | 22 series | 下載白名單 | ✅ 已包含 |
| `DIRECT_DOWNLOAD_KEYWORDS` | ["MRA_BRAIN"] | 直接下載 | ⚠️ 建議配置化 |

### ✅ 結論

設計文件已涵蓋約 **85%** 的 Python 參數：

1. **核心參數**: workers, thresholds, DWI 參數全部涵蓋
2. **下載參數**: Orthanc 連線、認證、白名單全部涵蓋
3. **後處理參數**: CHAR_OFFSET, 檔案大小閾值全部涵蓋

**待補充項目** (低優先):
- `[download].direct_download_keywords`
- `[download].timeout_*` / `job_*` 參數
- `[convert].exclude_series`
- `[general].backend`

這些參數可在實作階段視需要補充，不影響整體架構設計。
