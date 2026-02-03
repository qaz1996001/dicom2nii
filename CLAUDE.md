# CLAUDE.md

## Project Overview

**專案名稱**: dicom2nii
**用途**: DICOM 醫學影像轉 NIfTI 格式，含 MR/CT 序列智能分類與重命名
**技術棧**: Python 3.11, pydicom, nibabel, SimpleITK, dcm2niix (external)

## Development Commands

```bash
# Install dependencies
uv sync

# Run conversion pipeline
python main.py --input_dicom <path> --output_dicom <path> --output_nifti <path> --work 4

# Alternative entry point
python -m python.dicom2nii.main
```

### Git 工作流
```bash
git checkout -b feature/[name]
git commit -m "type(scope): description"
# Types: feat, fix, refactor, docs, test
```

**External**: Requires `dcm2niix` in PATH.

## Verification Commands

**🎯 核心原則**: 每次修改後必須執行驗證

### 必執行驗證
```bash
# 型別檢查
uvx pyright python/

# Lint & Format
uvx ruff check python/ --fix
uvx ruff format python/

# 測試 (如有)
uv run pytest
```

### 驗證清單
- [ ] 無型別錯誤
- [ ] Lint 無警告
- [ ] 程式可正常執行

## Anti-Patterns & Learnings

**📝 活文件規則**: Claude 犯錯時立即新增記錄

### 錯誤行為紀錄
| 日期 | ❌ 錯誤行為 | ✅ 正確做法 |
|------|------------|------------|
| - | - | - |

### 禁止事項
- ❌ 使用 `pip install`（改用 `uv add`）
- ❌ 直接在 master 分支開發
- ❌ 跳過型別檢查
- ❌ 修改 `config.py` enum 而不更新對應策略

## Architecture

### Strategy Pattern
```
ProcessingStrategy (abstract)
└── SeriesProcessingStrategy (abstract)
    ├── ModalityProcessingStrategy (CT/MR)
    ├── ImageOrientationProcessingStrategy (SAG/COR/AXI)
    ├── ContrastProcessingStrategy (CE/NE)
    ├── MRAcquisitionTypeProcessingStrategy (2D/3D)
    ├── MRRenameSeriesProcessingStrategy → 20+ strategies
    └── CTRenameSeriesProcessingStrategy
```

### Key Files
| File | Purpose |
|------|---------|
| `convert/base.py` | Abstract strategy base classes |
| `convert/config.py` | Enum definitions (300+ values) |
| `convert/dicom_rename_mr.py` | MR strategies + ConvertManager |
| `convert/convert_nifti.py` | dcm2niix wrapper |

### Pipeline
1. **MR Rename** → 2. **Post-process** → 3. **List DICOM** → 4. **Convert NIfTI**

### Adding New Series Types
1. Add enum to `config.py`
2. Create strategy in `dicom_rename_mr.py`
3. Implement `process()` method
4. Register in `ConvertManager`

### Enums
- `ModalityEnum`: CT, MR
- `MRSeriesRenameEnum`: CVR, RESTING, DSC_RAW, DTI32D, DWI, SWAN, etc.
- `T1SeriesRenameEnum` / `T2SeriesRenameEnum`: T1/T2 with plane + contrast
- `ImageOrientationEnum`: SAG, AXI, COR (+r suffix for reformatted)
- `ContrastEnum`: CE, NE

## Concurrency

`ProcessPoolExecutor` for parallel processing. Configure via `--work` flag (default: 4).
