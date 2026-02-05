# Reporting 報表生成分析

> 檔案路徑:
> - `python/dicom2nii/convert/list_dicom.py` - DICOM 報表
> - `python/dicom2nii/convert/list_nii.py` - NIfTI 報表

---

## Part 1: DICOM 報表 (list_dicom.py)

### 概述

生成 DICOM 資料的彙總報表，包含兩種類型：
1. **Study 報表**: 以 Study 為單位的系列存在性矩陣
2. **Series 報表**: 詳細的系列 metadata 資訊

---

### get_dicom_data()

```python
def get_dicom_data(dicom_ds: FileDataset):
    patients_id = dicom_ds[0x10, 0x20].value      # Patient ID
    gender = dicom_ds[0x10, 0x40].value           # Patient Sex
    birth_date = dicom_ds[0x10, 0x30].value       # Patient Birth Date
    studies_date = dicom_ds[0x08, 0x20].value     # Study Date
    studies_time = dicom_ds[0x08, 0x30].value     # Study Time
    studies_description = dicom_ds[0x08, 0x1030].value  # Study Description
    accession_number = dicom_ds[0x08, 0x50].value # Accession Number
    series_date = dicom_ds[0x08, 0x21].value      # Series Date
    series_time = dicom_ds[0x08, 0x31].value      # Series Time
    modality = dicom_ds[0x08, 0x60].value         # Modality

    # 時間格式清理
    if "." in studies_time:
        studies_time = studies_time.split(".")[0]
    if "." in series_time:
        series_time = series_time.split(".")[0]

    return dict(
        patient_id=patients_id,
        gender=gender,
        birth_date=birth_date,
        study_date=studies_date,
        study_time=studies_time,
        study_description=studies_description,
        accession_number=accession_number,
        series_date=series_date,
        series_time=series_time,
        modality=modality,
    )
```

**擷取的 DICOM Tags**:
| Tag | 名稱 | 用途 |
|-----|------|------|
| `(0008,0020)` | Study Date | Study 識別 |
| `(0008,0021)` | Series Date | Series 識別 |
| `(0008,0030)` | Study Time | 時序資訊 |
| `(0008,0031)` | Series Time | 時序資訊 |
| `(0008,0050)` | Accession Number | Study 識別 |
| `(0008,0060)` | Modality | 影像類型 |
| `(0008,1030)` | Study Description | 描述資訊 |
| `(0010,0020)` | Patient ID | 病患識別 |
| `(0010,0030)` | Patient Birth Date | 人口學資訊 |
| `(0010,0040)` | Patient Sex | 人口學資訊 |

---

### list_dicom_study()

```python
def list_dicom_study(data_path: pathlib.Path) -> pd.DataFrame:
    dicom_folder_list = []
    for study_path in list(data_path.iterdir()):
        series_folder_path_list = list(study_path.iterdir())
        for series_path in series_folder_path_list:
            if series_path.name == ".meta":
                continue
            dicom_folder_list.append([study_path.name, series_path.name, 1])

    df = pd.DataFrame(dicom_folder_list)
    df.columns = ["study_id", "series_name", "count"]

    # 從 study_id 解析欄位
    df["patients_id"] = df["study_id"].map(lambda x: x.split("_")[0])
    df["study_date"] = df["study_id"].map(lambda x: x.split("_")[1])
    df["accession_number"] = df["study_id"].map(lambda x: x.split("_")[-1])

    # 生成 Pivot Table
    df1 = df.pivot_table(
        index=["patients_id", "study_date", "accession_number"],
        columns="series_name",
        aggfunc="count",
    )
    df1.columns = df1.columns.get_level_values("series_name")
    df1 = df1.fillna(0)

    return df1
```

**輸出格式**:
```
                                        ADC  DWI0  DWI1000  T1BRAVO_AXI  T2FLAIR_AXI  SWAN
patients_id  study_date  accession_number
05470905     20220616    21106150005        1.0   1.0      1.0          1.0          1.0   1.0
05470906     20220617    21106150006        0.0   1.0      1.0          1.0          0.0   0.0
```

---

### list_dicom_series()

```python
def list_dicom_series(data_path: pathlib.Path) -> pd.DataFrame:
    series_meta_list = []
    for study_path in data_path.iterdir():
        meta_folder_path = filter(lambda x: x.name == ".meta", study_path.iterdir())
        for meta_path in next(meta_folder_path).iterdir():
            print(meta_path)
            with open(f"{meta_path}", encoding="utf8") as file:
                orjson_dict = orjson.loads(file.read())
                for key, value in orjson_dict.items():
                    dicom_header = Dataset.from_json(value[0])
                    data_dict = get_dicom_data(dicom_ds=dicom_header)
                    data_dict["series_description"] = meta_path.stem
                    series_meta_list.append(data_dict)
    df = pd.DataFrame(series_meta_list)
    return df
```

**輸出格式**:
```
   patient_id gender birth_date study_date study_time    study_description accession_number series_date series_time modality series_description
0    05470905      M   19481009   20220616     141107  MR Brain w/o contrast   21106150005    20220616      142808       MR       T1BRAVO_AXI
1    05470905      M   19481009   20220616     141107  MR Brain w/o contrast   21106150005    20220616      143015       MR      T2FLAIR_AXI
```

---

### list_dicom()

```python
def list_dicom(data_path: pathlib.Path):
    df1 = list_dicom_study(data_path=data_path)
    df2 = list_dicom_series(data_path=data_path)

    # 輸出 Study 報表
    df1.to_excel(
        str(data_path.parent.joinpath(f"{data_path.name}_df_dicom.xlsx")),
        merge_cells=False,
        index=False,
    )
    df1.to_csv(
        str(data_path.parent.joinpath(f"{data_path.name}_df_dicom.csv")),
        index=False
    )

    # 輸出 Series 報表
    df2.to_excel(
        str(data_path.parent.joinpath(f"{data_path.name}_df_series.xlsx")),
        merge_cells=False,
        index=False,
    )
    df2.to_csv(
        str(data_path.parent.joinpath(f"{data_path.name}_df_series.csv")),
        index=False
    )
```

**輸出檔案**:
| 檔案名稱 | 內容 | 格式 |
|----------|------|------|
| `{folder}_df_dicom.xlsx` | Study × Series 矩陣 | Excel |
| `{folder}_df_dicom.csv` | Study × Series 矩陣 | CSV |
| `{folder}_df_series.xlsx` | Series 詳細資訊 | Excel |
| `{folder}_df_series.csv` | Series 詳細資訊 | CSV |

---

## Part 2: NIfTI 報表 (list_nii.py)

### 概述

生成 NIfTI 資料的彙總報表，以 Study 為單位列出所有 NIfTI 檔案。

---

### list_nifti()

```python
def list_nifti(data_path: pathlib.Path):
    nifti_folder_list = []
    for study_path in list(data_path.iterdir()):
        series_path_list = list(study_path.rglob("*.nii.gz"))
        for series_path in series_path_list:
            print(study_path)
            nifti_folder_list.append([study_path.name, series_path.name, 1])

    df = pd.DataFrame(nifti_folder_list)
    df.columns = ["study_id", "series_name", "count"]

    # 從 study_id 解析欄位
    df["patients_id"] = df["study_id"].map(lambda x: x.split("_")[0])
    df["study_date"] = df["study_id"].map(lambda x: x.split("_")[1])
    df["accession_number"] = df["study_id"].map(lambda x: x.split("_")[-1])

    # 生成 Pivot Table
    df1 = df.pivot_table(
        index=["patients_id", "study_date", "accession_number"],
        columns="series_name",
        aggfunc="count",
    )
    df1.columns = df1.columns.get_level_values("series_name")
    df1 = df1.fillna(0)

    # 輸出報表
    df1.to_excel(
        str(data_path.parent.joinpath(f"{data_path.name}_df_nifti.xlsx")),
        merge_cells=False,
    )
```

**輸出檔案**:
| 檔案名稱 | 內容 |
|----------|------|
| `{folder}_df_nifti.xlsx` | Study × NIfTI 檔案矩陣 |

**輸出格式**:
```
                                        ADC.nii.gz  DWI0.nii.gz  DWI1000.nii.gz  T1BRAVO_AXI.nii.gz
patients_id  study_date  accession_number
05470905     20220616    21106150005            1.0          1.0             1.0                1.0
```

---

## 報表流程圖

```
                    ┌─────────────────────────────────┐
                    │         data_path/              │
                    │  └── PatientID_Date_MR_Acc/     │
                    │      ├── T1BRAVO_AXI/           │
                    │      │   └── *.dcm              │
                    │      ├── T2FLAIR_AXI/           │
                    │      └── .meta/                 │
                    │          └── *.jsonlines        │
                    └─────────────┬───────────────────┘
                                  │
                    ┌─────────────┴─────────────┐
                    │                           │
                    ▼                           ▼
          ┌─────────────────────┐    ┌─────────────────────┐
          │ list_dicom_study()  │    │ list_dicom_series() │
          │                     │    │                     │
          │ 掃描目錄結構        │    │ 讀取 .jsonlines    │
          │ 生成 pivot table    │    │ 擷取 metadata      │
          └──────────┬──────────┘    └──────────┬──────────┘
                     │                          │
                     ▼                          ▼
          ┌─────────────────────┐    ┌─────────────────────┐
          │ {name}_df_dicom.xlsx│    │ {name}_df_series.xlsx│
          │ {name}_df_dicom.csv │    │ {name}_df_series.csv │
          │                     │    │                     │
          │ Study × Series 矩陣 │    │ Series 詳細列表     │
          └─────────────────────┘    └─────────────────────┘
```

---

## 資料結構說明

### Study ID 解析

Study 資料夾名稱格式: `{PatientID}_{StudyDate}_{Modality}_{AccessionNumber}`

```python
# 範例: 05470905_20220616_MR_21106150005
df["patients_id"] = df["study_id"].map(lambda x: x.split("_")[0])     # 05470905
df["study_date"] = df["study_id"].map(lambda x: x.split("_")[1])      # 20220616
df["accession_number"] = df["study_id"].map(lambda x: x.split("_")[-1])  # 21106150005
```

### Pivot Table 說明

```python
df1 = df.pivot_table(
    index=["patients_id", "study_date", "accession_number"],  # 行 (Study 識別)
    columns="series_name",                                     # 列 (系列名稱)
    aggfunc="count",                                          # 聚合函數 (計數)
)
```

**結果**: 每個 Study (行) × 每個系列 (列) 的存在性矩陣
- 值 = 1.0: 該 Study 存在該系列
- 值 = 0.0 (NaN 填充): 該 Study 不存在該系列

---

## 使用情境

### 資料品質檢查

1. **缺失系列檢測**: 查看 0 值的儲存格
2. **重複系列檢測**: 查看值 > 1 的儲存格
3. **批量驗證**: 對比預期系列列表與實際存在

### 資料統計

```python
# 統計每個系列的存在率
df1.sum() / len(df1)

# 統計完整 Study 數量 (所有必要系列都存在)
required_series = ['T1BRAVO_AXI', 'T2FLAIR_AXI', 'DWI0', 'ADC']
complete_studies = (df1[required_series] > 0).all(axis=1).sum()
```

### 報表整合

```python
# 合併 DICOM 和 NIfTI 報表比對轉換完整性
df_dicom = pd.read_excel(f"{folder}_df_dicom.xlsx", index_col=[0,1,2])
df_nifti = pd.read_excel(f"{folder}_df_nifti.xlsx", index_col=[0,1,2])

# 比較差異
missing_in_nifti = df_dicom.columns.difference(
    df_nifti.columns.str.replace('.nii.gz', '')
)
```

---

## 模組匯出

```python
# list_dicom.py
__all__ = ["list_dicom", "list_dicom_study", "list_dicom_series"]
```

---

## 依賴

| 套件 | 用途 |
|------|------|
| pandas | DataFrame 處理、Pivot Table、Excel/CSV 輸出 |
| orjson | 高效讀取 JSON metadata |
| pydicom | DICOM Dataset 解析 |
