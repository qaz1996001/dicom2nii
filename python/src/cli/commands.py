"""
命令列命令定義
"""

import argparse
from abc import ABCMeta, abstractmethod
from pathlib import Path
from typing import Optional

from src.core.config import Config
from src.core.exceptions import ConfigurationError
from src.download import (
    DicomChecker,
    DownloadConfig,
    DownloadProcessor,
    OrthancClient,
)
from src.download.config import parse_input_file
from src.managers import ConvertManager, UploadManager
from src.utils.reporting import generate_nifti_report, generate_study_report


class BaseCommand(metaclass=ABCMeta):
    """命令基礎類別"""

    @abstractmethod
    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加命令參數"""
        pass

    @abstractmethod
    def handle(self, args: argparse.Namespace) -> None:
        """處理命令"""
        pass

    def validate_path(
        self, path: Optional[str], required: bool = True, must_exist: bool = True
    ) -> Optional[Path]:
        """驗證路徑"""
        if path is None:
            if required:
                raise ConfigurationError("必要的路徑參數未提供")
            return None

        path_obj = Path(path)

        # 只有在 must_exist=True 且 required=True 時才檢查路徑存在性
        if required and must_exist and not path_obj.exists():
            raise ConfigurationError(f"路徑不存在: {path}")

        return path_obj


class DicomToNiftiCommand(BaseCommand):
    """DICOM 到 NIfTI 轉換命令"""

    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加 DICOM 到 NIfTI 轉換的參數"""
        parser.add_argument(
            "--input_dicom",
            dest="input_dicom",
            type=str,
            required=True,
            help="輸入的原始 DICOM 資料夾路徑",
        )
        parser.add_argument(
            "--output_dicom",
            dest="output_dicom",
            type=str,
            help="輸出的重新命名 DICOM 資料夾路徑",
        )
        parser.add_argument(
            "--output_nifti",
            dest="output_nifti",
            type=str,
            help="重新命名 DICOM 輸出到 NIfTI 資料夾路徑",
        )
        parser.add_argument(
            "--work",
            dest="work",
            type=int,
            default=Config.DEFAULT_WORKER_COUNT,
            help=f"執行緒數量 (預設: {Config.DEFAULT_WORKER_COUNT}，最大: {Config.MAX_WORKER_COUNT})",
        )

    def handle(self, args: argparse.Namespace) -> None:
        """處理 DICOM 到 NIfTI 轉換命令"""
        try:
            # 驗證路徑
            input_dicom_path = self.validate_path(
                args.input_dicom, required=True, must_exist=True
            )
            output_dicom_path = self.validate_path(
                args.output_dicom, required=False, must_exist=False
            )
            output_nifti_path = self.validate_path(
                args.output_nifti, required=False, must_exist=False
            )

            if not output_dicom_path and not output_nifti_path:
                raise ConfigurationError("至少需要提供一個輸出路徑")

            # 建立轉換管理器
            convert_manager = ConvertManager(
                input_path=input_dicom_path,
                output_dicom_path=output_dicom_path,
                output_nifti_path=output_nifti_path,
                worker_count=args.work,
            )

            # 執行轉換
            convert_manager.run()

            # 顯示統計資訊
            stats = convert_manager.get_conversion_statistics()
            print("轉換統計:")
            for key, value in stats.items():
                print(f"  {key}: {value}")

        except Exception as e:
            raise ConfigurationError(f"DICOM 到 NIfTI 轉換命令失敗: {str(e)}") from e


class NiftiToDicomCommand(BaseCommand):
    """NIfTI 到 DICOM 轉換命令"""

    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加 NIfTI 到 DICOM 轉換的參數"""
        parser.add_argument(
            "--input_nifti",
            dest="input_nifti",
            type=str,
            required=True,
            help="輸入的 NIfTI 資料夾路徑",
        )
        parser.add_argument(
            "--output_dicom",
            dest="output_dicom",
            type=str,
            required=True,
            help="輸出的 DICOM 資料夾路徑",
        )
        parser.add_argument(
            "--work",
            dest="work",
            type=int,
            default=Config.DEFAULT_WORKER_COUNT,
            help=f"執行緒數量 (預設: {Config.DEFAULT_WORKER_COUNT})",
        )

    def handle(self, args: argparse.Namespace) -> None:
        """處理 NIfTI 到 DICOM 轉換命令"""
        try:
            # 驗證路徑
            input_nifti_path = self.validate_path(
                args.input_nifti, required=True, must_exist=True
            )
            output_dicom_path = self.validate_path(
                args.output_dicom, required=False, must_exist=False
            )

            # 建立轉換管理器
            convert_manager = ConvertManager(
                input_path=input_nifti_path,
                output_dicom_path=output_dicom_path,
                worker_count=args.work,
            )

            # 執行轉換
            convert_manager.run()

        except Exception as e:
            raise ConfigurationError(f"NIfTI 到 DICOM 轉換命令失敗: {str(e)}") from e


class UploadCommand(BaseCommand):
    """上傳命令"""

    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加上傳的參數"""
        parser.add_argument(
            "--input", dest="input", type=str, required=True, help="輸入資料夾路徑"
        )
        parser.add_argument(
            "--upload_nifti",
            dest="upload_nifti",
            action="store_true",
            help="上傳 NIfTI 檔案到 SQL 和物件儲存",
        )
        parser.add_argument(
            "--upload_dicom",
            dest="upload_dicom",
            action="store_true",
            help="上傳 DICOM 檔案到 NAS",
        )
        parser.add_argument(
            "--upload_all", dest="upload_all", action="store_true", help="上傳所有檔案"
        )
        parser.add_argument(
            "--work",
            dest="work",
            type=int,
            default=Config.DEFAULT_WORKER_COUNT,
            help=f"執行緒數量 (預設: {Config.DEFAULT_WORKER_COUNT})",
        )

    def handle(self, args: argparse.Namespace) -> None:
        """處理上傳命令"""
        try:
            # 驗證路徑
            input_path = self.validate_path(args.input, required=True, must_exist=True)

            # 建立上傳管理器
            upload_manager = UploadManager(
                input_path=input_path, worker_count=args.work
            )

            # 根據參數決定上傳類型
            if args.upload_all:
                upload_manager.run()
            elif args.upload_nifti:
                upload_manager.upload_nifti_files()
            elif args.upload_dicom:
                upload_manager.upload_dicom_files()
            else:
                print("請指定上傳類型: --upload_nifti, --upload_dicom, 或 --upload_all")

        except Exception as e:
            raise ConfigurationError(f"上傳命令失敗: {str(e)}") from e


class ReportCommand(BaseCommand):
    """報告生成命令"""

    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加報告生成的參數"""
        parser.add_argument(
            "--input", dest="input", type=str, required=True, help="輸入資料夾路徑"
        )
        parser.add_argument(
            "--type",
            dest="report_type",
            choices=["dicom", "nifti", "both"],
            default="both",
            help="報告類型 (預設: both)",
        )
        parser.add_argument(
            "--format",
            dest="output_format",
            choices=["excel", "csv", "both"],
            default="both",
            help="輸出格式 (預設: both)",
        )

    def handle(self, args: argparse.Namespace) -> None:
        """處理報告生成命令"""
        try:
            # 驗證路徑
            input_path = self.validate_path(args.input, required=True, must_exist=True)

            # 生成報告
            if args.report_type in ["dicom", "both"]:
                print("生成 DICOM 報告...")
                generate_study_report(input_path, args.output_format)

            if args.report_type in ["nifti", "both"]:
                print("生成 NIfTI 報告...")
                generate_nifti_report(input_path, args.output_format)

            print("報告生成完成")

        except Exception as e:
            raise ConfigurationError(f"報告生成命令失敗: {str(e)}") from e


class DownloadCommand(BaseCommand):
    """DICOM 下載命令"""

    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加 DICOM 下載的參數"""
        parser.add_argument(
            "--input",
            dest="input",
            type=str,
            help="輸入檔案路徑（CSV 或 JSON 格式，包含 accession numbers）",
        )
        parser.add_argument(
            "--accession",
            dest="accession",
            type=str,
            nargs="+",
            help="直接指定 accession numbers",
        )
        parser.add_argument(
            "--output",
            dest="output",
            type=str,
            required=True,
            help="輸出目錄路徑",
        )
        parser.add_argument(
            "--config",
            dest="config",
            type=str,
            help="配置檔案路徑（TOML 格式）",
        )
        parser.add_argument(
            "--url",
            dest="url",
            type=str,
            help="Orthanc 伺服器 URL",
        )
        parser.add_argument(
            "--username",
            dest="username",
            type=str,
            help="Orthanc 使用者名稱",
        )
        parser.add_argument(
            "--password",
            dest="password",
            type=str,
            help="Orthanc 密碼",
        )
        parser.add_argument(
            "--modality",
            dest="modality",
            type=str,
            help="遠端 modality 名稱",
        )
        parser.add_argument(
            "--target",
            dest="target",
            type=str,
            help="目標 AET",
        )
        parser.add_argument(
            "--concurrency",
            dest="concurrency",
            type=int,
            help="並行下載數量",
        )
        parser.add_argument(
            "--download-all",
            dest="download_all",
            action="store_true",
            help="下載所有系列（跳過過濾）",
        )
        parser.add_argument(
            "--local",
            dest="local",
            action="store_true",
            help="從本地 Orthanc 下載（不使用 C-MOVE）",
        )
        parser.add_argument(
            "--no-progress",
            dest="no_progress",
            action="store_true",
            help="不顯示進度條",
        )

    def handle(self, args: argparse.Namespace) -> None:
        """處理 DICOM 下載命令"""
        try:
            # 載入配置
            if args.config:
                config_path = Path(args.config)
                if not config_path.exists():
                    raise ConfigurationError(f"配置檔案不存在: {args.config}")
                config = DownloadConfig.from_toml(config_path)
            else:
                config = DownloadConfig()

            # 覆蓋配置
            if args.url:
                config.orthanc_url = args.url
            if args.username:
                config.username = args.username
            if args.password:
                config.password = args.password
            if args.modality:
                config.modality = args.modality
            if args.target:
                config.target_aet = args.target
            if args.concurrency:
                config.concurrency = args.concurrency
            if args.download_all:
                config.analysis.download_all = True

            # 獲取 accession numbers
            accession_numbers: list[str] = []

            if args.accession:
                accession_numbers.extend(args.accession)

            if args.input:
                input_path = Path(args.input)
                if not input_path.exists():
                    raise ConfigurationError(f"輸入檔案不存在: {args.input}")
                accession_numbers.extend(parse_input_file(input_path))

            if not accession_numbers:
                raise ConfigurationError(
                    "請提供 accession numbers（--input 或 --accession）"
                )

            # 驗證輸出路徑
            output_path = Path(args.output)
            output_path.mkdir(parents=True, exist_ok=True)
            config.output_dir = output_path

            # 建立處理器並執行
            processor = DownloadProcessor(config)

            print(f"開始下載 {len(accession_numbers)} 個研究...")
            results = processor.process_batch(
                accession_numbers=accession_numbers,
                output_dir=output_path,
                use_remote=not args.local,
                show_progress=not args.no_progress,
            )

            # 寫入報告
            processor.write_reports(output_path)

            # 顯示摘要
            summary = processor.get_summary()
            print("\n下載摘要:")
            print(f"  總數: {summary['total']}")
            print(f"  成功: {summary['success']}")
            print(f"  部分成功: {summary['partial']}")
            print(f"  失敗: {summary['failed']}")
            print(f"  下載系列數: {summary['total_downloaded']}")

        except Exception as e:
            raise ConfigurationError(f"DICOM 下載命令失敗: {str(e)}") from e


class CheckCommand(BaseCommand):
    """DICOM 檢查命令"""

    def add_arguments(self, parser: argparse.ArgumentParser) -> None:
        """添加 DICOM 檢查的參數"""
        parser.add_argument(
            "--input",
            dest="input",
            type=str,
            required=True,
            help="輸入目錄路徑（包含 DICOM 研究）",
        )
        parser.add_argument(
            "--output",
            dest="output",
            type=str,
            help="報告輸出路徑",
        )
        parser.add_argument(
            "--fix",
            dest="fix",
            action="store_true",
            help="自動修復發現的問題",
        )
        parser.add_argument(
            "--format",
            dest="format",
            choices=["json", "csv"],
            default="json",
            help="報告格式 (預設: json)",
        )

    def handle(self, args: argparse.Namespace) -> None:
        """處理 DICOM 檢查命令"""
        try:
            # 驗證輸入路徑
            input_path = self.validate_path(args.input, required=True, must_exist=True)

            # 建立檢查器
            checker = DicomChecker(dry_run=not args.fix)

            print(f"檢查目錄: {input_path}")
            result = checker.check_directory(input_path)

            print(f"\n檢查結果:")
            print(f"  研究數: {len(result.study_results)}")
            print(f"  問題數: {result.total_issues}")
            print(f"  建議操作數: {result.total_actions}")

            # 如果有問題，顯示詳細資訊
            if result.total_issues > 0:
                print("\n發現的問題:")
                for study_result in result.study_results:
                    if study_result.has_issues:
                        print(f"  {study_result.accession_number}:")
                        for series_result in study_result.series_results:
                            if series_result.issue_found:
                                print(
                                    f"    - {series_result.series_description}: "
                                    f"{series_result.issue_type}"
                                )

            # 修復問題
            if args.fix and result.total_issues > 0:
                print("\n正在修復問題...")
                action_count = checker.fix_issues()
                print(f"已執行 {action_count} 個操作")

            # 寫入報告
            if args.output:
                output_path = Path(args.output)
                checker.write_report(output_path, format=args.format)
                print(f"\n報告已寫入: {output_path}")

        except Exception as e:
            raise ConfigurationError(f"DICOM 檢查命令失敗: {str(e)}") from e
