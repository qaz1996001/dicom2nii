"""
下載處理器

提供批量下載 DICOM 檔案的處理邏輯。
"""

import csv
import json
import re
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path
from typing import Any, Optional

from tqdm import tqdm

from .client import OrthancClient, SeriesMeta
from .config import DownloadConfig


@dataclass
class ProcessResult:
    """處理結果"""

    accession_number: str
    status: str = "pending"  # pending, success, partial, failed
    downloaded_series: list[str] = field(default_factory=list)
    matched_series: list[str] = field(default_factory=list)
    failed_series: list[str] = field(default_factory=list)
    converted_series: list[str] = field(default_factory=list)
    start_time: Optional[datetime] = None
    end_time: Optional[datetime] = None
    error_reason: Optional[str] = None

    def to_dict(self) -> dict[str, Any]:
        """轉換為字典"""
        return {
            "accession_number": self.accession_number,
            "status": self.status,
            "downloaded_series": self.downloaded_series,
            "matched_series": self.matched_series,
            "failed_series": self.failed_series,
            "converted_series": self.converted_series,
            "start_time": self.start_time.isoformat() if self.start_time else None,
            "end_time": self.end_time.isoformat() if self.end_time else None,
            "error_reason": self.error_reason,
            "download_count": len(self.downloaded_series),
            "match_count": len(self.matched_series),
            "fail_count": len(self.failed_series),
        }


def sanitize_filename(name: str) -> str:
    """
    清理檔案名稱，移除不合法字元

    Args:
        name: 原始名稱

    Returns:
        清理後的名稱
    """
    # 移除 Windows 不允許的字元
    invalid_chars = r'[<>:"/\\|?*]'
    sanitized = re.sub(invalid_chars, "_", name)

    # 移除控制字元
    sanitized = "".join(c for c in sanitized if ord(c) >= 32)

    # 移除首尾空白和點
    sanitized = sanitized.strip(" .")

    # Windows 保留名稱
    reserved_names = {
        "CON",
        "PRN",
        "AUX",
        "NUL",
        "COM1",
        "COM2",
        "COM3",
        "COM4",
        "COM5",
        "COM6",
        "COM7",
        "COM8",
        "COM9",
        "LPT1",
        "LPT2",
        "LPT3",
        "LPT4",
        "LPT5",
        "LPT6",
        "LPT7",
        "LPT8",
        "LPT9",
    }
    if sanitized.upper() in reserved_names:
        sanitized = f"_{sanitized}"

    return sanitized if sanitized else "unnamed"


class DownloadProcessor:
    """下載處理器"""

    def __init__(
        self,
        config: DownloadConfig,
        client: Optional[OrthancClient] = None,
    ) -> None:
        """
        初始化下載處理器

        Args:
            config: 下載配置
            client: Orthanc 客戶端（可選，不提供則自動建立）
        """
        self.config = config

        if client:
            self.client = client
        else:
            self.client = OrthancClient(
                base_url=config.orthanc_url,
                username=config.username,
                password=config.password,
                analyze_url=config.analyze_url,
            )

        self.results: list[ProcessResult] = []

    def process_single_accession(
        self,
        accession_number: str,
        output_dir: Path,
        use_remote: bool = True,
    ) -> ProcessResult:
        """
        處理單一 accession number

        Args:
            accession_number: Accession Number
            output_dir: 輸出目錄
            use_remote: 是否使用遠端查詢（C-MOVE）

        Returns:
            處理結果
        """
        result = ProcessResult(
            accession_number=accession_number,
            start_time=datetime.now(),
        )

        try:
            # 獲取本地已有的系列
            local_series = self.client.get_local_series(accession_number)
            local_uids = {s.series_instance_uid for s in local_series}

            # 獲取遠端或本地系列
            if use_remote:
                series_list = self.client.get_remote_series(
                    self.config.modality, accession_number
                )
            else:
                series_list = local_series

            if not series_list:
                result.status = "failed"
                result.error_reason = "No series found"
                result.end_time = datetime.now()
                return result

            # 處理每個系列
            for series in series_list:
                # 跳過已存在的系列
                if series.series_instance_uid in local_uids:
                    continue

                should_download = self._should_download_series(series)
                result.matched_series.append(series.series_description)

                if should_download:
                    success = self._download_series(
                        accession_number,
                        series,
                        output_dir,
                    )
                    if success:
                        result.downloaded_series.append(series.series_description)
                    else:
                        result.failed_series.append(series.series_description)

            # 設定狀態
            if result.failed_series and not result.downloaded_series:
                result.status = "failed"
            elif result.failed_series:
                result.status = "partial"
            elif result.downloaded_series:
                result.status = "success"
            else:
                result.status = "success"  # 沒有需要下載的系列也視為成功

        except Exception as e:
            result.status = "failed"
            result.error_reason = str(e)

        result.end_time = datetime.now()
        return result

    def _should_download_series(self, series: SeriesMeta) -> bool:
        """
        判斷是否應該下載此系列

        Args:
            series: 系列元資料

        Returns:
            是否應該下載
        """
        description = series.series_description

        # 優先級：download_all > direct_keywords > whitelist + analysis

        if self.config.analysis.download_all:
            return True

        # 檢查直接下載關鍵字
        if self.config.analysis.enable_direct_keywords:
            description_upper = description.upper()
            for keyword in self.config.analysis.direct_download_keywords:
                if keyword.upper() in description_upper:
                    return True

        # 檢查白名單（需要分析結果）
        if self.config.analysis.enable_whitelist:
            # 如果系列有 Orthanc ID，可以進行採樣分析
            if series.orthanc_id:
                series_type = self.client.sample_series_type(series.orthanc_id)
                if series_type:
                    return self.config.analysis.should_download(
                        description, [series_type]
                    )

            # 直接比對描述和白名單
            description_upper = description.upper()
            for whitelist_item in self.config.analysis.series_whitelist:
                if whitelist_item.upper() in description_upper:
                    return True

        return False

    def _download_series(
        self,
        accession_number: str,
        series: SeriesMeta,
        output_dir: Path,
    ) -> bool:
        """
        下載系列

        Args:
            accession_number: Accession Number
            series: 系列元資料
            output_dir: 輸出目錄

        Returns:
            是否成功
        """
        # 建立輸出目錄
        folder_name = sanitize_filename(series.series_description)
        if not folder_name:
            folder_name = f"series_{series.series_number}"

        series_output_dir = output_dir / accession_number / folder_name
        series_output_dir.mkdir(parents=True, exist_ok=True)

        # 如果系列已在本地，直接下載
        if series.orthanc_id:
            files = self.client.download_series(series.orthanc_id, series_output_dir)
            return len(files) > 0

        # 否則使用 C-MOVE
        job_id = self.client.c_move(
            modality=self.config.modality,
            target_aet=self.config.target_aet,
            accession_number=accession_number,
            series_uid=series.series_instance_uid,
        )

        if not job_id:
            return False

        return self.client.wait_for_job(job_id)

    def process_batch(
        self,
        accession_numbers: list[str],
        output_dir: Path,
        use_remote: bool = True,
        show_progress: bool = True,
    ) -> list[ProcessResult]:
        """
        批量處理 accession numbers

        Args:
            accession_numbers: Accession Numbers 列表
            output_dir: 輸出目錄
            use_remote: 是否使用遠端查詢
            show_progress: 是否顯示進度

        Returns:
            處理結果列表
        """
        self.results = []

        with ThreadPoolExecutor(max_workers=self.config.concurrency) as executor:
            futures = {
                executor.submit(
                    self.process_single_accession,
                    acc,
                    output_dir,
                    use_remote,
                ): acc
                for acc in accession_numbers
            }

            iterator = as_completed(futures)
            if show_progress:
                iterator = tqdm(
                    iterator,
                    total=len(futures),
                    desc="Processing",
                    unit="study",
                )

            for future in iterator:
                accession = futures[future]
                try:
                    result = future.result()
                    self.results.append(result)
                except Exception as e:
                    result = ProcessResult(
                        accession_number=accession,
                        status="failed",
                        error_reason=str(e),
                        start_time=datetime.now(),
                        end_time=datetime.now(),
                    )
                    self.results.append(result)

        return self.results

    def write_reports(self, output_dir: Path) -> None:
        """
        寫入報告檔案

        Args:
            output_dir: 輸出目錄
        """
        if not self.results:
            return

        output_dir.mkdir(parents=True, exist_ok=True)

        # 寫入 CSV 報告
        csv_path = output_dir / self.config.report_csv
        self._write_csv_report(csv_path)

        # 寫入 JSON 報告
        json_path = output_dir / self.config.report_json
        self._write_json_report(json_path)

    def _write_csv_report(self, file_path: Path) -> None:
        """寫入 CSV 報告"""
        fieldnames = [
            "accession_number",
            "status",
            "download_count",
            "match_count",
            "fail_count",
            "downloaded_series",
            "error_reason",
            "start_time",
            "end_time",
        ]

        with open(file_path, "w", newline="", encoding="utf-8") as f:
            writer = csv.DictWriter(f, fieldnames=fieldnames)
            writer.writeheader()

            for result in self.results:
                row = {
                    "accession_number": result.accession_number,
                    "status": result.status,
                    "download_count": len(result.downloaded_series),
                    "match_count": len(result.matched_series),
                    "fail_count": len(result.failed_series),
                    "downloaded_series": ";".join(result.downloaded_series),
                    "error_reason": result.error_reason or "",
                    "start_time": (
                        result.start_time.isoformat() if result.start_time else ""
                    ),
                    "end_time": result.end_time.isoformat() if result.end_time else "",
                }
                writer.writerow(row)

    def _write_json_report(self, file_path: Path) -> None:
        """寫入 JSON 報告"""
        report = {
            "generated_at": datetime.now().isoformat(),
            "total_count": len(self.results),
            "success_count": sum(1 for r in self.results if r.status == "success"),
            "partial_count": sum(1 for r in self.results if r.status == "partial"),
            "failed_count": sum(1 for r in self.results if r.status == "failed"),
            "results": [r.to_dict() for r in self.results],
        }

        with open(file_path, "w", encoding="utf-8") as f:
            json.dump(report, f, indent=2, ensure_ascii=False)

    def get_summary(self) -> dict[str, Any]:
        """
        獲取處理摘要

        Returns:
            摘要字典
        """
        return {
            "total": len(self.results),
            "success": sum(1 for r in self.results if r.status == "success"),
            "partial": sum(1 for r in self.results if r.status == "partial"),
            "failed": sum(1 for r in self.results if r.status == "failed"),
            "total_downloaded": sum(len(r.downloaded_series) for r in self.results),
            "total_matched": sum(len(r.matched_series) for r in self.results),
            "total_failed": sum(len(r.failed_series) for r in self.results),
        }
