"""
下載配置管理

提供 DICOM 下載的配置管理功能，支援 TOML 配置檔案和環境變數。
"""

import os
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Optional

try:
    import tomllib
except ImportError:
    import tomli as tomllib  # type: ignore[import-not-found]


@dataclass
class AnalysisConfig:
    """分析配置"""

    # 是否下載所有系列（跳過過濾）
    download_all: bool = False
    # 是否啟用直接關鍵字匹配
    enable_direct_keywords: bool = True
    # 是否啟用白名單過濾
    enable_whitelist: bool = True
    # 系列白名單
    series_whitelist: list[str] = field(
        default_factory=lambda: [
            "ADC",
            "DWI",
            "DWI0",
            "DWI1000",
            "SWAN",
            "MRA_BRAIN",
            "T1FLAIR_AXI",
            "T1BRAVO_AXI",
            "T2FLAIR_AXI",
            "ASLSEQ",
            "ASLSEQATT",
            "ASLSEQATT_COLOR",
            "ASLSEQCBF",
            "ASLSEQCBF_COLOR",
            "ASLSEQPW",
            "ASLPROD",
            "ASLPRODCBF",
            "ASLPRODCBF_COLOR",
            "DSC",
            "DSCCBF_COLOR",
            "DSCCBV_COLOR",
            "DSCMTT_COLOR",
        ]
    )
    # 直接下載關鍵字（跳過分析）
    direct_download_keywords: list[str] = field(
        default_factory=lambda: [
            "MRA_BRAIN",
        ]
    )

    def should_download(
        self, description: str, analysis_tags: Optional[list[str]] = None
    ) -> bool:
        """判斷是否應該下載此系列"""
        # 優先級：download_all > direct_keywords > whitelist

        if self.download_all:
            return True

        description_upper = description.upper()

        # 檢查直接下載關鍵字
        if self.enable_direct_keywords:
            for keyword in self.direct_download_keywords:
                if keyword.upper() in description_upper:
                    return True

        # 檢查白名單
        if self.enable_whitelist and analysis_tags:
            for tag in analysis_tags:
                if tag in self.series_whitelist:
                    return True

        return False


@dataclass
class ConversionConfig:
    """dcm2niix 轉換配置"""

    # 是否啟用轉換
    enabled: bool = False
    # dcm2niix 執行檔路徑
    dcm2niix_path: str = "dcm2niix"
    # dcm2niix 參數
    dcm2niix_args: list[str] = field(default_factory=lambda: ["-z", "y", "-b", "y"])
    # 轉換後是否刪除 DICOM 檔案
    delete_dicom_after_conversion: bool = False


@dataclass
class PerInstanceConfig:
    """單一實例分析配置"""

    # 是否啟用單一實例分析
    enabled: bool = False
    # 觸發單一實例分析的前綴
    trigger_prefixes: list[str] = field(default_factory=lambda: ["DWI"])
    # 分析 API 並行數量
    analyze_concurrency: int = 3


@dataclass
class DownloadConfig:
    """下載配置"""

    # Orthanc 伺服器設定
    orthanc_url: str = os.getenv("ORTHANC_URL", "http://10.103.51.1:8042/")
    username: Optional[str] = os.getenv("ORTHANC_USERNAME")
    password: Optional[str] = os.getenv("ORTHANC_PASSWORD")

    # 分析 API 設定
    analyze_url: str = os.getenv(
        "ANALYZE_URL",
        "http://10.103.51.1:8000/api/v1/series/dicom/analyze/by-upload",
    )

    # DICOM 設定
    modality: str = os.getenv("ORTHANC_MODALITY", "INFINTT-SERVER")
    target_aet: str = os.getenv("ORTHANC_TARGET_AET", "RADAX")

    # 並行設定
    concurrency: int = int(os.getenv("DOWNLOAD_CONCURRENCY", "5"))

    # 輸出設定
    output_dir: Optional[Path] = None
    report_csv: str = "report.csv"
    report_json: str = "report.json"

    # 子配置
    analysis: AnalysisConfig = field(default_factory=AnalysisConfig)
    conversion: ConversionConfig = field(default_factory=ConversionConfig)
    per_instance: PerInstanceConfig = field(default_factory=PerInstanceConfig)

    @classmethod
    def from_toml(cls, config_path: Path) -> "DownloadConfig":
        """從 TOML 檔案載入配置"""
        if not config_path.exists():
            return cls()

        with open(config_path, "rb") as f:
            data = tomllib.load(f)

        config = cls()

        # 載入主要設定
        config.orthanc_url = data.get("url", config.orthanc_url)
        config.username = data.get("username", config.username)
        config.password = data.get("password", config.password)
        config.analyze_url = data.get("analyze_url", config.analyze_url)
        config.modality = data.get("modality", config.modality)
        config.target_aet = data.get("target", config.target_aet)
        config.concurrency = data.get("concurrency", config.concurrency)
        config.report_csv = data.get("report_csv", config.report_csv)
        config.report_json = data.get("report_json", config.report_json)

        # 載入分析設定
        config.analysis.download_all = data.get(
            "download_all", config.analysis.download_all
        )
        config.analysis.enable_direct_keywords = data.get(
            "enable_direct_keywords", config.analysis.enable_direct_keywords
        )
        config.analysis.enable_whitelist = data.get(
            "enable_whitelist", config.analysis.enable_whitelist
        )
        if "series_whitelist" in data:
            config.analysis.series_whitelist = data["series_whitelist"]
        if "direct_download_keywords" in data:
            config.analysis.direct_download_keywords = data["direct_download_keywords"]

        # 載入轉換設定
        if "conversion" in data:
            conv = data["conversion"]
            config.conversion.enabled = conv.get("enabled", config.conversion.enabled)
            config.conversion.dcm2niix_path = conv.get(
                "dcm2niix_path", config.conversion.dcm2niix_path
            )
            config.conversion.dcm2niix_args = conv.get(
                "dcm2niix_args", config.conversion.dcm2niix_args
            )
            config.conversion.delete_dicom_after_conversion = conv.get(
                "delete_dicom_after_conversion",
                config.conversion.delete_dicom_after_conversion,
            )

        # 載入單一實例設定
        if "per_instance" in data:
            pi = data["per_instance"]
            config.per_instance.enabled = pi.get("enabled", config.per_instance.enabled)
            config.per_instance.trigger_prefixes = pi.get(
                "trigger_prefixes", config.per_instance.trigger_prefixes
            )
            config.per_instance.analyze_concurrency = pi.get(
                "analyze_concurrency", config.per_instance.analyze_concurrency
            )

        return config

    def to_dict(self) -> dict[str, Any]:
        """轉換為字典"""
        return {
            "orthanc_url": self.orthanc_url,
            "username": self.username,
            "password": "***" if self.password else None,
            "analyze_url": self.analyze_url,
            "modality": self.modality,
            "target_aet": self.target_aet,
            "concurrency": self.concurrency,
            "output_dir": str(self.output_dir) if self.output_dir else None,
            "report_csv": self.report_csv,
            "report_json": self.report_json,
            "analysis": {
                "download_all": self.analysis.download_all,
                "enable_direct_keywords": self.analysis.enable_direct_keywords,
                "enable_whitelist": self.analysis.enable_whitelist,
                "series_whitelist": self.analysis.series_whitelist,
                "direct_download_keywords": self.analysis.direct_download_keywords,
            },
            "conversion": {
                "enabled": self.conversion.enabled,
                "dcm2niix_path": self.conversion.dcm2niix_path,
                "dcm2niix_args": self.conversion.dcm2niix_args,
                "delete_dicom_after_conversion": self.conversion.delete_dicom_after_conversion,
            },
            "per_instance": {
                "enabled": self.per_instance.enabled,
                "trigger_prefixes": self.per_instance.trigger_prefixes,
                "analyze_concurrency": self.per_instance.analyze_concurrency,
            },
        }


def parse_input_file(file_path: Path) -> list[str]:
    """解析輸入檔案（CSV 或 JSON）並提取 accession numbers"""
    import csv
    import json

    accession_numbers: list[str] = []
    suffix = file_path.suffix.lower()

    if suffix == ".csv":
        with open(file_path, "r", encoding="utf-8") as f:
            reader = csv.DictReader(f)
            for row in reader:
                # 支援多種欄位名稱
                for col in [
                    "accession",
                    "accession_number",
                    "AccessionNumber",
                    "Accession",
                ]:
                    if col in row and row[col]:
                        accession_numbers.append(row[col].strip())
                        break
    elif suffix == ".json":
        with open(file_path, "r", encoding="utf-8") as f:
            data = json.load(f)
            if isinstance(data, list):
                for item in data:
                    if isinstance(item, str):
                        accession_numbers.append(item.strip())
                    elif isinstance(item, dict):
                        for key in [
                            "accession",
                            "accession_number",
                            "AccessionNumber",
                            "Accession",
                        ]:
                            if key in item and item[key]:
                                accession_numbers.append(str(item[key]).strip())
                                break

    # 去除重複並保持順序
    seen: set[str] = set()
    unique: list[str] = []
    for acc in accession_numbers:
        if acc not in seen:
            seen.add(acc)
            unique.append(acc)

    return unique
