# Base Strategies 基礎策略類完整邏輯分析

> 檔案路徑: `python/dicom2nii/convert/base.py`

## 概述

`base.py` 定義了策略模式的抽象基類和基礎具體策略。這些類別是所有 MR/CT 系列分類策略的基礎。

---

## 抽象基類

### ProcessingStrategy

```python
class ProcessingStrategy(metaclass=ABCMeta):
    @abstractmethod
    def process(
        self, dicom_ds: FileDataset, input_path: pathlib.Path, output_path: pathlib.Path
    ):
        pass

    def __call__(self, *args, **kwargs):
        self.process(*args, **kwargs)
```

**用途**: 用於處理檔案級操作的策略基類（如複製、轉換）

**參數**:
- `dicom_ds`: pydicom FileDataset 物件
- `input_path`: 輸入路徑
- `output_path`: 輸出路徑

---

### SeriesProcessingStrategy

```python
class SeriesProcessingStrategy(metaclass=ABCMeta):
    @abstractmethod
    def process(self, dicom_ds: FileDataset) -> Union[str, Enum, ...]:
        pass
```

**用途**: 用於系列級分類的策略基類。所有 MR 系列重命名策略都繼承此類。

**回傳類型**: 可為字串、Enum 或 NullEnum.NULL（表示無法分類）

---

### MRRenameSeriesProcessingStrategy

```python
class MRRenameSeriesProcessingStrategy(SeriesProcessingStrategy, ABC):
    modality: ModalityEnum = ModalityEnum.MR
    mr_acquisition_type: Tuple[Union[MRAcquisitionTypeEnum, NullEnum], ...] = tuple(
        MRAcquisitionTypeEnum.to_list()
    )
    modality_processing_strategy: ModalityProcessingStrategy = ModalityProcessingStrategy()
    mr_acquisition_type_processing_strategy: MRAcquisitionTypeProcessingStrategy = (
        MRAcquisitionTypeProcessingStrategy()
    )

    @abstractmethod
    def process(self, dicom_ds: FileDataset) -> Union[MRSeriesRenameEnum, NullEnum]:
        pass
```

**用途**: 所有 MR 系列重命名策略的抽象基類

**類別屬性**:
| 屬性 | 類型 | 說明 |
|------|------|------|
| `modality` | ModalityEnum | 固定為 `MR` |
| `mr_acquisition_type` | Tuple | 支援的採集類型 (2D/3D/NULL) |
| `modality_processing_strategy` | ModalityProcessingStrategy | 模態處理器實例 |
| `mr_acquisition_type_processing_strategy` | MRAcquisitionTypeProcessingStrategy | 採集類型處理器實例 |

---

### CTRenameSeriesProcessingStrategy

```python
class CTRenameSeriesProcessingStrategy(SeriesProcessingStrategy, ABC):
    modality: ModalityEnum = ModalityEnum.CT
    modality_processing_strategy: ModalityProcessingStrategy = ModalityProcessingStrategy()

    @abstractmethod
    def process(self, dicom_ds: FileDataset) -> Union[MRSeriesRenameEnum, NullEnum]:
        pass
```

**用途**: CT 系列重命名策略的抽象基類

---

## 具體策略類

### ModalityProcessingStrategy

```python
class ModalityProcessingStrategy(SeriesProcessingStrategy):
    modality_list = ModalityEnum.to_list()

    def process(self, dicom_ds: FileDataset) -> Union[Enum, BaseEnum, ImageOrientationEnum]:
        modality = dicom_ds.get((0x08, 0x60))
        if modality:
            for modality_enum in self.modality_list:
                if modality_enum.value == modality.value:
                    return modality_enum
        return NullEnum.NULL
```

**功能**: 從 DICOM 資料集中提取影像模態

**DICOM Tag**:
| Tag | 名稱 | 說明 |
|-----|------|------|
| `(0008,0060)` | Modality | 影像模態 (CT/MR) |

**處理流程**:
```
1. 讀取 Tag (0008,0060)
2. 遍歷 ModalityEnum 列表
3. 比對 value 字串
4. 回傳匹配的 ModalityEnum 或 NullEnum.NULL
```

---

### ImageOrientationProcessingStrategy

```python
class ImageOrientationProcessingStrategy(SeriesProcessingStrategy):
    def process(self, dicom_ds: FileDataset) -> Union[BaseEnum, ImageOrientationEnum]:
        # ... 實作
```

**功能**: 從 DICOM 資料集中計算影像方向面

**DICOM Tags**:
| Tag | 名稱 | 範例值 |
|-----|------|--------|
| `(0020,0037)` | Image Orientation Patient | `1\0\0\0\1\0` |
| `(0008,0008)` | Image Type | `ORIGINAL\PRIMARY\OTHER` 或 `...REFORMATTED...` |

**方向計算演算法**:

```python
# 1. 取得 6 元素向量 [x1, x2, x3, y1, y2, y3]
image_orientation = dicom_ds.get((0x20, 0x37))

# 2. 四捨五入並取絕對值
image_orientation = np.round(image_orientation)
image_orientation_abs = np.abs(image_orientation)

# 3. 排序取得最大兩個元素的索引
index_sort = np.argsort(image_orientation_abs)

# 4. 根據最大兩索引判斷方向
# Coronal (冠狀面): 最大兩索引為 0 和 5
# Sagittal (矢狀面): 最大兩索引為 1 和 5
# Axial (軸向面): 最大兩索引為 0 和 4
```

**方向判斷邏輯表**:

| 最大兩索引 | 方向 | 物理含義 |
|------------|------|----------|
| (0, 5) 或 (5, 0) | COR | Row 沿 R-L，Column 沿 S-I |
| (1, 5) 或 (5, 1) | SAG | Row 沿 A-P，Column 沿 S-I |
| (0, 4) 或 (4, 0) | AXI | Row 沿 R-L，Column 沿 A-P |

**重組影像檢測**:
```python
image_type = dicom_ds.get((0x08, 0x08))
if image_type[2] == "REFORMATTED":
    # 在方向後加 'r' 後綴
    # AXI -> AXIr, SAG -> SAGr, COR -> CORr
```

**完整處理流程圖**:
```
讀取 (0020,0037) Image Orientation Patient
        │
        ├── None → 回傳 NullEnum.NULL
        │
        ▼
    四捨五入 + 絕對值
        │
        ▼
    argsort 排序
        │
        ├── 最大兩索引 (0,5)/(5,0) → COR
        ├── 最大兩索引 (1,5)/(5,1) → SAG
        ├── 最大兩索引 (0,4)/(4,0) → AXI
        └── 其他 → NullEnum.NULL
        │
        ▼
    檢查 Image Type[2]
        │
        ├── "REFORMATTED" → 加 'r' 後綴 (AXIr/SAGr/CORr)
        └── 其他 → 保持原方向
```

**數學原理說明**:

Image Orientation Patient 包含兩個單位向量：
- 前三個元素：影像 Row 方向的方向餘弦
- 後三個元素：影像 Column 方向的方向餘弦

標準解剖座標系：
- X 軸：右 (R) → 左 (L)
- Y 軸：前 (A) → 後 (P)
- Z 軸：下 (I) → 上 (S)

| 方向面 | Row 方向 | Column 方向 | 典型向量 |
|--------|----------|-------------|----------|
| Axial | R-L (X) | A-P (Y) | `[1,0,0,0,1,0]` |
| Sagittal | A-P (Y) | S-I (Z) | `[0,1,0,0,0,-1]` |
| Coronal | R-L (X) | S-I (Z) | `[1,0,0,0,0,-1]` |

---

### ContrastProcessingStrategy

```python
class ContrastProcessingStrategy(SeriesProcessingStrategy):
    modality_processing_strategy: ModalityProcessingStrategy = ModalityProcessingStrategy()
    pattern = re.compile(r"(\+C|C\+)", re.IGNORECASE)

    def process(self, dicom_ds: FileDataset) -> Union[BaseEnum, ContrastEnum]:
        # ... 實作
```

**功能**: 判斷影像是否使用對比劑

**DICOM Tags**:
| Tag | 名稱 | 說明 |
|-----|------|------|
| `(0018,0010)` | Contrast/Bolus Agent | 對比劑資訊 |
| `(0008,103E)` | Series Description | 系列描述 |
| `(0008,0060)` | Modality | 用於區分 MR/CT 處理邏輯 |

**處理流程**:

```python
# 1. 判斷模態
modality_enum = self.modality_processing_strategy.process(dicom_ds)

# 2. MR 影像判斷邏輯
if modality_enum == ModalityEnum.MR:
    contrast = dicom_ds.get((0x18, 0x10))  # Contrast Agent
    series_description = dicom_ds.get((0x08, 0x103E)).value

    # 2a. 檢查 Contrast Agent Tag 是否有值
    if contrast and len(str(contrast.value)) > 0:
        return ContrastEnum.CE

    # 2b. 檢查 Series Description 是否包含 "+C" 或 "C+"
    result = self.pattern.search(series_description)
    if result:
        return ContrastEnum.CE

    return ContrastEnum.NE

# 3. CT 影像判斷邏輯
elif modality_enum == ModalityEnum.CT:
    contrast = dicom_ds.get((0x18, 0x10))
    if contrast:
        return ContrastEnum.CE
    else:
        return ContrastEnum.NE

# 4. 非 MR/CT
return NullEnum.NULL
```

**MR 對比判斷流程圖**:
```
讀取 Contrast Agent (0018,0010)
        │
        ├── 有值且非空 → ContrastEnum.CE
        │
        ▼
讀取 Series Description (0008,103E)
        │
        ├── 匹配 "+C" 或 "C+" → ContrastEnum.CE
        │
        └── 都不符合 → ContrastEnum.NE
```

---

### MRAcquisitionTypeProcessingStrategy

```python
class MRAcquisitionTypeProcessingStrategy(SeriesProcessingStrategy):
    mr_acquisition_type_list: List[MRAcquisitionTypeEnum] = MRAcquisitionTypeEnum.to_list()

    def process(self, dicom_ds: FileDataset) -> Union[BaseEnum, ImageOrientationEnum]:
        mr_acquisition_type = dicom_ds.get((0x18, 0x23))
        if mr_acquisition_type:
            for mr_acquisition_type_enum in self.mr_acquisition_type_list:
                if mr_acquisition_type_enum.value == mr_acquisition_type.value:
                    return mr_acquisition_type_enum
        return NullEnum.NULL
```

**功能**: 判斷 MR 影像的採集類型 (2D/3D)

**DICOM Tag**:
| Tag | 名稱 | 可能值 |
|-----|------|--------|
| `(0018,0023)` | MR Acquisition Type | `2D`, `3D` |

**處理流程**:
```
讀取 (0018,0023) MR Acquisition Type
        │
        ├── "2D" → MRAcquisitionTypeEnum.TYPE_2D
        ├── "3D" → MRAcquisitionTypeEnum.TYPE_3D
        └── 無值 → NullEnum.NULL
```

---

## 類別繼承關係

```
ABCMeta (metaclass)
    │
    ▼
ProcessingStrategy (檔案級處理)
    │
    └── (未在 base.py 中實作具體子類)

ABCMeta (metaclass)
    │
    ▼
SeriesProcessingStrategy (系列級分類)
    │
    ├── ModalityProcessingStrategy
    ├── ImageOrientationProcessingStrategy
    ├── ContrastProcessingStrategy
    ├── MRAcquisitionTypeProcessingStrategy
    │
    └── ABC
        │
        ├── MRRenameSeriesProcessingStrategy
        │   └── (所有 MR 系列策略繼承此類)
        │
        └── CTRenameSeriesProcessingStrategy
            └── (所有 CT 系列策略繼承此類)
```

---

## 關鍵 DICOM Tags 總表

| Tag | 名稱 | 用途 | 處理策略 |
|-----|------|------|----------|
| `(0008,0008)` | Image Type | 判斷 ORIGINAL/REFORMATTED | ImageOrientationProcessingStrategy |
| `(0008,0060)` | Modality | 判斷 MR/CT | ModalityProcessingStrategy |
| `(0008,103E)` | Series Description | 對比劑判斷輔助 | ContrastProcessingStrategy |
| `(0018,0010)` | Contrast/Bolus Agent | 對比劑主要判斷 | ContrastProcessingStrategy |
| `(0018,0023)` | MR Acquisition Type | 判斷 2D/3D | MRAcquisitionTypeProcessingStrategy |
| `(0020,0037)` | Image Orientation Patient | 計算方向面 | ImageOrientationProcessingStrategy |

---

## 設計模式說明

### 策略模式 (Strategy Pattern)

- **Context**: ConvertManager (在 dicom_rename_mr.py 中)
- **Strategy Interface**: SeriesProcessingStrategy
- **Concrete Strategies**: ModalityProcessingStrategy, ImageOrientationProcessingStrategy 等

**優點**:
1. 解耦分類邏輯與管理邏輯
2. 易於新增新的分類策略
3. 可獨立測試每個策略

### 組合模式

複雜策略（如 T1ProcessingStrategy）內部組合多個基礎策略：
- 使用 ImageOrientationProcessingStrategy 取得方向
- 使用 ContrastProcessingStrategy 取得對比資訊
- 使用 MRAcquisitionTypeProcessingStrategy 取得採集類型
