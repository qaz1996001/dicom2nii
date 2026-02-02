"""
Orthanc 客戶端

提供與 Orthanc PACS 伺服器通信的功能，包括查詢、C-MOVE 和檔案下載。
"""

import base64
import io
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Optional

import requests
from requests.auth import HTTPBasicAuth

try:
    import pydicom
except ImportError:
    pydicom = None  # type: ignore[assignment]


@dataclass
class SeriesMeta:
    """系列元資料"""

    series_instance_uid: str
    series_description: str = ""
    modality: str = ""
    series_number: int = 0
    instance_count: int = 0
    orthanc_id: Optional[str] = None


@dataclass
class StudyInfo:
    """研究資訊"""

    study_instance_uid: str
    accession_number: str = ""
    patient_id: str = ""
    patient_name: str = ""
    study_date: str = ""
    study_description: str = ""
    orthanc_id: Optional[str] = None
    series: list[SeriesMeta] = field(default_factory=list)


@dataclass
class DownloadPlan:
    """下載計畫"""

    series_uid: str
    series_description: str
    target_folder: str
    instances: list[str] = field(default_factory=list)


class OrthancClient:
    """Orthanc PACS 客戶端"""

    def __init__(
        self,
        base_url: str,
        username: Optional[str] = None,
        password: Optional[str] = None,
        analyze_url: Optional[str] = None,
        verify_ssl: bool = True,
        timeout: int = 30,
    ) -> None:
        """
        初始化 Orthanc 客戶端

        Args:
            base_url: Orthanc 伺服器 URL
            username: 使用者名稱（可選）
            password: 密碼（可選）
            analyze_url: 分析 API URL（可選）
            verify_ssl: 是否驗證 SSL 憑證
            timeout: 請求超時時間（秒）
        """
        self.base_url = base_url.rstrip("/")
        self.analyze_url = analyze_url
        self.verify_ssl = verify_ssl
        self.timeout = timeout

        # 設定認證
        self.auth: Optional[HTTPBasicAuth] = None
        if username and password:
            self.auth = HTTPBasicAuth(username, password)

        # 建立 session
        self.session = requests.Session()
        if self.auth:
            self.session.auth = self.auth
        self.session.verify = self.verify_ssl

    def _request(
        self,
        method: str,
        endpoint: str,
        **kwargs: Any,
    ) -> requests.Response:
        """發送 HTTP 請求"""
        url = f"{self.base_url}{endpoint}"
        kwargs.setdefault("timeout", self.timeout)
        response = self.session.request(method, url, **kwargs)
        response.raise_for_status()
        return response

    def _get(self, endpoint: str, **kwargs: Any) -> requests.Response:
        """發送 GET 請求"""
        return self._request("GET", endpoint, **kwargs)

    def _post(self, endpoint: str, **kwargs: Any) -> requests.Response:
        """發送 POST 請求"""
        return self._request("POST", endpoint, **kwargs)

    def find_study_by_accession(self, accession_number: str) -> Optional[StudyInfo]:
        """
        根據 accession number 查詢研究

        Args:
            accession_number: Accession Number

        Returns:
            StudyInfo 或 None
        """
        # 使用 Orthanc 的 tools/find 端點
        query = {
            "Level": "Study",
            "Query": {"AccessionNumber": accession_number},
            "Expand": True,
        }

        try:
            response = self._post("/tools/find", json=query)
            results = response.json()

            if not results:
                return None

            study_data = results[0]
            main_tags = study_data.get("MainDicomTags", {})

            study_info = StudyInfo(
                study_instance_uid=main_tags.get("StudyInstanceUID", ""),
                accession_number=main_tags.get("AccessionNumber", ""),
                patient_id=study_data.get("PatientMainDicomTags", {}).get(
                    "PatientID", ""
                ),
                patient_name=study_data.get("PatientMainDicomTags", {}).get(
                    "PatientName", ""
                ),
                study_date=main_tags.get("StudyDate", ""),
                study_description=main_tags.get("StudyDescription", ""),
                orthanc_id=study_data.get("ID"),
            )

            return study_info

        except requests.exceptions.HTTPError:
            return None

    def get_study_series(self, study_orthanc_id: str) -> list[SeriesMeta]:
        """
        獲取研究的所有系列

        Args:
            study_orthanc_id: Orthanc 研究 ID

        Returns:
            系列列表
        """
        try:
            response = self._get(f"/studies/{study_orthanc_id}")
            study_data = response.json()

            series_list: list[SeriesMeta] = []
            for series_id in study_data.get("Series", []):
                series_response = self._get(f"/series/{series_id}")
                series_data = series_response.json()
                main_tags = series_data.get("MainDicomTags", {})

                series_meta = SeriesMeta(
                    series_instance_uid=main_tags.get("SeriesInstanceUID", ""),
                    series_description=main_tags.get("SeriesDescription", ""),
                    modality=main_tags.get("Modality", ""),
                    series_number=int(main_tags.get("SeriesNumber", 0)),
                    instance_count=len(series_data.get("Instances", [])),
                    orthanc_id=series_id,
                )
                series_list.append(series_meta)

            return series_list

        except requests.exceptions.HTTPError:
            return []

    def get_remote_series(
        self, modality: str, accession_number: str
    ) -> list[SeriesMeta]:
        """
        從遠端 DICOM 節點查詢系列

        Args:
            modality: 遠端 modality 名稱
            accession_number: Accession Number

        Returns:
            系列列表
        """
        # 先查詢 Study
        study_query = {
            "Level": "Study",
            "Query": {"AccessionNumber": accession_number},
        }

        try:
            response = self._post(f"/modalities/{modality}/query", json=study_query)
            query_result = response.json()
            query_id = query_result.get("ID")

            if not query_id:
                return []

            # 獲取查詢結果
            answers_response = self._get(f"/queries/{query_id}/answers")
            answers = answers_response.json()

            if not answers:
                return []

            # 查詢系列
            series_list: list[SeriesMeta] = []
            for answer_idx in answers:
                # 獲取 Study 級別資訊
                answer_response = self._get(
                    f"/queries/{query_id}/answers/{answer_idx}/content"
                )
                study_content = answer_response.json()
                study_uid = study_content.get("0020,000d", "")  # StudyInstanceUID

                # 查詢該 Study 的所有 Series
                series_query = {
                    "Level": "Series",
                    "Query": {"StudyInstanceUID": study_uid},
                }
                series_response = self._post(
                    f"/modalities/{modality}/query", json=series_query
                )
                series_query_result = series_response.json()
                series_query_id = series_query_result.get("ID")

                if series_query_id:
                    series_answers_response = self._get(
                        f"/queries/{series_query_id}/answers"
                    )
                    series_answers = series_answers_response.json()

                    for series_idx in series_answers:
                        series_content_response = self._get(
                            f"/queries/{series_query_id}/answers/{series_idx}/content"
                        )
                        series_content = series_content_response.json()

                        series_meta = SeriesMeta(
                            series_instance_uid=series_content.get("0020,000e", ""),
                            series_description=series_content.get("0008,103e", ""),
                            modality=series_content.get("0008,0060", ""),
                            series_number=int(series_content.get("0020,0011", "0")),
                        )
                        series_list.append(series_meta)

            return series_list

        except requests.exceptions.HTTPError:
            return []

    def c_move(
        self,
        modality: str,
        target_aet: str,
        accession_number: str,
        series_uid: Optional[str] = None,
    ) -> Optional[str]:
        """
        執行 C-MOVE 操作

        Args:
            modality: 遠端 modality 名稱
            target_aet: 目標 AET
            accession_number: Accession Number
            series_uid: 系列 UID（可選，不提供則移動整個 Study）

        Returns:
            Job ID 或 None
        """
        # 建立查詢
        query: dict[str, Any] = {
            "Level": "Series" if series_uid else "Study",
            "Query": {"AccessionNumber": accession_number},
        }

        if series_uid:
            query["Query"]["SeriesInstanceUID"] = series_uid

        try:
            # 執行查詢
            response = self._post(f"/modalities/{modality}/query", json=query)
            query_result = response.json()
            query_id = query_result.get("ID")

            if not query_id:
                return None

            # 執行 C-MOVE
            move_response = self._post(
                f"/queries/{query_id}/retrieve",
                json={"TargetAet": target_aet, "Asynchronous": True},
            )
            move_result = move_response.json()

            return move_result.get("ID")

        except requests.exceptions.HTTPError:
            return None

    def wait_for_job(
        self,
        job_id: str,
        timeout: int = 300,
        poll_interval: float = 1.0,
    ) -> bool:
        """
        等待 Job 完成

        Args:
            job_id: Job ID
            timeout: 超時時間（秒）
            poll_interval: 輪詢間隔（秒）

        Returns:
            是否成功完成
        """
        start_time = time.time()

        while True:
            if time.time() - start_time > timeout:
                return False

            try:
                response = self._get(f"/jobs/{job_id}")
                job_info = response.json()
                state = job_info.get("State", "")

                if state == "Success":
                    return True
                elif state in ("Failure", "Paused"):
                    return False

                time.sleep(poll_interval)

            except requests.exceptions.HTTPError:
                return False

    def download_instance(self, instance_id: str) -> Optional[bytes]:
        """
        下載單一實例

        Args:
            instance_id: Orthanc 實例 ID

        Returns:
            DICOM 檔案內容或 None
        """
        try:
            response = self._get(f"/instances/{instance_id}/file")
            return response.content
        except requests.exceptions.HTTPError:
            return None

    def download_series(
        self,
        series_id: str,
        output_dir: Path,
        progress_callback: Optional[callable] = None,  # type: ignore[type-arg]
    ) -> list[Path]:
        """
        下載整個系列

        Args:
            series_id: Orthanc 系列 ID
            output_dir: 輸出目錄
            progress_callback: 進度回調函數

        Returns:
            下載的檔案路徑列表
        """
        output_dir.mkdir(parents=True, exist_ok=True)
        downloaded_files: list[Path] = []

        try:
            response = self._get(f"/series/{series_id}")
            series_data = response.json()
            instances = series_data.get("Instances", [])

            for i, instance_id in enumerate(instances):
                content = self.download_instance(instance_id)
                if content:
                    # 使用實例編號作為檔名
                    file_path = output_dir / f"{i:04d}.dcm"
                    file_path.write_bytes(content)
                    downloaded_files.append(file_path)

                    if progress_callback:
                        progress_callback(i + 1, len(instances))

        except requests.exceptions.HTTPError:
            pass

        return downloaded_files

    def analyze_dicom_data(self, dicom_data: bytes) -> Optional[dict[str, Any]]:
        """
        分析 DICOM 資料

        Args:
            dicom_data: DICOM 檔案內容

        Returns:
            分析結果或 None
        """
        if not self.analyze_url:
            return None

        try:
            files = {"file": ("dicom.dcm", io.BytesIO(dicom_data), "application/dicom")}
            response = requests.post(
                self.analyze_url,
                files=files,
                timeout=self.timeout,
            )
            response.raise_for_status()
            return response.json()

        except requests.exceptions.RequestException:
            return None

    def sample_series_type(
        self,
        series_id: str,
    ) -> Optional[str]:
        """
        透過採樣分析系列類型

        Args:
            series_id: Orthanc 系列 ID

        Returns:
            系列類型或 None
        """
        try:
            response = self._get(f"/series/{series_id}")
            series_data = response.json()
            instances = series_data.get("Instances", [])

            if not instances:
                return None

            # 取第一個實例進行分析
            content = self.download_instance(instances[0])
            if not content:
                return None

            result = self.analyze_dicom_data(content)
            if result and "series_type" in result:
                return result["series_type"]

            return None

        except requests.exceptions.HTTPError:
            return None

    def get_local_series(self, accession_number: str) -> list[SeriesMeta]:
        """
        獲取本地已有的系列

        Args:
            accession_number: Accession Number

        Returns:
            系列列表
        """
        study_info = self.find_study_by_accession(accession_number)
        if not study_info or not study_info.orthanc_id:
            return []

        return self.get_study_series(study_info.orthanc_id)

    def parse_dicom_study_info(self, dicom_data: bytes) -> Optional[StudyInfo]:
        """
        從 DICOM 資料解析研究資訊

        Args:
            dicom_data: DICOM 檔案內容

        Returns:
            StudyInfo 或 None
        """
        if pydicom is None:
            return None

        try:
            ds = pydicom.dcmread(io.BytesIO(dicom_data))

            return StudyInfo(
                study_instance_uid=str(getattr(ds, "StudyInstanceUID", "")),
                accession_number=str(getattr(ds, "AccessionNumber", "")),
                patient_id=str(getattr(ds, "PatientID", "")),
                patient_name=str(getattr(ds, "PatientName", "")),
                study_date=str(getattr(ds, "StudyDate", "")),
                study_description=str(getattr(ds, "StudyDescription", "")),
            )

        except Exception:
            return None
