# Postprocess Logic 後處理邏輯分析

> 檔案路徑:
> - `python/dicom2nii/convert/dicom_rename_mr_postprocess.py` - DICOM 後處理
> - `python/dicom2nii/convert/convert_nifti_postprocess.py` - NIfTI 後處理

---

## Part 1: DICOM 後處理 (dicom_rename_mr_postprocess.py)

### 概述

DICOM 後處理在系列重命名後執行，負責：
1. 修正 DICOM header 中的格式問題
2. 為 ADC 影像補充空間資訊
3. 生成 metadata JSON 檔案

---

### 類別結構

```
ProcessingStrategy (ABC)
    │
    ├── MRProcessingStrategy      # JSON metadata 生成
    ├── MRDicomProcessingStrategy # Age/Time 修正
    └── ADCProcessingStrategy     # ADC 空間資訊修正
```

---

### MRProcessingStrategy

**功能**: 將 DICOM header 序列化為 JSON 檔案存入 `.meta` 目錄

**排除的 DICOM Tags** (減少冗餘):
```python
exclude_dicom_tag = {
    "00020012": "Implementation Class UID",
    "00020013": "Implementation Version Name",
    "00080005": "Specific Character Set",
    "00080008": "Image Type",
    "00080016": "SOP Class UID",
    "00080020": "Study Date",
    # ... 共 40+ 個標準 Tags
}
```

**處理流程**:
```
1. 遍歷 study_path 下的 series 目錄
2. 建立 .meta 目錄
3. 對每個 series:
   a. 讀取所有 DICOM 檔案 (stop_before_pixels=True)
   b. 以 SeriesInstanceUID 為 key 分組
   c. 第一筆完整存儲，後續只存差異欄位
   d. 輸出為 {series_name}.jsonlines
```

**輸出格式**:
```json
{
  "1.2.840.113619.2.XXX": [
    { /* 完整 DICOM JSON */ },
    { "00200013": {"Value": [2]}, "00200032": {"Value": [-111.9, -124.9, -98.7]} },
    // ... 只包含與第一筆不同的欄位
  ]
}
```

---

### MRDicomProcessingStrategy

**功能**: 修正 DICOM header 中的格式不一致問題

**排除的系列** (不處理):
```python
exclude_dicom_series = {
    MRSeriesRenameEnum.RESTING.value,
    MRSeriesRenameEnum.RESTING2000.value,
    MRSeriesRenameEnum.CVR.value,
    # ... 功能性影像不需要修正
    DSCSeriesRenameEnum.DSC.value,
    ASLSEQSeriesRenameEnum.ASLSEQ.value,
    # ...
}
```

#### revise_age()

**功能**: 修正 Patient Age 格式

**DICOM Tag**: `(0010,1010) Patient Age`

**正確格式**: `057Y` (3 位數字 + Y)

```python
def validate_age(cls, input_string: str):
    pattern = re.compile(r"^(\d{3})Y$")
    if pattern.match(input_string):
        return False, input_string  # 已正確，不需修改
    else:
        if input_string.isnumeric():
            return True, f"{int(input_string):03d}Y"
        else:
            # 處理 "57Y" → "057Y"
            return True, f"{int(input_string.split('Y')[0]):03d}Y"
```

#### revise_time()

**功能**: 修正時間格式

**DICOM Tags**:
| Tag | 名稱 |
|-----|------|
| `(0008,0030)` | Study Time |
| `(0008,0031)` | Series Time |
| `(0008,0032)` | Acquisition Time |
| `(0008,0033)` | Content Time |

**正確格式**: `HHMMSS` (6 位數字)

```python
def validate_time(cls, input_string: str):
    pattern = re.compile(r"^(\d{6})$")
    if pattern.match(input_string):
        return False, input_string  # 已正確
    else:
        return True, f"{int(input_string):06d}"  # 補零
```

---

### ADCProcessingStrategy

**功能**: 為 ADC 影像補充從 DWI1000 複製的空間資訊

**問題背景**: 某些機器生成的 ADC 影像缺少空間定位資訊

**處理條件**:
- 同一 Study 內存在 `ADC` 和 `DWI1000` 目錄
- ADC 和 DWI1000 的切片數量相等或 ADC 為 DWI1000 的兩倍

**判斷 ADC 是否有空間資訊**:
```python
@staticmethod
def has_image_position_patient_with_dicom(dicom_ds: FileDataset) -> bool:
    image_position_patient = dicom_ds.get((0x20, 0x32))
    image_type = dicom_ds.get((0x08, 0x08))
    # Image Type[2] == "ADC" 且有 ImagePositionPatient
    if image_position_patient and image_type[2] == "ADC":
        return True
    else:
        return False
```

**複製的空間資訊 Tags**:
| Tag | 名稱 | 說明 |
|-----|------|------|
| `(0028,0030)` | Pixel Spacing | 像素間距 |
| `(0018,0050)` | Slice Thickness | 切片厚度 |
| `(0018,0088)` | Spacing Between Slices | 切片間距 |
| `(0020,1041)` | Slice Location | 切片位置 |
| `(0020,0032)` | Image Position Patient | 影像位置 |
| `(0020,0037)` | Image Orientation Patient | 影像方向 |

**排序依據**:
```python
# 優先使用 Instance Number
sorted_adc_dicom_list = sorted(adc_dicom_list, key=lambda x: x[0][0x20, 0x13].value)

# 若失敗，使用 GE 私有 Tag (Image Location)
sorted_adc_dicom_list = sorted(adc_dicom_list, key=lambda x: x[0][0x27, 0x1041].value)
```

**處理流程**:
```
1. 找到 ADC 和 DWI1000 目錄
2. 讀取所有 DICOM 檔案
3. 檢查切片數量比例
4. 過濾已有空間資訊的 ADC 切片
5. 按 Instance Number 排序
6. 逐一複製空間資訊
7. 儲存修改後的 ADC DICOM
```

---

### PostProcessManager (DICOM)

```python
class PostProcessManager:
    processing_strategy_list: List[ProcessingStrategy] = [
        MRDicomProcessingStrategy(),  # Age/Time 修正
        ADCProcessingStrategy(),       # ADC 空間資訊
    ]

    def post_process(self, study_path):
        for processing_strategy in self.processing_strategy_list:
            processing_strategy.process(study_path=study_path)
```

---

## Part 2: NIfTI 後處理 (convert_nifti_postprocess.py)

### 概述

NIfTI 後處理在 dcm2niix 轉換後執行，負責：
1. 刪除小於閾值的檔案 (可能是損壞或無效)
2. 重命名多檔案輸出 (a, b, c → 1, 2, 3)
3. 修正 ADC 的 header 資訊
4. 刪除 JSON sidecar 檔案

---

### 基礎 ProcessingStrategy

```python
class ProcessingStrategy(metaclass=ABCMeta):
    pattern: re.Pattern           # 匹配主要檔案名稱
    suffix_pattern: re.Pattern    # 匹配帶後綴的檔案名稱
    FILE_SIZE: int = 1 * 1024 * 1024  # 1MB 閾值
    CHAR_OFFSET: int = 95         # 'a' = 97, 95 → a:2, b:3
```

---

### ADCProcessingStrategy (NIfTI)

**功能**: 更新 ADC 的 NIfTI header 並重命名

**FILE_SIZE**: 100 KB (ADC 檔案通常較小)

**正則表達式**:
```python
pattern = re.compile(r"(?<!e)(ADC[a-z]{0,1}?)(\.nii\.gz)$")
suffix_pattern = re.compile(r"(?<!e)(ADC)([a-z]{0,1}?)(\.nii\.gz)$")
dwi_pattern = re.compile(r"(DWI0)([a-z]{0,1}?)(\.nii\.gz)$", re.IGNORECASE)
```

**update_header() 功能**:
從 DWI0 複製 pixdim 到 ADC

```python
def update_header(self, study_path: pathlib.Path):
    # 找到 ADC 和 DWI0 檔案
    for dwi_file in dwi_file_list:
        dwi_nii = nib.load(str(study_path.joinpath(dwi_file)))
        for adc_file in adc_file_list:
            image_nii = nib.load(adc_path_str)
            if dwi_nii.get_fdata().shape == image_nii.get_fdata().shape:
                # 複製 header
                new_header = image_nii.header.copy()
                new_header["pixdim"] = dwi_nii.header["pixdim"]
                new_affine = dwi_nii.affine
                # 重新儲存
                output_nii = nib.Nifti1Image(data, new_affine, new_header)
                nib.save(output_nii, adc_path_str)
```

**rename_file() 邏輯**:
```python
# 單檔案: ADCa.nii.gz → ADC.nii.gz
# 多檔案: 根據 affine 匹配 DWI0
#         ADCa.nii.gz → ADC_2.nii.gz (對應 DWI0_2)
#         ADCb.nii.gz → ADC_3.nii.gz (對應 DWI0_3)
```

---

### SWANProcessingStrategy (NIfTI)

**功能**: 刪除小檔案並重命名

**FILE_SIZE**: 800 KB

**正則表達式**:
```python
pattern = re.compile(r"(?<!e)(SWAN[a-z]{0,2}?)(\.nii\.gz)$", re.IGNORECASE)
suffix_pattern = re.compile(r"(?<!e)(SWAN)([a-z]{0,2}?)(\.nii\.gz)$", re.IGNORECASE)
```

**處理流程**:
```
1. del_file(): 刪除小於 800KB 的 SWAN*.nii.gz
2. rename_file(): SWANab.nii.gz → SWAN_2_3.nii.gz
```

---

### T1ProcessingStrategy (NIfTI)

**FILE_SIZE**: 800 KB

**正則表達式**:
```python
pattern = re.compile(r"(T1.*)(\.nii\.gz)$")
suffix_pattern = re.compile(r"(T1.*)(AXIr?|CORr?|SAGr?)([a-z]{0,1})(\.nii\.gz)$")
```

**重命名邏輯**:
```python
# T1BRAVO_AXIa.nii.gz → T1BRAVO_AXI_2.nii.gz
# 只重命名方向後綴後的字母
```

---

### T2ProcessingStrategy (NIfTI)

與 T1 相同邏輯，匹配 `T2.*`

---

### DwiProcessingStrategy (NIfTI)

**FILE_SIZE**: 100 KB (DWI 單切片可能很小)

**正則表達式**:
```python
pattern = re.compile(r"(DWI0|DWI1000)(\.nii\.gz)$")
suffix_pattern = re.compile(r"(DWI0|DWI1000)([a-z]{0,2}?)(\.nii\.gz)$")
```

---

### PostProcessManager (NIfTI)

```python
class PostProcessManager:
    processing_strategy_list: List[ProcessingStrategy] = [
        DwiProcessingStrategy(),
        ADCProcessingStrategy(),
        SWANProcessingStrategy(),
        T1ProcessingStrategy(),
        T2ProcessingStrategy(),
    ]

    def post_process(self, study_path):
        self.del_json_file(study_path=study_path)  # 先刪除 JSON
        for processing_strategy in self.processing_strategy_list:
            processing_strategy.process(study_path=study_path)

    def del_json_file(self, study_path: pathlib.Path):
        json_path_list = filter(lambda x: x.name.endswith("json"), study_path.iterdir())
        for json_path in json_path_list:
            if json_path.exists():
                json_path.unlink()
```

---

### 後綴轉換邏輯

dcm2niix 對多個檔案的輸出使用字母後綴 (a, b, c, ...)

**轉換規則**:
```python
CHAR_OFFSET = 95  # 'a' ASCII = 97

# 'a' → 2, 'b' → 3, 'c' → 4, ...
suffix_int = ord(suffix_char) - CHAR_OFFSET
```

**範例**:
```
SWANa.nii.gz  → SWAN_2.nii.gz
SWANb.nii.gz  → SWAN_3.nii.gz
SWANab.nii.gz → SWAN_2_3.nii.gz (兩個後綴)
```

---

## 處理流程圖

```
                    DICOM 重命名完成
                          │
                          ▼
            ┌─────────────────────────────┐
            │   DICOM PostProcess         │
            │   (dicom_rename_mr_         │
            │    postprocess.py)          │
            │                             │
            │   1. Age/Time 修正          │
            │   2. ADC 空間資訊補充       │
            └──────────────┬──────────────┘
                           │
                           ▼
            ┌─────────────────────────────┐
            │   dcm2niix 轉換             │
            │   (convert_nifti.py)        │
            └──────────────┬──────────────┘
                           │
                           ▼
            ┌─────────────────────────────┐
            │   NIfTI PostProcess         │
            │   (convert_nifti_           │
            │    postprocess.py)          │
            │                             │
            │   1. 刪除 JSON sidecar      │
            │   2. 刪除小檔案             │
            │   3. 重命名 (a,b,c → 2,3,4) │
            │   4. ADC header 修正        │
            └─────────────────────────────┘
```

---

## 檔案大小閾值彙總

| 策略 | FILE_SIZE | 說明 |
|------|-----------|------|
| 基礎 | 1 MB | 預設值 |
| ADC (NIfTI) | 100 KB | ADC 檔案較小 |
| DWI (NIfTI) | 100 KB | 單切片可能很小 |
| SWAN (NIfTI) | 800 KB | SWAN 原始資料 |
| T1 (NIfTI) | 800 KB | T1 原始資料 |
| T2 (NIfTI) | 800 KB | T2 原始資料 |

---

## 正則表達式彙總

| 目標 | 模式 | 說明 |
|------|------|------|
| ADC (排除 eADC) | `(?<!e)(ADC)` | 負向後視排除 |
| SWAN (排除 eSWAN) | `(?<!e)(SWAN)` | 負向後視排除 |
| 方向後綴 | `(AXIr?\|CORr?\|SAGr?)` | 含選擇性 r |
| 字母後綴 | `([a-z]{0,1})` | 0 或 1 個字母 |
| 雙字母後綴 | `([a-z]{0,2})` | 0 到 2 個字母 |
