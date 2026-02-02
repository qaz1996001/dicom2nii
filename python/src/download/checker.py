"""
DICOM 檢查器

提供 DICOM 檔案結構驗證和修復功能，特別是 DWI 系列的 b-value 檢查。
"""

import csv
import json
import shutil
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path
from typing import Any, Optional

try:
    import pydicom
except ImportError:
    pydicom = None  # type: ignore[assignment]


@dataclass
class FileAction:
    """檔案操作"""

    action: str  # move, delete, skip
    source: Path
    destination: Optional[Path] = None
    reason: str = ""


@dataclass
class SeriesCheckResult:
    """系列檢查結果"""

    series_path: Path
    series_description: str = ""
    issue_found: bool = False
    issue_type: Optional[str] = None
    actions: list[FileAction] = field(default_factory=list)


@dataclass
class StudyCheckResult:
    """研究檢查結果"""

    study_path: Path
    accession_number: str = ""
    series_results: list[SeriesCheckResult] = field(default_factory=list)

    @property
    def has_issues(self) -> bool:
        """是否有問題"""
        return any(r.issue_found for r in self.series_results)


@dataclass
class CheckResult:
    """檢查結果"""

    timestamp: datetime = field(default_factory=datetime.now)
    study_results: list[StudyCheckResult] = field(default_factory=list)
    total_issues: int = 0
    total_actions: int = 0

    def to_dict(self) -> dict[str, Any]:
        """轉換為字典"""
        return {
            "timestamp": self.timestamp.isoformat(),
            "total_studies": len(self.study_results),
            "total_issues": self.total_issues,
            "total_actions": self.total_actions,
            "studies": [
                {
                    "study_path": str(sr.study_path),
                    "accession_number": sr.accession_number,
                    "has_issues": sr.has_issues,
                    "series": [
                        {
                            "series_path": str(s.series_path),
                            "series_description": s.series_description,
                            "issue_found": s.issue_found,
                            "issue_type": s.issue_type,
                            "actions": [
                                {
                                    "action": a.action,
                                    "source": str(a.source),
                                    "destination": (
                                        str(a.destination) if a.destination else None
                                    ),
                                    "reason": a.reason,
                                }
                                for a in s.actions
                            ],
                        }
                        for s in sr.series_results
                    ],
                }
                for sr in self.study_results
            ],
        }


# B-value DICOM 標籤位置
B_VALUE_TAGS = [
    (0x0018, 0x9087),  # Diffusion b-value
    (0x0043, 0x1039),  # GE private tag
    (0x0019, 0x100C),  # Siemens private tag
    (0x2001, 0x1003),  # Philips private tag
]


def read_bvalue(dicom_path: Path) -> Optional[int]:
    """
    從 DICOM 檔案讀取 b-value

    Args:
        dicom_path: DICOM 檔案路徑

    Returns:
        b-value 或 None
    """
    if pydicom is None:
        return None

    try:
        ds = pydicom.dcmread(dicom_path, stop_before_pixels=True)

        # 嘗試標準標籤
        for tag in B_VALUE_TAGS:
            if tag in ds:
                value = ds[tag].value
                if isinstance(value, (int, float)):
                    return int(value)
                elif isinstance(value, (list, tuple)) and len(value) > 0:
                    return int(value[0])
                elif isinstance(value, bytes):
                    # GE private tag format
                    try:
                        return int(value.decode().strip())
                    except (ValueError, UnicodeDecodeError):
                        pass
                elif isinstance(value, str):
                    try:
                        return int(float(value))
                    except ValueError:
                        pass

        # 嘗試從序列中讀取
        diffusion_seq_tag = (0x0018, 0x9117)
        if diffusion_seq_tag in ds:
            seq = ds[diffusion_seq_tag]
            if seq and len(seq) > 0:
                item = seq[0]
                bvalue_tag = (0x0018, 0x9087)
                if bvalue_tag in item:
                    return int(item[bvalue_tag].value)

        return None

    except Exception:
        return None


def get_series_description(dicom_path: Path) -> str:
    """
    從 DICOM 檔案讀取系列描述

    Args:
        dicom_path: DICOM 檔案路徑

    Returns:
        系列描述
    """
    if pydicom is None:
        return ""

    try:
        ds = pydicom.dcmread(dicom_path, stop_before_pixels=True)
        return str(getattr(ds, "SeriesDescription", ""))
    except Exception:
        return ""


class DicomChecker:
    """DICOM 檢查器"""

    def __init__(self, dry_run: bool = True) -> None:
        """
        初始化檢查器

        Args:
            dry_run: 是否為模擬模式（不執行實際操作）
        """
        self.dry_run = dry_run
        self.result: Optional[CheckResult] = None

    def check_study(self, study_path: Path) -> StudyCheckResult:
        """
        檢查單一研究

        Args:
            study_path: 研究目錄路徑

        Returns:
            研究檢查結果
        """
        result = StudyCheckResult(
            study_path=study_path,
            accession_number=study_path.name,
        )

        # 檢查每個系列目錄
        for series_dir in study_path.iterdir():
            if not series_dir.is_dir():
                continue

            series_result = self._check_series(series_dir)
            result.series_results.append(series_result)

        return result

    def _check_series(self, series_path: Path) -> SeriesCheckResult:
        """
        檢查單一系列

        Args:
            series_path: 系列目錄路徑

        Returns:
            系列檢查結果
        """
        result = SeriesCheckResult(
            series_path=series_path,
            series_description=series_path.name,
        )

        # 獲取所有 DICOM 檔案
        dicom_files = list(series_path.glob("*.dcm"))
        if not dicom_files:
            return result

        # 讀取第一個檔案的系列描述
        result.series_description = get_series_description(dicom_files[0])

        # 檢查 DWI 系列
        folder_name_upper = series_path.name.upper()
        if "DWI" in folder_name_upper:
            self._check_dwi_series(series_path, dicom_files, result)

        # 檢查 ADC 重複
        if "ADC" in folder_name_upper:
            self._check_adc_duplicates(series_path, result)

        return result

    def _check_dwi_series(
        self,
        series_path: Path,
        dicom_files: list[Path],
        result: SeriesCheckResult,
    ) -> None:
        """
        檢查 DWI 系列的 b-value 分類

        Args:
            series_path: 系列目錄路徑
            dicom_files: DICOM 檔案列表
            result: 系列檢查結果
        """
        # 分類檔案
        dwi0_files: list[Path] = []
        dwi1000_files: list[Path] = []
        unknown_files: list[Path] = []

        for dcm_file in dicom_files:
            bvalue = read_bvalue(dcm_file)

            if bvalue is None:
                unknown_files.append(dcm_file)
            elif bvalue < 100:  # b=0 或接近 0
                dwi0_files.append(dcm_file)
            else:  # b=1000 或其他高 b-value
                dwi1000_files.append(dcm_file)

        # 檢查是否需要分離
        parent_dir = series_path.parent
        folder_name = series_path.name

        # 如果資料夾名稱是通用的 "DWI" 且包含多種 b-value
        if (
            folder_name.upper() == "DWI"
            and dwi0_files
            and dwi1000_files
        ):
            result.issue_found = True
            result.issue_type = "mixed_bvalues"

            # 建立移動操作
            dwi0_dir = parent_dir / "DWI0"
            dwi1000_dir = parent_dir / "DWI1000"

            for f in dwi0_files:
                result.actions.append(
                    FileAction(
                        action="move",
                        source=f,
                        destination=dwi0_dir / f.name,
                        reason="b-value < 100",
                    )
                )

            for f in dwi1000_files:
                result.actions.append(
                    FileAction(
                        action="move",
                        source=f,
                        destination=dwi1000_dir / f.name,
                        reason="b-value >= 100",
                    )
                )

        # 檢查 DWI0 資料夾是否包含錯誤的檔案
        elif folder_name.upper() == "DWI0" and dwi1000_files:
            result.issue_found = True
            result.issue_type = "wrong_bvalue_in_dwi0"

            dwi1000_dir = parent_dir / "DWI1000"
            for f in dwi1000_files:
                result.actions.append(
                    FileAction(
                        action="move",
                        source=f,
                        destination=dwi1000_dir / f.name,
                        reason="high b-value in DWI0 folder",
                    )
                )

        # 檢查 DWI1000 資料夾是否包含錯誤的檔案
        elif folder_name.upper() == "DWI1000" and dwi0_files:
            result.issue_found = True
            result.issue_type = "wrong_bvalue_in_dwi1000"

            dwi0_dir = parent_dir / "DWI0"
            for f in dwi0_files:
                result.actions.append(
                    FileAction(
                        action="move",
                        source=f,
                        destination=dwi0_dir / f.name,
                        reason="low b-value in DWI1000 folder",
                    )
                )

    def _check_adc_duplicates(
        self,
        series_path: Path,
        result: SeriesCheckResult,
    ) -> None:
        """
        檢查 ADC 重複資料夾

        Args:
            series_path: 系列目錄路徑
            result: 系列檢查結果
        """
        parent_dir = series_path.parent
        folder_name = series_path.name

        # 尋找其他 ADC 資料夾
        adc_folders = [
            d
            for d in parent_dir.iterdir()
            if d.is_dir() and "ADC" in d.name.upper() and d != series_path
        ]

        if not adc_folders:
            return

        # 比較檔案數量，標記較少的為重複
        current_count = len(list(series_path.glob("*.dcm")))

        for other_folder in adc_folders:
            other_count = len(list(other_folder.glob("*.dcm")))

            if current_count < other_count:
                result.issue_found = True
                result.issue_type = "adc_duplicate"
                result.actions.append(
                    FileAction(
                        action="delete",
                        source=series_path,
                        reason=f"duplicate ADC folder with fewer files ({current_count} vs {other_count})",
                    )
                )
                break

    def check_directory(self, root_path: Path) -> CheckResult:
        """
        檢查目錄下的所有研究

        Args:
            root_path: 根目錄路徑

        Returns:
            檢查結果
        """
        self.result = CheckResult()

        # 假設目錄結構為: root / accession_number / series
        for study_dir in root_path.iterdir():
            if not study_dir.is_dir():
                continue

            # 跳過隱藏目錄
            if study_dir.name.startswith("."):
                continue

            study_result = self.check_study(study_dir)
            self.result.study_results.append(study_result)

            if study_result.has_issues:
                self.result.total_issues += sum(
                    1 for s in study_result.series_results if s.issue_found
                )
                self.result.total_actions += sum(
                    len(s.actions) for s in study_result.series_results
                )

        return self.result

    def fix_issues(self) -> int:
        """
        修復發現的問題

        Returns:
            執行的操作數量
        """
        if not self.result or self.dry_run:
            return 0

        action_count = 0

        for study_result in self.result.study_results:
            for series_result in study_result.series_results:
                for action in series_result.actions:
                    try:
                        if action.action == "move" and action.destination:
                            action.destination.parent.mkdir(parents=True, exist_ok=True)
                            shutil.move(str(action.source), str(action.destination))
                            action_count += 1

                        elif action.action == "delete":
                            if action.source.is_dir():
                                shutil.rmtree(action.source)
                            else:
                                action.source.unlink()
                            action_count += 1

                    except Exception:
                        pass

        # 清理空目錄
        self._cleanup_empty_dirs()

        return action_count

    def _cleanup_empty_dirs(self) -> None:
        """清理空目錄"""
        if not self.result:
            return

        for study_result in self.result.study_results:
            for series_result in study_result.series_results:
                series_path = series_result.series_path
                if series_path.exists() and series_path.is_dir():
                    # 檢查是否為空
                    if not any(series_path.iterdir()):
                        try:
                            series_path.rmdir()
                        except Exception:
                            pass

    def write_report(self, output_path: Path, format: str = "json") -> None:
        """
        寫入報告

        Args:
            output_path: 輸出路徑
            format: 輸出格式（json 或 csv）
        """
        if not self.result:
            return

        if format == "json":
            self._write_json_report(output_path)
        elif format == "csv":
            self._write_csv_report(output_path)

    def _write_json_report(self, output_path: Path) -> None:
        """寫入 JSON 報告"""
        if not self.result:
            return

        with open(output_path, "w", encoding="utf-8") as f:
            json.dump(self.result.to_dict(), f, indent=2, ensure_ascii=False)

    def _write_csv_report(self, output_path: Path) -> None:
        """寫入 CSV 報告"""
        if not self.result:
            return

        fieldnames = [
            "study_path",
            "accession_number",
            "series_path",
            "series_description",
            "issue_type",
            "action",
            "source",
            "destination",
            "reason",
        ]

        with open(output_path, "w", newline="", encoding="utf-8") as f:
            writer = csv.DictWriter(f, fieldnames=fieldnames)
            writer.writeheader()

            for study_result in self.result.study_results:
                for series_result in study_result.series_results:
                    if not series_result.actions:
                        # 寫入無問題的記錄
                        writer.writerow(
                            {
                                "study_path": str(study_result.study_path),
                                "accession_number": study_result.accession_number,
                                "series_path": str(series_result.series_path),
                                "series_description": series_result.series_description,
                                "issue_type": series_result.issue_type or "",
                                "action": "",
                                "source": "",
                                "destination": "",
                                "reason": "",
                            }
                        )
                    else:
                        for action in series_result.actions:
                            writer.writerow(
                                {
                                    "study_path": str(study_result.study_path),
                                    "accession_number": study_result.accession_number,
                                    "series_path": str(series_result.series_path),
                                    "series_description": series_result.series_description,
                                    "issue_type": series_result.issue_type or "",
                                    "action": action.action,
                                    "source": str(action.source),
                                    "destination": (
                                        str(action.destination)
                                        if action.destination
                                        else ""
                                    ),
                                    "reason": action.reason,
                                }
                            )
