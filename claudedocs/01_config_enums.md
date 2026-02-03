# Config Enums 完整邏輯分析

> 檔案路徑: `python/dicom2nii/convert/config.py`

## 概述

`config.py` 定義了所有用於 DICOM 系列分類和重命名的枚舉類型。這些枚舉構成整個轉換系統的基礎分類體系。

---

## 基礎類別

### BaseEnum

```python
class BaseEnum(Enum):
    @classmethod
    def to_list(cls) -> List[Enum]:
        return list(map(lambda c: c, cls))
```

**功能**: 所有枚舉的父類，提供 `to_list()` 方法將枚舉成員轉為列表。

### NullEnum

```python
class NullEnum(BaseEnum):
    NULL = ""
```

**功能**: 空值枚舉，用於表示「無法分類」或「不匹配」的情況。

---

## 影像模態枚舉

### ModalityEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `CT` | `"CT"` | 電腦斷層掃描 |
| `MR` | `"MR"` | 磁共振造影 |

**對應 DICOM Tag**: `(0008,0060) Modality`

---

## MR 採集類型枚舉

### MRAcquisitionTypeEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `TYPE_2D` | `"2D"` | 二維採集 |
| `TYPE_3D` | `"3D"` | 三維採集 |

**對應 DICOM Tag**: `(0018,0023) MR Acquisition Type`

---

## 影像方向枚舉

### ImageOrientationEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `SAG` | `"SAG"` | 矢狀面 (Sagittal) |
| `AXI` | `"AXI"` | 軸向面 (Axial) |
| `COR` | `"COR"` | 冠狀面 (Coronal) |
| `SAGr` | `"SAGr"` | 矢狀面-重組 (Reformatted) |
| `AXIr` | `"AXIr"` | 軸向面-重組 |
| `CORr` | `"CORr"` | 冠狀面-重組 |

**對應 DICOM Tag**:
- `(0020,0037) Image Orientation Patient` - 用於計算方向
- `(0008,0008) Image Type[2]` - 判斷是否為 `REFORMATTED`

**計算邏輯**:
```
Image Orientation Patient 為 6 元素向量 [x1,x2,x3,y1,y2,y3]
取絕對值後排序:
- 最大兩個索引為 (0,5) 或 (5,0) → COR
- 最大兩個索引為 (1,5) 或 (5,1) → SAG
- 最大兩個索引為 (0,4) 或 (4,0) → AXI
```

---

## 對比劑枚舉

### ContrastEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `CE` | `"CE"` | Contrast Enhanced (有對比劑) |
| `NE` | `"NE"` | No Enhancement (無對比劑) |

**對應 DICOM Tag**:
- `(0018,0010) Contrast/Bolus Agent`
- `(0008,103E) Series Description` - 檢查是否包含 `+C` 或 `C+`

---

## CT 系列重命名枚舉

### CTSeriesRenameEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `NCCT5mm` | `"NCCT5mm"` | 非對比 CT 5mm 切片 |
| `NCCT_COR` | `"NCCT_COR"` | 非對比 CT 冠狀面 |
| `NCCTBONE` | `"NCCTBONE"` | 非對比 CT 骨窗 |
| `CECT5mm` | `"CECT5mm"` | 對比 CT 5mm 切片 |
| `CTA` | `"CTA"` | CT 血管造影 |

---

## MR 系列重命名枚舉

### MRSeriesRenameEnum (核心枚舉)

#### CVR (腦血管反應性) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `CVR` | `"CVR"` | Series Description 包含 "CVR" |
| `CVR1000` | `"CVR1000"` | CVR + TR=1000 |
| `CVR2000` | `"CVR2000"` | CVR + TR=2000 |
| `CVR2000_EAR` | `"CVR2000_EAR"` | CVR + TR=2000 + Description 包含 "ear" |
| `CVR2000_EYE` | `"CVR2000_EYE"` | CVR + TR=2000 + Description 包含 "eye" |

#### RESTING (靜息態) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `RESTING` | `"RESTING"` | Series Description 包含 "resting" |
| `RESTING2000` | `"RESTING2000"` | RESTING + TR=2000 |

#### DSC (動態磁敏感對比) 系列

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `DSC_RAW` | `"DSC_RAW"` | DSC 原始資料 |

#### DTI (擴散張量影像) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `DTI32D` | `"DTI32D"` | DTI + Diffusion 方向數=32 |
| `DTI64D` | `"DTI64D"` | DTI + Diffusion 方向數=64 |

#### DWI (擴散加權影像) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `ADC` | `"ADC"` | ADC 圖 |
| `DWI` | `"DWI"` | DWI 影像 |
| `DWI0` | `"DWI0"` | DWI b=0 |
| `DWI1000` | `"DWI1000"` | DWI b=1000 |
| `B_VALUES_1000` | `"1000"` | b 值標記 |
| `B_VALUES_0` | `"0"` | b 值標記 |
| `synthseg_DWI0_original_DWI` | `"synthseg_DWI0_original_DWI"` | SynthSeg 處理的 DWI0 |

#### SWAN (磁敏感加權血管成像) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `SWAN` | `"SWAN"` | Pulse Sequence = "SWAN" |
| `SWANmIP` | `"SWANmIP"` | SWAN + Image Type 包含 "MIN IP" |
| `SWANPHASE` | `"SWANPHASE"` | SWAN + Tag (0043,102F) = 1 |

#### eSWAN (增強 SWAN) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `eADC` | `"eADC"` | Series Description 包含 "eADC" |
| `eSWAN` | `"eSWAN"` | Pulse Sequence = "eSWAN" + ORIGINAL |
| `eSWANmag` | `"eSWANmag"` | eSWAN magnitude |
| `eSWANmIP` | `"eSWANmIP"` | eSWAN + MIN IP 或 REFORMATTED |

#### MRA (磁共振血管造影) 系列

| 枚舉值 | 字串值 | 判斷條件 |
|--------|--------|----------|
| `MRA_BRAIN` | `"MRA_BRAIN"` | TOF + 不含 "Neck" + ORIGINAL |
| `MRA_NECK` | `"MRA_NECK"` | TOF + 包含 "Neck" + ORIGINAL |
| `MRAVR_BRAIN` | `"MRAVR_BRAIN"` | MRA + 不含 TOF/Neck (VR 重建) |
| `MRAVR_NECK` | `"MRAVR_NECK"` | MRA + Neck (VR 重建) |

#### MRV (磁共振靜脈造影) 系列

| 枚舉值 | 字串值 |
|--------|--------|
| `MRV` | `"MRV"` |
| `MRV_SAG` | `"MRV_SAG"` |

---

## 序列識別枚舉

### SeriesEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `FLAIR` | `"FLAIR"` | Fluid Attenuated Inversion Recovery |
| `CUBE` | `"CUBE"` | GE CUBE 3D 序列 |
| `BRAVO` | `"BRAVO"` | GE BRAVO T1 序列 |
| `FSPGR` | `"efgre3d"` | Fast Spoiled Gradient Echo (Pulse Sequence Name) |
| `SWAN` | `"SWAN"` | Susceptibility Weighted Angiography |
| `eSWAN` | `"eSWAN"` | Enhanced SWAN |
| `mIP` | `"mIP"` | Minimum Intensity Projection |
| `mAG` | `"mAG"` | Magnitude |
| `ORIGINAL` | `"ORIGINAL"` | Image Type 為 ORIGINAL |
| `SWANPHASE` | `1` | SWAN Phase (數值型) |

**對應 DICOM Tag**:
- `(0019,109C) Pulse Sequence Name` - CUBE, BRAVO, eSWAN, FSPGR
- `(0008,0008) Image Type` - ORIGINAL, MIN IP, REFORMATTED

---

## T1 系列重命名枚舉

### T1SeriesRenameEnum

#### 2D 序列 (12 種組合)

| 枚舉值 | 組成條件 |
|--------|----------|
| `T1_AXI` | T1 + AXI + NE |
| `T1_COR` | T1 + COR + NE |
| `T1_SAG` | T1 + SAG + NE |
| `T1CE_AXI` | T1 + AXI + CE |
| `T1CE_COR` | T1 + COR + CE |
| `T1CE_SAG` | T1 + SAG + CE |
| `T1FLAIR_AXI` | T1 + FLAIR + AXI + NE |
| `T1FLAIR_COR` | T1 + FLAIR + COR + NE |
| `T1FLAIR_SAG` | T1 + FLAIR + SAG + NE |
| `T1FLAIRCE_AXI` | T1 + FLAIR + AXI + CE |
| `T1FLAIRCE_COR` | T1 + FLAIR + COR + CE |
| `T1FLAIRCE_SAG` | T1 + FLAIR + SAG + CE |

#### 3D CUBE 序列 (24 種組合: 原始 12 + 重組 12)

| 前綴 | 基礎組合 | 重組後綴 |
|------|----------|----------|
| `T1CUBE_` | CUBE + 方向 + 對比 | 無 `r` |
| `T1CUBECE_` | CUBE + 方向 + CE | 無 `r` |
| `T1FLAIRCUBE_` | FLAIR + CUBE + 方向 + 對比 | 無 `r` |
| `T1FLAIRCUBECE_` | FLAIR + CUBE + 方向 + CE | 無 `r` |
| `T1CUBE_AXIr` 等 | 同上但為重組影像 | 有 `r` |

#### 3D BRAVO 序列 (12 種組合: 原始 6 + 重組 6)

| 枚舉值 | 組成條件 |
|--------|----------|
| `T1BRAVO_AXI` | T1 + BRAVO + AXI + NE |
| `T1BRAVOCE_AXI` | T1 + BRAVO + AXI + CE |
| `T1BRAVO_AXIr` | T1 + BRAVO + AXIr + NE |
| ... | 其他方向組合 |

**T1 識別邏輯** (TR/TE 範圍):
```
FLAIR T1: 800 <= TR <= 3000 且 TE <= 30
純 T1:    TR <= 800 且 TE <= 30
```

---

## T2 系列重命名枚舉

### T2SeriesRenameEnum

結構與 T1SeriesRenameEnum 相似，但 T2 無 BRAVO。

#### 2D 序列 (12 種組合)

| 枚舉值 | 組成條件 |
|--------|----------|
| `T2_AXI` | T2 + AXI + NE |
| `T2FLAIR_AXI` | T2 + FLAIR + AXI + NE |
| ... | 其他組合 |

#### 3D CUBE 序列 (24 種組合)

同 T1CUBE 邏輯。

**T2 識別邏輯**:
```
FLAIR T2: TE >= 80 且有 Inversion Time (0018,0082)
純 T2:    TE >= 80 且無 Inversion Time
```

---

## ASL 系列重命名枚舉

### ASLSEQSeriesRenameEnum

| 枚舉值 | 字串值 | 說明 |
|--------|--------|------|
| `ASLSEQ` | `"ASLSEQ"` | multi-Delay ASL SEQ |
| `ASLSEQATT` | `"ASLSEQATT"` | Transit delay |
| `ASLSEQATT_COLOR` | `"ASLSEQATT_COLOR"` | Color Transit delay |
| `ASLSEQCBF` | `"ASLSEQCBF"` | Transit corrected CBF |
| `ASLSEQCBF_COLOR` | `"ASLSEQCBF_COLOR"` | Color Transit corrected CBF |
| `ASLPROD` | `"ASLPROD"` | ASL 產品序列 |
| `ASLPRODCBF` | `"ASLPRODCBF"` | ASL CBF 圖 |
| `ASLPRODCBF_COLOR` | `"ASLPRODCBF_COLOR"` | ASL CBF 彩色圖 |
| `ASLSEQPW` | `"ASLSEQPW"` | per del, mean PW, REF |
| `ASL` | `"ASL"` | 輔助識別標記 |
| `CBF` | `"CBF"` | 輔助識別標記 |
| `COLOR` | `"COLOR"` | 輔助識別標記 |
| `Cerebral_Blood_Flow` | `"Cerebral Blood Flow"` | CBF 別名 |

---

## DSC 系列重命名枚舉

### DSCSeriesRenameEnum

| 枚舉值 | 字串值 | 對應值 |
|--------|--------|--------|
| `DSC` | `"DSC"` | 原始灌注資料 |
| `rCBF` | `"DSCCBF_COLOR"` | 相對 CBF 圖 |
| `rCBV` | `"DSCCBV_COLOR"` | 相對 CBV 圖 |
| `MTT` | `"DSCMTT_COLOR"` | Mean Transit Time |

**對應 DICOM Tag**: `(0051,1002) Functional Processing Name`

---

## DTI 系列枚舉

### DTISeriesEnum

| 枚舉值 | 數值 | 說明 |
|--------|------|------|
| `DTI32D` | `32` | 32 方向擴散張量 |
| `DTI64D` | `64` | 64 方向擴散張量 |

**對應 DICOM Tag**: `(0019,10E0) Number of Diffusion Direction`

---

## 輔助枚舉

### RepetitionTimeEnum

| 枚舉值 | 字串值 |
|--------|--------|
| `TR1000` | `"1000"` |
| `TR2000` | `"2000"` |

**對應 DICOM Tag**: `(0018,0080) Repetition Time`

### EchoTimeEnum

| 枚舉值 | 字串值 |
|--------|--------|
| `TE30` | `"30"` |

**對應 DICOM Tag**: `(0018,0081) Echo Time`

### BodyPartEnum

| 枚舉值 | 字串值 |
|--------|--------|
| `EYE` | `"EYE"` |
| `EAR` | `"EAR"` |

---

## 枚舉關係圖

```
BaseEnum
├── NullEnum (空值)
├── ModalityEnum (MR/CT)
├── MRAcquisitionTypeEnum (2D/3D)
├── ImageOrientationEnum (AXI/SAG/COR + r 變體)
├── ContrastEnum (CE/NE)
├── CTSeriesRenameEnum
├── MRSeriesRenameEnum (核心: CVR/RESTING/DSC/DTI/DWI/SWAN/MRA)
├── SeriesEnum (序列識別: FLAIR/CUBE/BRAVO/SWAN)
├── T1SeriesRenameEnum (48+ 種組合)
├── T2SeriesRenameEnum (36+ 種組合)
├── ASLSEQSeriesRenameEnum
├── DSCSeriesRenameEnum
├── DTISeriesEnum
├── RepetitionTimeEnum
├── EchoTimeEnum
└── BodyPartEnum
```
