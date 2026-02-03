"""
DICOM 後處理管理

提供 DICOM 檔案的後處理功能，包括元數據提取、驗證和修正。
"""

import re
from pathlib import Path
from typing import Any, Optional, Union

import orjson
import pydicom
from pydicom import Dataset
from tqdm import tqdm

from ...core.enums import ASLSEQSeriesRenameEnum, DSCSeriesRenameEnum, MRSeriesRenameEnum
from ...core.exceptions import ProcessingError
from ...core.types import ExecutorType


# 排除的 DICOM 標籤（不輸出到元數據）
EXCLUDED_DICOM_TAGS = {
    (0x7FE0, 0x0010),  # PixelData
    (0x0028, 0x1201),  # RedPaletteColorLookupTableData
    (0x0028, 0x1202),  # GreenPaletteColorLookupTableData
    (0x0028, 0x1203),  # BluePaletteColorLookupTableData
    (0x0028, 0x3010),  # VOILUTSequence
    (0x5200, 0x9229),  # SharedFunctionalGroupsSequence
    (0x5200, 0x9230),  # PerFrameFunctionalGroupsSequence
    (0x0018, 0x9117),  # MRDiffusionSequence
    (0x0008, 0x1140),  # ReferencedImageSequence
    (0x0008, 0x1115),  # ReferencedSeriesSequence
    (0x0020, 0x4000),  # ImageComments
    (0x0008, 0x2112),  # SourceImageSequence
    (0x0040, 0x0275),  # RequestAttributesSequence
    (0x0010, 0x2180),  # Occupation
    (0x0010, 0x21B0),  # AdditionalPatientHistory
    (0x0010, 0x4000),  # PatientComments
    (0x0032, 0x1032),  # RequestingPhysician
    (0x0032, 0x1060),  # RequestedProcedureDescription
    (0x0040, 0x0007),  # ScheduledProcedureStepDescription
    (0x0040, 0x0009),  # ScheduledProcedureStepID
    (0x0040, 0x1001),  # RequestedProcedureID
    (0x0008, 0x0050),  # AccessionNumber - 需要保留
    (0x0008, 0x0080),  # InstitutionName
    (0x0008, 0x0081),  # InstitutionAddress
    (0x0008, 0x1010),  # StationName
    (0x0008, 0x1030),  # StudyDescription
    (0x0008, 0x103E),  # SeriesDescription - 需要保留
    (0x0008, 0x1040),  # InstitutionalDepartmentName
    (0x0008, 0x1048),  # PhysiciansOfRecord
    (0x0008, 0x1050),  # PerformingPhysicianName
    (0x0008, 0x1060),  # NameOfPhysiciansReadingStudy
    (0x0008, 0x1070),  # OperatorsName
    (0x0010, 0x0010),  # PatientName
    (0x0010, 0x0020),  # PatientID - 需要保留
    (0x0010, 0x0030),  # PatientBirthDate
    (0x0010, 0x1000),  # OtherPatientIDs
    (0x0010, 0x1001),  # OtherPatientNames
    (0x0020, 0x0010),  # StudyID
    (0x0040, 0x0006),  # ScheduledPerformingPhysicianName
    (0x0040, 0x2016),  # PlacerOrderNumberImagingServiceRequest
    (0x0040, 0x2017),  # FillerOrderNumberImagingServiceRequest
}

# 需要保留的標籤（從排除列表中移除）
KEEP_TAGS = {
    (0x0008, 0x0050),  # AccessionNumber
    (0x0008, 0x103E),  # SeriesDescription
    (0x0010, 0x0020),  # PatientID
}


class DicomMetadataExtractor:
    """DICOM 元數據提取器"""

    def __init__(self, exclude_tags: Optional[set] = None):
        """
        初始化元數據提取器

        Args:
            exclude_tags: 要排除的 DICOM 標籤集合
        """
        self.exclude_tags = exclude_tags or (EXCLUDED_DICOM_TAGS - KEEP_TAGS)

    def extract_to_json(self, dicom_ds: Dataset) -> dict[str, Any]:
        """
        將 DICOM Dataset 轉換為 JSON 可序列化的字典

        Args:
            dicom_ds: DICOM Dataset

        Returns:
            JSON 可序列化的字典
        """
        result = {}

        for elem in dicom_ds:
            # 跳過排除的標籤
            if elem.tag in self.exclude_tags:
                continue

            # 跳過像素資料
            if elem.keyword == "PixelData":
                continue

            try:
                key = elem.keyword if elem.keyword else f"{elem.tag}"
                value = self._convert_value(elem.value)
                if value is not None:
                    result[key] = value
            except Exception:
                continue

        return result

    def _convert_value(self, value: Any) -> Any:
        """轉換 DICOM 值為 JSON 可序列化格式"""
        if value is None:
            return None

        if isinstance(value, bytes):
            try:
                return value.decode("utf-8", errors="ignore")
            except Exception:
                return None

        if isinstance(value, (list, tuple)):
            return [self._convert_value(v) for v in value]

        if isinstance(value, Dataset):
            return self.extract_to_json(value)

        if hasattr(value, "original_string"):
            return str(value)

        if isinstance(value, (int, float, str, bool)):
            return value

        return str(value)


class DicomValidationStrategy:
    """DICOM 驗證策略"""

    # 年齡格式正則表達式
    AGE_PATTERN = re.compile(r"^(\d{3})(Y|M|W|D)$")

    def validate_and_fix_age(self, dicom_ds: Dataset) -> bool:
        """
        驗證並修正患者年齡格式

        Args:
            dicom_ds: DICOM Dataset

        Returns:
            是否已修改
        """
        try:
            age = getattr(dicom_ds, "PatientAge", None)
            if not age:
                return False

            age_str = str(age)

            # 已經是正確格式
            if self.AGE_PATTERN.match(age_str):
                return False

            # 嘗試修正格式
            # 處理類似 "45" 或 "45Y" 的格式
            numbers = re.findall(r"\d+", age_str)
            if numbers:
                age_value = int(numbers[0])
                dicom_ds.PatientAge = f"{age_value:03d}Y"
                return True

            return False

        except Exception:
            return False

    def validate_and_fix_time(self, dicom_ds: Dataset, tag_name: str) -> bool:
        """
        驗證並修正時間格式

        Args:
            dicom_ds: DICOM Dataset
            tag_name: 時間標籤名稱

        Returns:
            是否已修改
        """
        try:
            time_value = getattr(dicom_ds, tag_name, None)
            if not time_value:
                return False

            time_str = str(time_value)

            # 移除小數點後的部分
            if "." in time_str:
                time_str = time_str.split(".")[0]

            # 確保是 6 位數字
            if len(time_str) == 6 and time_str.isdigit():
                return False

            # 嘗試填充到 6 位
            numbers = re.findall(r"\d+", time_str)
            if numbers:
                combined = "".join(numbers)[:6]
                setattr(dicom_ds, tag_name, combined.ljust(6, "0"))
                return True

            return False

        except Exception:
            return False


class DicomPostProcessManager:
    """DICOM 後處理管理器"""

    # 排除處理的系列類型
    EXCLUDED_SERIES = {
        MRSeriesRenameEnum.RESTING.value,
        MRSeriesRenameEnum.RESTING2000.value,
        MRSeriesRenameEnum.CVR.value,
        MRSeriesRenameEnum.CVR1000.value,
        MRSeriesRenameEnum.CVR2000.value,
        MRSeriesRenameEnum.DSC_RAW.value,
        ASLSEQSeriesRenameEnum.ASLSEQ.value,
        ASLSEQSeriesRenameEnum.ASLPROD.value,
    }

    def __init__(self, input_path: Union[str, Path]):
        """
        初始化 DICOM 後處理管理器

        Args:
            input_path: 輸入路徑（已重新命名的 DICOM 目錄）
        """
        self._input_path = Path(input_path)
        self._metadata_extractor = DicomMetadataExtractor()
        self._validation_strategy = DicomValidationStrategy()

    @property
    def input_path(self) -> Path:
        """獲取輸入路徑"""
        return self._input_path

    def extract_metadata(self, study_path: Path) -> None:
        """
        提取 DICOM 元數據到 .meta 目錄

        Args:
            study_path: 研究目錄路徑
        """
        try:
            meta_path = study_path / ".meta"
            meta_path.mkdir(parents=True, exist_ok=True)

            # 處理每個系列
            for series_path in study_path.iterdir():
                if not series_path.is_dir() or series_path.name == ".meta":
                    continue

                self._extract_series_metadata(series_path, meta_path)

        except Exception as e:
            raise ProcessingError(f"提取元數據失敗 {study_path}: {str(e)}") from e

    def _extract_series_metadata(
        self, series_path: Path, meta_path: Path
    ) -> None:
        """提取單一系列的元數據"""
        try:
            dicom_files = list(series_path.glob("*.dcm"))
            if not dicom_files:
                return

            # 讀取第一個 DICOM 檔案的元數據
            first_dicom = dicom_files[0]
            ds = pydicom.dcmread(first_dicom, stop_before_pixels=True)

            # 提取元數據
            metadata = self._metadata_extractor.extract_to_json(ds)

            # 寫入 jsonlines 檔案
            output_file = meta_path / f"{series_path.name}.jsonlines"
            with open(output_file, "wb") as f:
                json_bytes = orjson.dumps(
                    {series_path.name: [metadata]},
                    option=orjson.OPT_INDENT_2,
                )
                f.write(json_bytes)

        except Exception as e:
            print(f"提取系列元數據失敗 {series_path}: {str(e)}")

    def validate_and_fix_dicom(self, study_path: Path) -> int:
        """
        驗證並修正 DICOM 檔案

        Args:
            study_path: 研究目錄路徑

        Returns:
            修改的檔案數量
        """
        modified_count = 0

        try:
            for series_path in study_path.iterdir():
                if not series_path.is_dir() or series_path.name == ".meta":
                    continue

                # 跳過排除的系列
                if series_path.name in self.EXCLUDED_SERIES:
                    continue

                # 處理每個 DICOM 檔案
                for dicom_file in series_path.glob("*.dcm"):
                    if self._validate_and_fix_file(dicom_file):
                        modified_count += 1

        except Exception as e:
            raise ProcessingError(
                f"驗證和修正 DICOM 失敗 {study_path}: {str(e)}"
            ) from e

        return modified_count

    def _validate_and_fix_file(self, dicom_file: Path) -> bool:
        """驗證並修正單一 DICOM 檔案"""
        try:
            ds = pydicom.dcmread(dicom_file)
            modified = False

            # 驗證並修正年齡
            if self._validation_strategy.validate_and_fix_age(ds):
                modified = True

            # 驗證並修正時間欄位
            for time_tag in ["StudyTime", "SeriesTime", "AcquisitionTime"]:
                if self._validation_strategy.validate_and_fix_time(ds, time_tag):
                    modified = True

            # 如果有修改，重新寫入檔案
            if modified:
                ds.save_as(dicom_file)

            return modified

        except Exception:
            return False

    def process_study(self, study_path: Path) -> None:
        """
        處理單一研究

        Args:
            study_path: 研究目錄路徑
        """
        try:
            # 步驟 1: 提取元數據
            self.extract_metadata(study_path)

            # 步驟 2: 驗證並修正 DICOM
            self.validate_and_fix_dicom(study_path)

        except Exception as e:
            raise ProcessingError(f"處理研究失敗 {study_path}: {str(e)}") from e

    def run(self, executor: ExecutorType = None, show_progress: bool = True) -> None:
        """
        執行後處理

        Args:
            executor: 執行器（可選，用於並行處理）
            show_progress: 是否顯示進度條
        """
        try:
            # 獲取所有研究目錄
            study_paths = [
                p for p in self.input_path.iterdir()
                if p.is_dir() and not p.name.startswith(".")
            ]

            if not study_paths:
                print(f"在 {self.input_path} 中找不到研究目錄")
                return

            # 處理每個研究
            iterator = study_paths
            if show_progress:
                iterator = tqdm(study_paths, desc="DICOM 後處理", unit="study")

            for study_path in iterator:
                self.process_study(study_path)

        except Exception as e:
            raise ProcessingError(f"DICOM 後處理執行失敗: {str(e)}") from e
