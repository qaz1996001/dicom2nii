# MR Rename Strategies 完整邏輯分析

> 檔案路徑: `python/dicom2nii/convert/dicom_rename_mr.py`

## 概述

`dicom_rename_mr.py` 包含 16 個 MR 系列重命名策略和核心的 `ConvertManager`。每個策略負責識別特定類型的 MR 序列。

---

## 策略列表

| # | 策略類別 | 目標序列 | 支援採集類型 |
|---|----------|----------|--------------|
| 1 | DwiProcessingStrategy | DWI, DWI0, DWI1000 | 2D |
| 2 | ADCProcessingStrategy | ADC | 2D, NULL |
| 3 | EADCProcessingStrategy | eADC | 3D, NULL |
| 4 | SWANProcessingStrategy | SWAN, SWANmIP, SWANPHASE | 3D |
| 5 | ESWANProcessingStrategy | eSWAN, eSWANmIP | 3D |
| 6 | MRABrainProcessingStrategy | MRA_BRAIN | 3D |
| 7 | MRANeckProcessingStrategy | MRA_NECK | 3D |
| 8 | MRAVRBrainProcessingStrategy | MRAVR_BRAIN | 3D |
| 9 | MRAVRNeckProcessingStrategy | MRAVR_NECK | 3D |
| 10 | T1ProcessingStrategy | T1 全系列 (48+ 種) | 2D, 3D |
| 11 | T2ProcessingStrategy | T2 全系列 (36+ 種) | 2D, 3D |
| 12 | ASLProcessingStrategy | ASL 全系列 | 3D, NULL |
| 13 | DSCProcessingStrategy | DSC, rCBF, rCBV, MTT | 2D, NULL |
| 14 | RestingProcessingStrategy | RESTING, RESTING2000 | 2D |
| 15 | CVRProcessingStrategy | CVR 全系列 | 2D |
| 16 | DTIProcessingStrategy | DTI32D, DTI64D | 2D |

---

## 策略詳細分析

### 1. DwiProcessingStrategy

**目標**: 識別 DWI (Diffusion Weighted Imaging) 系列

**支援輸出**:
- `DWI0` (b=0)
- `DWI1000` (b=1000)

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,0008)` | Image Type | 判斷 REFORMATTED |
| `(0008,103E)` | Series Description | 匹配 DWI/AUTODIFF |
| `(0018,0023)` | MR Acquisition Type | 必須為 2D |
| `(0043,1039)` | b-value (GE 私有) | 區分 b=0 或 b=1000 |

**正則表達式**:
```python
pattern = re.compile(".*(DWI|AUTODIFF).*", re.IGNORECASE)
```

**分類邏輯**:
```python
type_2D_series_rename_dict = {
    MRSeriesRenameEnum.DWI0: {
        MRSeriesRenameEnum.DWI,
        MRSeriesRenameEnum.B_VALUES_0,
        ImageOrientationEnum.AXI,
    },
    MRSeriesRenameEnum.DWI1000: {
        MRSeriesRenameEnum.DWI,
        MRSeriesRenameEnum.B_VALUES_1000,
        ImageOrientationEnum.AXI,
    },
}
```

**處理流程**:
```
1. 檢查 MR Acquisition Type == 2D
2. 匹配 Series Description 是否包含 "DWI" 或 "AUTODIFF"
3. 收集 series_group_set:
   a. 加入 DWI 標記
   b. get_image_orientation() → 方向
   c. get_b_values() → b 值
4. 比對 type_2D_series_rename_dict 找匹配的輸出枚舉
```

**get_b_values() 邏輯**:
```python
def get_b_values(cls, dicom_ds: FileDataset):
    dicom_tag = dicom_ds.get((0x43, 0x1039))  # GE 私有 Tag
    if dicom_tag:
        b_values = dicom_tag[0]
        if int(b_values) == 0:
            return MRSeriesRenameEnum.B_VALUES_0
        elif int(b_values) == 1000:
            return MRSeriesRenameEnum.B_VALUES_1000
    return NullEnum.NULL
```

---

### 2. ADCProcessingStrategy

**目標**: 識別 ADC (Apparent Diffusion Coefficient) 圖

**支援輸出**: `ADC`

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,0008)` | Image Type | 必須為 DERIVED |
| `(0008,0013)` | Instance Creation Time | 必須存在 |
| `(0008,103E)` | Series Description | 匹配 ADC 模式 |

**正則表達式**:
```python
pattern = re.compile(".*(?<!e)(ADC|Apparent Diffusion Coefficient).*", re.IGNORECASE)
# (?<!e) 負向後視，排除 "eADC"
```

**處理流程**:
```
1. 檢查 Image Type[0] == "DERIVED"
2. 檢查 Instance Creation Time 存在
3. 匹配 Series Description (排除 eADC)
4. 回傳 ADC 或 NullEnum.NULL
```

---

### 3. EADCProcessingStrategy

**目標**: 識別 eADC (Exponential ADC) 圖

**支援輸出**: `eADC`

**正則表達式**:
```python
pattern = re.compile(".*(eADC).*", re.IGNORECASE)
```

**處理流程**: 簡單的 Series Description 匹配

---

### 4. SWANProcessingStrategy

**目標**: 識別 SWAN (Susceptibility Weighted Angiography) 系列

**支援輸出**:
- `SWAN` (原始)
- `SWANmIP` (Min IP 投影)
- `SWANPHASE` (相位圖)

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,0008)` | Image Type | 檢查 "MIN IP" |
| `(0008,0013)` | Instance Creation Time | mIP 判斷輔助 |
| `(0008,103E)` | Series Description | 匹配 SWAN |
| `(0019,109C)` | Pulse Sequence Name | 確認 SWAN 序列 |
| `(0043,102F)` | (GE 私有) | 相位圖標記 = 1 |

**正則表達式**:
```python
pattern = re.compile(".*(?<!e)(SWAN).*", re.IGNORECASE)
# 排除 eSWAN
```

**分類邏輯**:
```python
series_rename_dict = {
    MRSeriesRenameEnum.SWAN: {SeriesEnum.SWAN},
    MRSeriesRenameEnum.SWANmIP: {SeriesEnum.SWAN, SeriesEnum.mIP},
    MRSeriesRenameEnum.SWANPHASE: {SeriesEnum.SWAN, SeriesEnum.SWANPHASE},
}
```

**series_group_fn_list**:
1. `get_swan()` - 檢查 Pulse Sequence Name
2. `get_mIP()` - 檢查 Image Type 是否包含 "MIN IP"
3. `get_mag()` - 檢查私有 Tag (0043,102F) == 1

**get_mIP() 邏輯**:
```python
def get_mIP(cls, dicom_ds: FileDataset):
    image_type = dicom_ds.get((0x08, 0x08))
    instance_creation_time = dicom_ds.get((0x08, 0x13))
    if image_type and instance_creation_time is not None:
        if image_type.value[-1] == "MIN IP":
            return SeriesEnum.mIP
    return NullEnum.NULL
```

---

### 5. ESWANProcessingStrategy

**目標**: 識別 eSWAN (Enhanced SWAN) 系列

**支援輸出**:
- `eSWAN` (原始)
- `eSWANmIP` (Min IP)

**分類邏輯**:
```python
series_rename_dict = {
    MRSeriesRenameEnum.eSWAN: {SeriesEnum.eSWAN, SeriesEnum.ORIGINAL},
    MRSeriesRenameEnum.eSWANmIP: {SeriesEnum.eSWAN, SeriesEnum.mIP},
}
```

**series_group_fn_list**:
1. `get_eswan()` - 檢查 Pulse Sequence Name == "eSWAN"
2. `get_mIP()` - 檢查 "MIN IP" 或 "REFORMATTED"
3. `get_original()` - 檢查 Image Type[0] == "ORIGINAL"

---

### 6. MRABrainProcessingStrategy

**目標**: 識別 MRA Brain (腦部血管造影)

**支援輸出**: `MRA_BRAIN`

**正則表達式**:
```python
pattern = re.compile(".+(TOF)(((?!Neck).)*)$", re.IGNORECASE)
# 必須包含 TOF，且後面不能有 Neck
```

**處理流程**:
```
1. MR Acquisition Type == 3D
2. Series Description 匹配 TOF 且不含 Neck
3. Image Type[0] == "ORIGINAL"
4. 回傳 MRA_BRAIN
```

---

### 7. MRANeckProcessingStrategy

**目標**: 識別 MRA Neck (頸部血管造影)

**支援輸出**: `MRA_NECK`

**正則表達式**:
```python
pattern = re.compile(".*(TOF).*((Neck+).*)$", re.IGNORECASE)
# 必須包含 TOF 和 Neck
```

---

### 8. MRAVRBrainProcessingStrategy

**目標**: 識別 MRA VR Brain (VR 重建)

**支援輸出**: `MRAVR_BRAIN`

**正則表達式**:
```python
pattern = re.compile("((?!TOF|Neck).)*(MRA)((?!Neck).)*$", re.IGNORECASE)
# 不含 TOF，不含 Neck，包含 MRA
```

**處理流程**: 匹配即回傳，無額外條件

---

### 9. MRAVRNeckProcessingStrategy

**目標**: 識別 MRA VR Neck

**支援輸出**: `MRAVR_NECK`

**正則表達式**:
```python
pattern = re.compile("((?!TOF).)*(Neck.*MRA)|(MRA.*Neck).*$", re.IGNORECASE)
# 不含 TOF，包含 Neck 和 MRA
```

---

### 10. T1ProcessingStrategy (核心策略)

**目標**: 識別所有 T1 加權系列 (48+ 種組合)

**支援輸出**: 見 `01_config_enums.md` 中的 T1SeriesRenameEnum

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,0008)` | Image Type | 判斷 REFORMATTED |
| `(0008,103E)` | Series Description | 匹配 T1 模式 |
| `(0018,0010)` | Contrast Agent | 對比判斷 |
| `(0018,0023)` | MR Acquisition Type | 區分 2D/3D |
| `(0018,0080)` | Repetition Time (TR) | FLAIR 判斷 |
| `(0018,0081)` | Echo Time (TE) | FLAIR 判斷 |
| `(0019,109C)` | Pulse Sequence Name | CUBE/BRAVO 判斷 |
| `(0020,0037)` | Image Orientation Patient | 方向計算 |

**正則表達式**:
```python
# 2D 序列
type_2D_series_rename_mapping = {
    T1SeriesRenameEnum.T1: re.compile(".*(T1).*", re.IGNORECASE),
    SeriesEnum.FLAIR: re.compile("(FLAIR)", re.IGNORECASE),
}

# 3D 序列
type_3D_series_rename_mapping = {
    T1SeriesRenameEnum.T1: re.compile(".*(T1|AX|COR|SAG).*", re.IGNORECASE),
    SeriesEnum.FLAIR: re.compile("(FLAIR)", re.IGNORECASE),
    SeriesEnum.CUBE: re.compile(".*(CUBE).*", re.IGNORECASE),
    SeriesEnum.BRAVO: re.compile(".*(BRAVO|FSPGR).*", re.IGNORECASE),
}
```

**2D 分類字典** (12 種):
```python
type_2D_series_rename_dict = {
    T1SeriesRenameEnum.T1_AXI: {T1SeriesRenameEnum.T1, ImageOrientationEnum.AXI, ContrastEnum.NE},
    T1SeriesRenameEnum.T1CE_AXI: {T1SeriesRenameEnum.T1, ImageOrientationEnum.AXI, ContrastEnum.CE},
    T1SeriesRenameEnum.T1FLAIR_AXI: {T1SeriesRenameEnum.T1, SeriesEnum.FLAIR, ImageOrientationEnum.AXI, ContrastEnum.NE},
    # ... 其他組合
}
```

**3D 分類字典** (36 種: CUBE 24 + BRAVO 12):
```python
type_3D_series_rename_dict = {
    # CUBE 原始 (12 種)
    T1SeriesRenameEnum.T1CUBE_AXI: {T1SeriesRenameEnum.T1, SeriesEnum.CUBE, ImageOrientationEnum.AXI, ContrastEnum.NE},
    # CUBE 重組 (12 種)
    T1SeriesRenameEnum.T1CUBE_AXIr: {T1SeriesRenameEnum.T1, SeriesEnum.CUBE, ImageOrientationEnum.AXIr, ContrastEnum.NE},
    # BRAVO (12 種)
    T1SeriesRenameEnum.T1BRAVO_AXI: {T1SeriesRenameEnum.T1, SeriesEnum.BRAVO, ImageOrientationEnum.AXI, ContrastEnum.NE},
    # ...
}
```

**series_group_fn_list**:
1. `get_image_orientation()` - 方向 + REFORMATTED 檢查
2. `get_contrast()` - CE/NE 判斷
3. `get_flair()` - FLAIR T1 判斷 (TR/TE)
4. `get_cube()` - CUBE 序列判斷
5. `get_bravo()` - BRAVO/FSPGR 序列判斷

**get_flair() T1 判斷邏輯**:
```python
def get_flair(cls, dicom_ds: FileDataset):
    tr = float(dicom_ds[0x18, 0x80].value)  # TR
    te = float(dicom_ds[0x18, 0x81].value)  # TE

    if 800 <= tr <= 3000 and te <= 30:
        return T1SeriesRenameEnum.T1, SeriesEnum.FLAIR
    if tr <= 800 and te <= 30:
        return T1SeriesRenameEnum.T1
    return NullEnum.NULL
```

**get_cube() 邏輯**:
```python
def get_cube(cls, dicom_ds: FileDataset):
    pulse_sequence_name = dicom_ds.get((0x19, 0x109C))
    if pulse_sequence_name:
        if str(pulse_sequence_name.value).lower() == "cube":
            return SeriesEnum.CUBE
    return NullEnum.NULL
```

**get_bravo() 邏輯**:
```python
def get_bravo(cls, dicom_ds: FileDataset):
    pulse_sequence_name = dicom_ds.get((0x19, 0x109C))
    if pulse_sequence_name:
        pulse_name = str(pulse_sequence_name.value).lower()
        if pulse_name == "bravo" or pulse_name == "efgre3d":
            return T1SeriesRenameEnum.T1, SeriesEnum.BRAVO
    return NullEnum.NULL
```

**完整處理流程**:
```
1. 判斷 MR Acquisition Type (2D/3D)
   │
   ├── 2D → type_process(type_2D_series_rename_mapping, type_2D_series_rename_dict)
   │
   └── 3D → type_process(type_3D_series_rename_mapping, type_3D_series_rename_dict)

2. type_process():
   a. 遍歷 mapping，匹配 Series Description
   b. 收集 series_group_set:
      - get_image_orientation()
      - get_contrast()
      - get_flair()
      - get_cube() (僅 3D)
      - get_bravo() (僅 3D)
   c. 比對 dict 找匹配組合
   d. 回傳對應枚舉或 NullEnum.NULL
```

---

### 11. T2ProcessingStrategy

**目標**: 識別所有 T2 加權系列 (36+ 種組合)

**結構**: 與 T1ProcessingStrategy 相似，但無 BRAVO

**get_flair() T2 判斷邏輯**:
```python
def get_flair(cls, dicom_ds: FileDataset):
    te = float(dicom_ds[0x18, 0x81].value)  # TE
    ti = dicom_ds.get((0x18, 0x82))  # Inversion Time

    if te >= 80 and ti is not None:
        return T2SeriesRenameEnum.T2, SeriesEnum.FLAIR
    if te >= 80 and ti is None:
        return T2SeriesRenameEnum.T2
    return NullEnum.NULL
```

**T2 判斷要點**:
- TE >= 80 為 T2
- 有 Inversion Time → FLAIR T2
- 無 Inversion Time → 純 T2

---

### 12. ASLProcessingStrategy

**目標**: 識別 ASL (Arterial Spin Labeling) 系列

**支援輸出**:
- `ASLSEQ` - multi-Delay ASL SEQ
- `ASLSEQATT` - Transit delay
- `ASLSEQATT_COLOR` - Color Transit delay
- `ASLSEQCBF` - Transit corrected CBF
- `ASLSEQCBF_COLOR` - Color Transit corrected CBF
- `ASLSEQPW` - per del, mean PW, REF
- `ASLPROD` - ASL 產品序列
- `ASLPRODCBF` - ASL CBF 圖
- `ASLPRODCBF_COLOR` - ASL CBF 彩色圖

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,0008)` | Image Type | 判斷 SCREEN SAVE |
| `(0008,0064)` | Conversion Type | COLOR 判斷 |
| `(0008,103E)` | Series Description | 匹配 ASL 模式 |
| `(0008,1090)` | Manufacturer Model Name | MR360 特殊處理 |
| `(0019,109C)` | Pulse Sequence Name | ASL 確認 |
| `(0043,10A4)` | (GE 私有) | ASL 技術描述 |
| `(0051,1002)` | Functional Processing Name | CBF 判斷 |

**正則表達式**:
```python
type_3D_series_rename_mapping = {
    ASLSEQSeriesRenameEnum.ASLSEQ: re.compile("(multi-Delay ASL SEQ)", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLSEQATT: re.compile("([(]Transit delay[)])", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLSEQATT_COLOR: re.compile("([(]Color Transit delay[)])", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLSEQCBF: re.compile("([(]Transit corrected CBF[)])", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLSEQCBF_COLOR: re.compile("([(]Color Transit corrected CBF[)])", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLSEQPW: re.compile("([(]per del, mean PW, REF[)])", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLPROD: re.compile(".*(ASL).*", re.IGNORECASE),
    ASLSEQSeriesRenameEnum.ASLPRODCBF: re.compile(r".*((?<!r)CBF|Cerebral Blood Flow).*", re.IGNORECASE),
}
```

**series_group_fn_list**:
1. `get_conversion_type()` - 檢查 Conversion Type 是否存在 → COLOR
2. `get_asl()` - 檢查 Pulse Sequence Name 或私有 Tag
3. `get_cbf()` - 檢查 Functional Processing Name

---

### 13. DSCProcessingStrategy

**目標**: 識別 DSC (Dynamic Susceptibility Contrast) 系列

**支援輸出**:
- `DSC` (原始灌注資料)
- `rCBF` (相對 CBF)
- `rCBV` (相對 CBV)
- `MTT` (Mean Transit Time)

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,103E)` | Series Description | 匹配 AUTOPWI/Perfusion/CBF/CBV/MTT |
| `(0051,1002)` | Functional Processing Name | rCBF/rCBV/MTT 確認 |

**正則表達式**:
```python
type_2D_series_rename_mapping = {
    DSCSeriesRenameEnum.DSC: re.compile(".*(AUTOPWI|Perfusion).*", re.IGNORECASE),
}
type_null_series_rename_mapping = {
    DSCSeriesRenameEnum.rCBF: re.compile(".*(CBF).*", re.IGNORECASE),
    DSCSeriesRenameEnum.rCBV: re.compile(".*(CBV).*", re.IGNORECASE),
    DSCSeriesRenameEnum.MTT: re.compile(".*(MTT).*", re.IGNORECASE),
}
```

---

### 14. RestingProcessingStrategy

**目標**: 識別 Resting State fMRI 系列

**支援輸出**:
- `RESTING`
- `RESTING2000` (TR=2000)

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,103E)` | Series Description | 匹配 "resting" |
| `(0018,0080)` | Repetition Time | 區分 TR=2000 |

---

### 15. CVRProcessingStrategy

**目標**: 識別 CVR (Cerebrovascular Reactivity) 系列

**支援輸出**:
- `CVR`
- `CVR1000` (TR=1000)
- `CVR2000` (TR=2000)
- `CVR2000_EAR` (TR=2000 + "ear")
- `CVR2000_EYE` (TR=2000 + "eye")

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,103E)` | Series Description | 匹配 "CVR"，檢查 ear/eye |
| `(0018,0080)` | Repetition Time | 區分 TR=1000/2000 |

**分類邏輯**:
```python
type_2D_series_rename_dict = {
    MRSeriesRenameEnum.CVR2000_EAR: {MRSeriesRenameEnum.CVR, RepetitionTimeEnum.TR2000, BodyPartEnum.EAR},
    MRSeriesRenameEnum.CVR2000_EYE: {MRSeriesRenameEnum.CVR, RepetitionTimeEnum.TR2000, BodyPartEnum.EYE},
    MRSeriesRenameEnum.CVR2000: {MRSeriesRenameEnum.CVR, RepetitionTimeEnum.TR2000},
    MRSeriesRenameEnum.CVR1000: {MRSeriesRenameEnum.CVR, RepetitionTimeEnum.TR1000},
    MRSeriesRenameEnum.CVR: {MRSeriesRenameEnum.CVR},
}
```

**注意**: 字典順序重要，更具體的條件放前面

---

### 16. DTIProcessingStrategy

**目標**: 識別 DTI (Diffusion Tensor Imaging) 系列

**支援輸出**:
- `DTI32D` (32 方向)
- `DTI64D` (64 方向)

**DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,103E)` | Series Description | 匹配 "DTI" |
| `(0019,10E0)` | Number of Diffusion Direction (GE 私有) | 32/64 判斷 |

**get_dti_diffusion() 邏輯**:
```python
def get_dti_diffusion(cls, dicom_ds: FileDataset):
    dti_diffusion = dicom_ds.get((0x19, 0x10E0))
    if dti_diffusion:
        for dti_diffusion_rename_enum in DTISeriesEnum.to_list():
            if dti_diffusion_rename_enum.value == dti_diffusion.value:
                return dti_diffusion_rename_enum
    return NullEnum.NULL
```

---

## 策略執行順序

`ConvertManager.processing_strategy_list` 定義了策略執行順序：

```python
processing_strategy_list = [
    DwiProcessingStrategy(),      # 1. DWI (高優先級)
    ADCProcessingStrategy(),      # 2. ADC
    EADCProcessingStrategy(),     # 3. eADC
    SWANProcessingStrategy(),     # 4. SWAN
    ESWANProcessingStrategy(),    # 5. eSWAN
    MRABrainProcessingStrategy(), # 6. MRA Brain
    MRANeckProcessingStrategy(),  # 7. MRA Neck
    MRAVRBrainProcessingStrategy(), # 8. MRAVR Brain
    MRAVRNeckProcessingStrategy(),  # 9. MRAVR Neck
    T1ProcessingStrategy(),       # 10. T1 (泛用型，後執行)
    T2ProcessingStrategy(),       # 11. T2 (泛用型，後執行)
    ASLProcessingStrategy(),      # 12. ASL
    DSCProcessingStrategy(),      # 13. DSC
    RestingProcessingStrategy(),  # 14. Resting
    CVRProcessingStrategy(),      # 15. CVR
    DTIProcessingStrategy(),      # 16. DTI
]
```

**順序原則**:
1. 專用策略優先 (DWI, ADC, SWAN 等)
2. 泛用策略後執行 (T1, T2)
3. 避免誤匹配

---

## 通用處理模式

大多數策略遵循相同的 `type_process()` 模式：

```python
def type_process(self, dicom_ds, type_series_rename_mapping, type_series_rename_dict):
    # 1. 取得 Series Description
    series_description = dicom_ds.get((0x08, 0x103E))

    # 2. 遍歷 mapping 嘗試匹配
    for series_rename_enum, series_pattern in type_series_rename_mapping.items():
        match_result = series_pattern.match(series_description.value)
        if match_result:
            # 3. 收集特徵到 series_group_set
            series_group_set = set()
            for series_group_fn in self.get_series_group_fn_list():
                item_enum = series_group_fn(dicom_ds=dicom_ds)
                if item_enum is not NullEnum.NULL:
                    if isinstance(item_enum, tuple):
                        series_group_set.update(item_enum)
                    else:
                        series_group_set.add(item_enum)

            # 4. 比對字典找匹配的輸出
            for series_rename_enum, series_rename_group_set in type_series_rename_dict.items():
                if series_group_set == series_rename_group_set:
                    return series_rename_enum

    return NullEnum.NULL
```

---

## DICOM Tags 總表

| Tag | 名稱 | 使用策略 |
|-----|------|----------|
| `(0008,0008)` | Image Type | SWAN, eSWAN, MRA, ADC |
| `(0008,0013)` | Instance Creation Time | SWAN, ADC |
| `(0008,0064)` | Conversion Type | ASL |
| `(0008,103E)` | Series Description | 所有策略 |
| `(0008,1090)` | Manufacturer Model Name | ASL (MR360) |
| `(0018,0010)` | Contrast Agent | T1, T2 |
| `(0018,0023)` | MR Acquisition Type | 所有策略 |
| `(0018,0080)` | Repetition Time | T1, CVR, Resting |
| `(0018,0081)` | Echo Time | T1, T2 |
| `(0018,0082)` | Inversion Time | T2 |
| `(0019,109C)` | Pulse Sequence Name | SWAN, eSWAN, T1, ASL |
| `(0019,10E0)` | Number of Diffusion Direction | DTI |
| `(0020,0037)` | Image Orientation Patient | DWI, T1, T2 |
| `(0043,102F)` | (GE 私有 - SWAN Phase) | SWAN |
| `(0043,1039)` | (GE 私有 - b-value) | DWI |
| `(0043,10A4)` | (GE 私有 - ASL 技術) | ASL |
| `(0051,1002)` | Functional Processing Name | ASL, DSC |
