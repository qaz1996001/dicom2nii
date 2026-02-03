# Converter Pipeline 轉換管線分析

> 檔案路徑:
> - `python/dicom2nii/convert/convert_nifti.py` - DICOM → NIfTI
> - `python/dicom2nii/convert/convert_nifti_to_dicom.py` - NIfTI → DICOM

---

## Part 1: DICOM → NIfTI (convert_nifti.py)

### 概述

使用外部工具 `dcm2niix` 將 DICOM 系列轉換為 NIfTI 格式。

---

### Dicm2NiixConverter 類別

```python
class Dicm2NiixConverter:
    def __init__(self, input_path, output_path):
        self.input_path = pathlib.Path(input_path)
        self.output_path = pathlib.Path(output_path)
        self.exclude_set = {
            MRSeriesRenameEnum.MRAVR_BRAIN.value,
            MRSeriesRenameEnum.MRAVR_NECK.value,
        }
```

**排除的系列**: MRAVR 系列 (VR 重建影像不適合轉 NIfTI)

---

### run_cmd()

```python
def run_cmd(self, output_series_path, series_path):
    # 建立完整輸出檔案路徑
    output_series_file_path = pathlib.Path(f"{str(output_series_path)}.nii.gz")

    # 構建 dcm2niix 命令
    cmd_str = f"dcm2niix -z y -f {output_series_path.name} -o {output_series_path.parent} {series_path}"

    # 執行命令
    completed_process = subprocess.run(cmd_str, shell=True, capture_output=True)

    # 解析輸出取得實際產生的檔案路徑
    pattern = re.compile(r"DICOM as (.*)\s[(]", flags=re.MULTILINE)
    match_result = pattern.search(completed_process.stdout.decode())
    str_result = match_result.groups()[0]
    dcm2niix_output_path = pathlib.Path(f"{str_result}.nii.gz")

    # 重命名為預期的檔案名稱
    if dcm2niix_output_path.name != output_series_path:
        try:
            dcm2niix_output_path.rename(output_series_file_path)
            # 同時重命名 JSON sidecar
            dcm2niix_json_path = pathlib.Path(str(dcm2niix_output_path).replace(".nii.gz", ".json"))
            output_series_json_path = pathlib.Path(str(output_series_file_path).replace(".nii.gz", ".json"))
            dcm2niix_json_path.rename(output_series_json_path)
        except FileExistsError:
            print(rf"FileExistsError {series_path}")

    return str_result
```

**dcm2niix 參數說明**:
| 參數 | 說明 |
|------|------|
| `-z y` | 輸出壓縮的 .nii.gz |
| `-f {name}` | 輸出檔案名稱 |
| `-o {dir}` | 輸出目錄 |

**輸出解析**:
dcm2niix 輸出格式: `Convert DICOM as /path/to/output (seriesXXX)`
使用正則表達式 `DICOM as (.*)\s[(]` 提取實際路徑

---

### copy_meta_dir()

```python
def copy_meta_dir(self, study_path: pathlib.Path):
    meta_path = study_path.joinpath(".meta")
    output_study_path = pathlib.Path(
        f"{str(study_path).replace(str(study_path.parent), str(self.output_path))}"
    )
    if meta_path.exists():
        shutil.copytree(meta_path, output_study_path.joinpath(".meta"), dirs_exist_ok=True)
```

**功能**: 複製 `.meta` 目錄到輸出位置 (目前被註解未使用)

---

### convert_dicom_to_nifti()

```python
def convert_dicom_to_nifti(self, executor: Executor = None):
    # 1. 找到所有 DICOM 檔案
    instances = list(self.input_path.rglob("*.dcm"))

    # 2. 取得 Study 列表 (去重)
    study_list = list(set(list(map(lambda x: x.parent.parent, instances))))

    nifti_study_path_set = set()

    for study_path in study_list:
        # 3. 過濾 .meta 目錄
        series_list = list(
            filter(
                lambda series_path: series_path.name != ".meta",
                study_path.iterdir(),
            )
        )

        for series_path in series_list:
            # 4. 排除特定系列
            if series_path.name in self.exclude_set:
                continue

            # 5. 計算輸出路徑
            output_series_path = pathlib.Path(
                f"{str(series_path).replace(str(study_path.parent), str(self.output_path))}"
            )
            output_series_file_path = pathlib.Path(f"{str(output_series_path)}.nii.gz")

            # 6. 記錄 Study 路徑
            if output_series_path.parent not in nifti_study_path_set:
                nifti_study_path_set.add(output_series_path.parent)

            # 7. 跳過已存在的檔案
            if output_series_file_path.exists():
                continue
            else:
                # 8. 建立目錄並執行轉換
                os.makedirs(output_series_path.parent, exist_ok=True)
                self.run_cmd(output_series_path=output_series_path, series_path=series_path)

    return nifti_study_path_set
```

**處理流程**:
```
Input:
├── Study1/
│   ├── T1BRAVO_AXI/
│   │   ├── IM-0001-0001.dcm
│   │   └── ...
│   └── T2FLAIR_AXI/
│       └── ...
└── Study2/
    └── ...

Output:
├── Study1/
│   ├── T1BRAVO_AXI.nii.gz
│   ├── T1BRAVO_AXI.json
│   ├── T2FLAIR_AXI.nii.gz
│   └── T2FLAIR_AXI.json
└── Study2/
    └── ...
```

---

### CLI 入口

```python
if __name__ == "__main__":
    args = parse_arguments()
    work = min(8, max(1, args.work))  # 限制 1-8
    executor = ProcessPoolExecutor(max_workers=work)
    with executor:
        converter = Dicm2NiixConverter(input_path=args.input, output_path=args.output)
        converter.convert_dicom_to_nifti(executor=executor)
```

**命令列參數**:
```
python convert_nifti.py -i <input_dicom> -o <output_nifti> --work 4
```

---

## Part 2: NIfTI → DICOM (convert_nifti_to_dicom.py)

### 概述

將 NIfTI 影像轉換回 DICOM 格式，使用先前儲存的 metadata JSON 重建 header。

---

### Nifti2DicmConverter 類別

```python
class Nifti2DicmConverter:
    study_folder_name_pattern = re.compile(
        "^(\d{8})_(\d{8})_(MR|CT)_(.*)$", re.IGNORECASE
    )

    def __init__(self, input_path, output_path):
        self.input_path = pathlib.Path(input_path)
        self.output_path = pathlib.Path(output_path)
        self.exclude_set = {
            MRSeriesRenameEnum.MRAVR_BRAIN,
            MRSeriesRenameEnum.MRAVR_NECK,
            MRSeriesRenameEnum.DTI32D,
            MRSeriesRenameEnum.DTI64D,
            MRSeriesRenameEnum.RESTING,
            MRSeriesRenameEnum.RESTING2000,
        }
```

**排除的系列**: VR 重建、DTI、fMRI (功能性影像)

**Study 資料夾名稱格式**: `{PatientID}_{StudyDate}_{Modality}_{AccessionNumber}`

---

### nii_to_dicom()

```python
def nii_to_dicom(
    self,
    nifti_file_path: pathlib.Path,
    meta_file_path: pathlib.Path,
    output_folder_path: pathlib.Path,
):
    # 1. 跳過非軸向影像
    if "COR" in nifti_file_path.name or "SAG" in nifti_file_path.name:
        return

    # 2. 載入 NIfTI
    nifti_obj = nib.load(str(nifti_file_path))
    nifti_array = nifti_obj.get_fdata().round(0).astype(np.int16)
    nifti_obj_axcodes = tuple(nib.aff2axcodes(nifti_obj.affine))
    pixdim = nifti_obj.header.get("pixdim")

    # 3. 方向校正
    if pixdim[0] == -1:
        nifti_array = self.do_reorientation(nifti_array, nifti_obj_axcodes, ("S", "P", "L"))
    elif pixdim[0] == 1 and nifti_obj_axcodes == ("R", "A", "S"):
        nifti_array = self.do_reorientation(nifti_array, nifti_obj_axcodes, ("S", "P", "L"))

    # 4. 載入 metadata
    with open(f"{meta_file_path}", encoding="utf8") as file:
        orjson_dict = orjson.loads(file.read())

    # 5. 重建 DICOM header
    dicom_header_list = []
    exclude_dicom_tag_set = {"0018A001", "00081070", "00081110"}
    for key, value in orjson_dict.items():
        if len(value) == nifti_array.shape[0]:  # 切片數量匹配
            dicom_header_list.append(Dataset.from_json(value[0]))
            for i in range(1, len(value)):
                temp_dicom_header = Dataset.from_json(value[0])
                temp_orjson_dict = value[i]
                for j_key, j_value in temp_orjson_dict.items():
                    if j_key in exclude_dicom_tag_set:
                        continue
                    idx_1 = int(j_key[:4], base=16)
                    idx_2 = int(j_key[4:], base=16)
                    temp_dicom_header[idx_1, idx_2].value = j_value
                dicom_header_list.append(temp_dicom_header)
            break

    # 6. 按位置排序
    if dicom_header_list[0].get((0x0020, 0x0032)):
        new_list = sorted(dicom_header_list, key=lambda x: x[0x0020, 0x0032].value[-1])
    else:
        new_list = sorted(dicom_header_list, key=lambda x: x[0x0020, 0x0013].value)

    # 7. 寫入 DICOM 檔案
    os.makedirs(str(output_folder_path / meta_file_path.stem), exist_ok=True)
    for i in range(len(new_list)):
        ds = new_list[i]
        arr = nifti_array[i]
        ds.PixelData = arr.tobytes()
        ds.is_little_endian = True
        ds.is_implicit_VR = True
        ds.save_as(f"{output_folder_path}/{meta_file_path.stem}/{ds.SOPInstanceUID}.dcm")
```

---

### 方向校正方法

```python
@classmethod
def compute_orientation(cls, init_axcodes, final_axcodes):
    ornt_init = nib.orientations.axcodes2ornt(init_axcodes)
    ornt_fin = nib.orientations.axcodes2ornt(final_axcodes)
    ornt_transf = nib.orientations.ornt_transform(ornt_init, ornt_fin)
    return ornt_transf, ornt_init, ornt_fin

@classmethod
def do_reorientation(cls, data_array, init_axcodes, final_axcodes):
    ornt_transf, ornt_init, ornt_fin = cls.compute_orientation(init_axcodes, final_axcodes)
    if np.array_equal(ornt_init, ornt_fin):
        return data_array
    return nib.orientations.apply_orientation(data_array, ornt_transf)
```

**方向碼說明**:
| 碼 | 含義 |
|---|------|
| R | Right |
| L | Left |
| A | Anterior |
| P | Posterior |
| S | Superior |
| I | Inferior |

**目標方向**: `(S, P, L)` - DICOM 標準方向

---

### run()

```python
def run(self, executor: Union[ThreadPoolExecutor, None] = None):
    is_dir_flag = all(list(map(lambda x: x.is_dir(), self.input_path.iterdir())))

    if is_dir_flag:
        # 多 Study 處理
        for study_path in self.input_path.iterdir():
            nifti_file_path_list = list(
                filter(lambda x: x.name.endswith("nii.gz"), study_path.iterdir())
            )
            for nifti_file_path in nifti_file_path_list:
                meta_file_name = nifti_file_path.name.replace("nii.gz", "jsonlines")
                meta_folder_path = nifti_file_path.parent.joinpath(".meta")
                meta_file_path = meta_folder_path.joinpath(meta_file_name)

                if meta_file_path.stem in self.exclude_set:
                    continue

                output_folder_path = self.output_path.joinpath(nifti_file_path.parent.name)
                self.nii_to_dicom(
                    nifti_file_path=nifti_file_path,
                    meta_file_path=meta_file_path,
                    output_folder_path=output_folder_path,
                )
    else:
        # 單 Study 處理
        # ... 類似邏輯
```

---

## 完整管線流程

```
┌─────────────────────────────────────────────────────────────────────────┐
│                          完整轉換管線                                    │
└─────────────────────────────────────────────────────────────────────────┘

Step 1: DICOM 重命名
┌─────────────────────────────────────────────────────────────────────────┐
│  python dicom_rename_mr.py -i raw_dicom -o renamed_dicom --work 4      │
│                                                                         │
│  ┌─────────────────┐         ┌─────────────────────────────────────┐   │
│  │ raw_dicom/      │  ────►  │ renamed_dicom/                      │   │
│  │ └── random/     │         │ └── PatientID_Date_MR_AccNum/       │   │
│  │     └── *.dcm   │         │     ├── T1BRAVO_AXI/                │   │
│  │                 │         │     ├── T2FLAIR_AXI/                │   │
│  │                 │         │     └── DWI0/                       │   │
│  └─────────────────┘         └─────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
                                        │
                                        ▼
Step 2: DICOM 後處理
┌─────────────────────────────────────────────────────────────────────────┐
│  python dicom_rename_mr_postprocess.py -i renamed_dicom                │
│                                                                         │
│  ┌─────────────────────────────────────┐                               │
│  │ renamed_dicom/                      │                               │
│  │ └── PatientID_Date_MR_AccNum/       │                               │
│  │     ├── T1BRAVO_AXI/                │  ◄── Age/Time 修正           │
│  │     ├── ADC/                        │  ◄── 空間資訊補充             │
│  │     └── .meta/                      │  ◄── JSON metadata 生成      │
│  │         └── *.jsonlines             │                               │
│  └─────────────────────────────────────┘                               │
└─────────────────────────────────────────────────────────────────────────┘
                                        │
                                        ▼
Step 3: DICOM → NIfTI
┌─────────────────────────────────────────────────────────────────────────┐
│  python convert_nifti.py -i renamed_dicom -o nifti --work 4            │
│                                                                         │
│  ┌─────────────────────────────────────┐     ┌─────────────────────┐   │
│  │ renamed_dicom/                      │     │ nifti/              │   │
│  │ └── PatientID_.../                  │ ──► │ └── PatientID_.../  │   │
│  │     ├── T1BRAVO_AXI/                │     │     ├── T1BRAVO_AXI │   │
│  │     │   └── *.dcm                   │     │     │   .nii.gz     │   │
│  │     └── ...                         │     │     └── ...         │   │
│  └─────────────────────────────────────┘     └─────────────────────┘   │
│                                                                         │
│  使用 dcm2niix -z y -f {name} -o {dir} {input}                         │
└─────────────────────────────────────────────────────────────────────────┘
                                        │
                                        ▼
Step 4: NIfTI 後處理
┌─────────────────────────────────────────────────────────────────────────┐
│  python convert_nifti_postprocess.py -i nifti                          │
│                                                                         │
│  ┌─────────────────────────────────────┐                               │
│  │ nifti/                              │                               │
│  │ └── PatientID_.../                  │                               │
│  │     ├── T1BRAVO_AXI.nii.gz          │  ◄── 刪除小檔案              │
│  │     ├── SWANa.nii.gz → SWAN_2       │  ◄── 重命名後綴              │
│  │     └── ADC.nii.gz                  │  ◄── header 修正             │
│  └─────────────────────────────────────┘                               │
└─────────────────────────────────────────────────────────────────────────┘
                                        │
                                        ▼
Step 5 (可選): NIfTI → DICOM
┌─────────────────────────────────────────────────────────────────────────┐
│  python convert_nifti_to_dicom.py -i nifti -o dicom_from_nifti         │
│                                                                         │
│  需要 .meta 目錄中的 jsonlines 檔案                                    │
│                                                                         │
│  ┌─────────────────────────────────────┐     ┌─────────────────────┐   │
│  │ nifti/                              │     │ dicom_from_nifti/   │   │
│  │ └── PatientID_.../                  │ ──► │ └── PatientID_.../  │   │
│  │     ├── T1BRAVO_AXI.nii.gz          │     │     └── T1BRAVO_AXI │   │
│  │     └── .meta/                      │     │         └── *.dcm   │   │
│  │         └── T1BRAVO_AXI.jsonlines   │     │                     │   │
│  └─────────────────────────────────────┘     └─────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## 排除列表彙總

### DICOM → NIfTI 排除

| 系列 | 原因 |
|------|------|
| MRAVR_BRAIN | VR 重建，非體積資料 |
| MRAVR_NECK | VR 重建，非體積資料 |

### NIfTI → DICOM 排除

| 系列 | 原因 |
|------|------|
| MRAVR_BRAIN | VR 重建 |
| MRAVR_NECK | VR 重建 |
| DTI32D | 擴散張量特殊格式 |
| DTI64D | 擴散張量特殊格式 |
| RESTING | fMRI 時序資料 |
| RESTING2000 | fMRI 時序資料 |

---

## 外部依賴

| 工具 | 用途 | 安裝要求 |
|------|------|----------|
| dcm2niix | DICOM → NIfTI | 必須在 PATH 中 |
| nibabel | NIfTI 讀寫 | `pip install nibabel` |
| pydicom | DICOM 讀寫 | `pip install pydicom` |
| orjson | JSON 高效解析 | `pip install orjson` |
