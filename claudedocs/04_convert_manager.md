# ConvertManager 核心邏輯分析

> 檔案路徑: `python/dicom2nii/convert/dicom_rename_mr.py` (行 2406-2644)

## 概述

`ConvertManager` 是 DICOM 系列重命名的核心管理類別，負責協調所有處理策略並執行檔案複製與重命名操作。

---

## 類別結構

```python
class ConvertManager:
    # 類別屬性 (靜態)
    modality_processing_strategy: ModalityProcessingStrategy
    mr_acquisition_type_processing_strategy: MRAcquisitionTypeProcessingStrategy
    processing_strategy_list: List[MRRenameSeriesProcessingStrategy]

    # 實例屬性
    _input_path: pathlib.Path
    output_path: pathlib.Path
```

---

## 類別屬性

### 處理策略列表

```python
processing_strategy_list: List[MRRenameSeriesProcessingStrategy] = [
    DwiProcessingStrategy(),
    ADCProcessingStrategy(),
    EADCProcessingStrategy(),
    SWANProcessingStrategy(),
    ESWANProcessingStrategy(),
    MRABrainProcessingStrategy(),
    MRANeckProcessingStrategy(),
    MRAVRBrainProcessingStrategy(),
    MRAVRNeckProcessingStrategy(),
    T1ProcessingStrategy(),
    T2ProcessingStrategy(),
    ASLProcessingStrategy(),
    DSCProcessingStrategy(),
    RestingProcessingStrategy(),
    CVRProcessingStrategy(),
    DTIProcessingStrategy(),
]
```

**策略執行順序的設計意圖**:
1. 專用策略在前 (DWI, ADC, SWAN, MRA 等)
2. 泛用策略在後 (T1, T2)
3. 先匹配到的策略優先，避免泛用策略誤捕獲

---

## 初始化

```python
def __init__(
    self,
    input_path: Union[str, pathlib.Path],
    output_path: Union[str, pathlib.Path],
    *args,
    **kwargs,
):
    self._input_path = pathlib.Path(input_path)
    self.output_path = pathlib.Path(output_path)
```

**參數**:
- `input_path`: 原始 DICOM 資料夾路徑
- `output_path`: 重命名後 DICOM 輸出路徑

---

## 核心方法

### get_study_folder_name (靜態方法)

```python
@staticmethod
def get_study_folder_name(dicom_ds: FileDataset) -> str:
    modality = str(dicom_ds[0x08, 0x60].value).strip()      # Modality
    patient_id = str(dicom_ds[0x10, 0x20].value).strip()    # Patient ID
    accession_number = str(dicom_ds[0x08, 0x50].value).strip()  # Accession Number
    study_date = dicom_ds.get((0x08, 0x20), None)           # Study Date

    if study_date is None:
        return None
    else:
        study_date = str(study_date.value).strip()

    return f"{patient_id}_{study_date}_{modality}_{accession_number}"
```

**功能**: 生成標準化的 Study 資料夾名稱

**輸出格式**: `{PatientID}_{StudyDate}_{Modality}_{AccessionNumber}`

**範例**: `05470905_20220616_MR_21106150005`

**使用的 DICOM Tags**:
| Tag | 名稱 | 範例值 |
|-----|------|--------|
| `(0008,0020)` | Study Date | `20220616` |
| `(0008,0050)` | Accession Number | `21106150005` |
| `(0008,0060)` | Modality | `MR` |
| `(0010,0020)` | Patient ID | `05470905` |

---

### get_output_study (靜態方法)

```python
@staticmethod
def get_output_study(dicom_ds: FileDataset, output_path: pathlib.Path) -> pathlib.Path:
    study_folder_name = ConvertManager.get_study_folder_name(dicom_ds=dicom_ds)

    # 避免重複嵌套
    if output_path.name == study_folder_name:
        return output_path

    if study_folder_name:
        output_study = output_path.joinpath(study_folder_name)
        return output_study

    return None
```

**功能**: 計算輸出 Study 路徑

---

### rename_dicom_path

```python
def rename_dicom_path(self, dicom_ds: FileDataset) -> str:
    # 1. 取得模態
    modality_enum = self.modality_processing_strategy.process(dicom_ds=dicom_ds)

    # 2. 取得採集類型
    mr_acquisition_type_enum = self.mr_acquisition_type_processing_strategy.process(
        dicom_ds=dicom_ds
    )

    # 3. 遍歷策略列表
    for processing_strategy in self.processing_strategy_list:
        # 3a. 檢查模態匹配
        if modality_enum == processing_strategy.modality:
            # 3b. 檢查採集類型匹配
            for mr_acquisition_type in processing_strategy.mr_acquisition_type:
                if mr_acquisition_type_enum == mr_acquisition_type:
                    # 3c. 執行策略
                    series_enum = processing_strategy.process(dicom_ds=dicom_ds)
                    if series_enum is not NullEnum.NULL:
                        return series_enum.value

    return ""  # 無法分類
```

**功能**: 根據 DICOM 內容決定系列重命名

**處理流程圖**:
```
                    ┌─────────────────┐
                    │  讀取 DICOM DS  │
                    └────────┬────────┘
                             │
              ┌──────────────┴──────────────┐
              │                             │
              ▼                             ▼
    ┌─────────────────┐          ┌──────────────────┐
    │ 取得 Modality   │          │ 取得 Acq Type    │
    │ (MR/CT)         │          │ (2D/3D/NULL)     │
    └────────┬────────┘          └────────┬─────────┘
             │                            │
             └────────────┬───────────────┘
                          │
                          ▼
              ┌───────────────────────┐
              │ 遍歷 processing_      │
              │ strategy_list         │
              └───────────┬───────────┘
                          │
              ┌───────────┴───────────┐
              │ 策略 modality 匹配?   │
              └───────────┬───────────┘
                     yes  │  no → 下一個策略
                          │
              ┌───────────┴───────────┐
              │ 策略 acq_type 匹配?   │
              └───────────┬───────────┘
                     yes  │  no → 下一個 acq_type
                          │
              ┌───────────┴───────────┐
              │ 執行 strategy.process │
              └───────────┬───────────┘
                          │
              ┌───────────┴───────────┐
              │ 回傳非 NullEnum.NULL? │
              └───────────┬───────────┘
                     yes  │  no → 下一個策略
                          │
                          ▼
              ┌───────────────────────┐
              │ 回傳 series_enum.value│
              └───────────────────────┘
```

---

### rename_process

```python
def rename_process(self, instances, *args, **kwargs):
    try:
        # 1. 讀取 DICOM (不載入像素資料)
        dicom_ds = dcmread(str(instances), stop_before_pixels=True, force=True)

        # 2. 取得輸出 Study 路徑
        output_study = self.get_output_study(
            dicom_ds=dicom_ds, output_path=self.output_path
        )

        if output_study:
            # 3. 取得重命名後的系列名稱
            rename_series = self.rename_dicom_path(dicom_ds=dicom_ds)

            if len(rename_series) > 0:
                # 4. 建立目錄結構
                os.makedirs(output_study, exist_ok=True)
                output_study_series = output_study.joinpath(rename_series)

                if not output_study_series.exists():
                    output_study_series.mkdir(exist_ok=True)

                # 5. 複製檔案
                output_study_instances = output_study_series.joinpath(instances.name)
                if not output_study_instances.exists():
                    shutil.copyfile(instances, output_study_instances)

            return output_study

    except (pydicom.errors.InvalidDicomError, pydicom.errors.BytesLengthException):
        print(f"except {instances}")
    except Exception:
        print(traceback.format_exc())
        print("Unknown except")
```

**功能**: 處理單一 DICOM 檔案的重命名與複製

**輸出目錄結構**:
```
output_path/
└── {PatientID}_{StudyDate}_{Modality}_{AccessionNumber}/
    ├── T1BRAVO_AXI/
    │   ├── IM-0001-0001.dcm
    │   ├── IM-0001-0002.dcm
    │   └── ...
    ├── T2FLAIR_AXI/
    │   └── ...
    └── DWI0/
        └── ...
```

**錯誤處理**:
- `InvalidDicomError`: 無效 DICOM 檔案
- `BytesLengthException`: 檔案損壞
- 其他異常: 列印堆疊追蹤

---

### run_with_work

```python
def run_with_work(self, work: int):
    """使用 work 參數運行"""
    if work > 0:
        with ProcessPoolExecutor(max_workers=work) as executor:
            return self.run(executor)
    else:
        return self.run(None)
```

**功能**: 根據 work 參數決定是否使用並行處理

---

### run

```python
def run(self, executor: Union[ProcessPoolExecutor, None] = None):
    # 判斷輸入是目錄還是單一 Study
    is_dir_flag = all(list(map(lambda x: x.is_dir(), self.input_path.iterdir())))
    output_study_set = set()

    if is_dir_flag:
        # 多個 Study 目錄
        for sub_dir in self.input_path.iterdir():
            instances_list = list(sub_dir.rglob("*.dcm"))
            if executor:
                results = list(
                    tqdm(
                        executor.map(self.rename_process, instances_list),
                        total=len(instances_list),
                        desc=f"dir:{sub_dir.name}",
                    )
                )
                for result in results:
                    if isinstance(result, set):
                        output_study_set.update(result)
                    else:
                        output_study_set.add(result)
            else:
                # 序列處理
                for instances in tqdm(instances_list, ...):
                    output_study = self.rename_process(instances=instances)
                    if output_study not in output_study_set:
                        output_study_set.add(output_study)
    else:
        # 單一 Study
        instances_list = list(self.input_path.rglob("*.dcm"))
        # ... 類似處理

    return output_study_set
```

**功能**: 主執行流程

**處理模式**:
1. **多 Study 目錄模式**: `input_path` 下有多個子目錄
2. **單 Study 模式**: `input_path` 直接包含 DICOM 檔案

**並行處理**:
- 使用 `ProcessPoolExecutor` 進行多進程並行
- 使用 `tqdm` 顯示進度條

---

## 完整處理流程圖

```
                         ┌─────────────────────┐
                         │   ConvertManager    │
                         │   __init__()        │
                         └──────────┬──────────┘
                                    │
                                    ▼
                         ┌─────────────────────┐
                         │   run()             │
                         └──────────┬──────────┘
                                    │
                    ┌───────────────┴───────────────┐
                    │                               │
                    ▼                               ▼
         ┌────────────────────┐        ┌────────────────────┐
         │ 多 Study 目錄模式   │        │ 單 Study 模式      │
         │ (遍歷子目錄)        │        │                    │
         └─────────┬──────────┘        └─────────┬──────────┘
                   │                             │
                   └──────────────┬──────────────┘
                                  │
                                  ▼
                   ┌──────────────────────────────┐
                   │ rglob("*.dcm")               │
                   │ 遞迴搜尋所有 DICOM 檔案      │
                   └──────────────┬───────────────┘
                                  │
                    ┌─────────────┴─────────────┐
                    │                           │
                    ▼                           ▼
         ┌────────────────────┐      ┌────────────────────┐
         │ executor.map()     │      │ 序列 for 迴圈      │
         │ (並行處理)          │      │ (單執行緒)         │
         └─────────┬──────────┘      └─────────┬──────────┘
                   │                           │
                   └────────────┬──────────────┘
                                │
                                ▼
                   ┌──────────────────────────────┐
                   │ rename_process()             │
                   │ ├── dcmread()                │
                   │ ├── get_output_study()       │
                   │ ├── rename_dicom_path()      │
                   │ ├── os.makedirs()            │
                   │ └── shutil.copyfile()        │
                   └──────────────┬───────────────┘
                                  │
                                  ▼
                   ┌──────────────────────────────┐
                   │ rename_dicom_path()          │
                   │ ├── modality_processing      │
                   │ ├── mr_acquisition_type      │
                   │ └── 遍歷 processing_         │
                   │     strategy_list            │
                   └──────────────────────────────┘
```

---

## Input/Output Property

```python
@property
def input_path(self):
    return self._input_path

@input_path.setter
def input_path(self, value: str):
    self._input_path = pathlib.Path(value)
```

**說明**: 提供 `input_path` 的 getter/setter，自動轉換為 `pathlib.Path`

---

## 使用範例

### CLI 使用

```python
# 在 dicom_rename_ct.py 中
args = parse_arguments()
work = min(8, max(1, args.work))  # 限制 1-8 個 worker
executor = ThreadPoolExecutor(max_workers=work)
with executor:
    convert_manager = ConvertManager(input_path=input_path, output_path=output_path)
    convert_manager.run(executor=executor)
```

### 程式碼直接調用

```python
from dicom2nii.convert import ConvertManager

manager = ConvertManager(
    input_path="/path/to/raw_dicom",
    output_path="/path/to/renamed_dicom"
)

# 單執行緒
manager.run(executor=None)

# 多執行緒 (4 workers)
manager.run_with_work(work=4)
```

---

## 效能考量

1. **讀取優化**: `stop_before_pixels=True` 避免載入像素資料
2. **並行處理**: 使用 `ProcessPoolExecutor` 進行多進程處理
3. **重複檢查**: 檢查輸出檔案是否已存在，避免重複複製
4. **進度顯示**: 使用 `tqdm` 顯示處理進度

---

## 注意事項

1. **策略順序重要**: 專用策略必須在泛用策略之前
2. **路徑處理**: 使用 `pathlib.Path` 確保跨平台相容
3. **錯誤容忍**: 捕獲 DICOM 讀取錯誤，繼續處理其他檔案
4. **記憶體管理**: 不載入像素資料，僅讀取 header
