"""Orthanc PACS client for DICOM download.

Provides HTTP client for interacting with Orthanc PACS servers,
including C-MOVE operations and series analysis.
"""

from __future__ import annotations

import time
from typing import Any, Dict, List, Optional, Set

import requests
from urllib3.exceptions import InsecureRequestWarning

# Disable SSL warnings
requests.packages.urllib3.disable_warnings(InsecureRequestWarning)


class OrthancClient:
    """Client for Orthanc PACS server operations.

    Supports querying, downloading, and analyzing DICOM series
    with intelligent filtering based on series type classification.

    Attributes:
        base_url: Orthanc server base URL.
        analyze_url: Analysis API URL for series classification.
        session: Requests session for HTTP operations.
    """

    # Series whitelist for download filtering
    SERIES_WHITELIST: Set[str] = {
        "ADC", "DWI", "DWI0", "DWI1000", "SWAN",
        "MRA_BRAIN", "T1FLAIR_AXI", "T1BRAVO_AXI", "T2FLAIR_AXI",
        "ASLSEQ", "ASLSEQATT", "ASLSEQATT_COLOR", "ASLSEQCBF", "ASLSEQCBF_COLOR",
        "ASLSEQPW", "ASLPROD", "ASLPRODCBF", "ASLPRODCBF_COLOR",
        "DSC", "DSCCBF_COLOR", "DSCCBV_COLOR", "DSCMTT_COLOR",
    }

    # Keywords for direct download without analysis
    DIRECT_DOWNLOAD_KEYWORDS: Set[str] = {
        "MRA_BRAIN",
    }

    def __init__(
        self,
        base_url: str,
        analyze_url: Optional[str] = None,
        username: Optional[str] = None,
        password: Optional[str] = None,
        verify_ssl: bool = False,
    ) -> None:
        """Initialize OrthancClient.

        Args:
            base_url: Orthanc server base URL.
            analyze_url: Optional analysis API URL for series classification.
            username: Optional username for authentication.
            password: Optional password for authentication.
            verify_ssl: Whether to verify SSL certificates (default: False).
        """
        self.base_url = base_url.rstrip("/")
        self.analyze_url = analyze_url

        self.session = requests.Session()
        if username and password:
            self.session.auth = (username, password)
        self.session.verify = verify_ssl
        self.default_timeout = (10.0, 60.0)

    def _request(
        self,
        method: str,
        endpoint: str,
        **kwargs: Any,
    ) -> Any:
        """Execute HTTP request to Orthanc server.

        Args:
            method: HTTP method (GET, POST, DELETE, etc.).
            endpoint: API endpoint path.
            **kwargs: Additional request arguments.

        Returns:
            JSON response from server.

        Raises:
            requests.HTTPError: If request fails.
        """
        url = f"{self.base_url}/{endpoint.lstrip('/')}"
        if "timeout" not in kwargs:
            kwargs["timeout"] = self.default_timeout

        # Handle multipart uploads
        if "files" in kwargs and "headers" in kwargs:
            if "Content-Type" in kwargs["headers"]:
                del kwargs["headers"]["Content-Type"]

        response = self.session.request(method, url, **kwargs)
        response.raise_for_status()
        return response.json()

    def get_local_series_uids(self, study_instance_uid: str) -> Set[str]:
        """Get series UIDs for a study that already exist locally.

        Args:
            study_instance_uid: Study Instance UID to check.

        Returns:
            Set of Series Instance UIDs present locally.
        """
        try:
            payload = {
                "Level": "Study",
                "Query": {"StudyInstanceUID": study_instance_uid},
            }
            studies = self._request("POST", "tools/find", json=payload)
            if not studies:
                return set()

            series_list = self._request("GET", f"studies/{studies[0]}/series")
            local_uids = set()
            for series in series_list:
                if "MainDicomTags" in series:
                    uid = series["MainDicomTags"].get("SeriesInstanceUID")
                    if uid:
                        local_uids.add(uid)
            return local_uids
        except Exception:
            return set()

    def query_remote_series(
        self,
        modality: str,
        study_uid: str,
    ) -> List[Dict[str, Any]]:
        """Query remote PACS for series in a study.

        Args:
            modality: DICOM modality/AET name.
            study_uid: Study Instance UID.

        Returns:
            List of series information dictionaries.
        """
        print(f"[Query] Querying remote series (UID: {study_uid})...")
        payload = {
            "Level": "Series",
            "Query": {"StudyInstanceUID": study_uid},
            "Normalize": True,
        }
        resp = self._request("POST", f"modalities/{modality}/query", json=payload)
        q_id = resp.get("ID")

        answers = self._request("GET", f"queries/{q_id}/answers")
        series_list = []
        for idx in answers:
            content = self._request("GET", f"queries/{q_id}/answers/{idx}/content")
            series_list.append({
                "SeriesInstanceUID": content.get("0020,000e", {}).get("Value"),
                "SeriesDescription": content.get("0008,103e", {}).get("Value", ""),
            })

        print(f"✓ Found {len(series_list)} series on remote")
        return series_list

    def get_remote_sample_uid(
        self,
        modality: str,
        series_uid: str,
    ) -> Optional[str]:
        """Get a sample instance UID from a remote series.

        Args:
            modality: DICOM modality/AET name.
            series_uid: Series Instance UID.

        Returns:
            SOP Instance UID of a sample instance, or None.
        """
        payload = {
            "Level": "Instance",
            "Query": {"SeriesInstanceUID": series_uid},
            "Limit": 1,
        }
        resp = self._request("POST", f"modalities/{modality}/query", json=payload)
        q_id = resp.get("ID")

        answers = self._request("GET", f"queries/{q_id}/answers")
        if answers:
            content = self._request("GET", f"queries/{q_id}/answers/{answers[0]}/content")
            return content.get("0008,0018", {}).get("Value")
        return None

    def find_local_uuid(self, sop_uid: str) -> Optional[str]:
        """Find local Orthanc UUID for a SOP Instance UID.

        Args:
            sop_uid: SOP Instance UID.

        Returns:
            Orthanc internal UUID, or None.
        """
        try:
            result = self._request(
                "POST",
                "tools/find",
                json={"Level": "Instance", "Query": {"SOPInstanceUID": sop_uid}},
            )
            return result[0] if result else None
        except Exception:
            return None

    def analyze_dicom(self, dicom_bytes: bytes) -> Optional[str]:
        """Analyze DICOM data to determine series type.

        Args:
            dicom_bytes: Raw DICOM file bytes.

        Returns:
            Series type string, or None if analysis fails.
        """
        if not self.analyze_url:
            return None

        try:
            files = {"dicom_file_list": ("IM0", dicom_bytes, "application/dicom")}
            resp = requests.post(self.analyze_url, files=files, timeout=30)
            if resp.status_code == 200 and resp.json():
                return resp.json()[0].get("series_type")
        except Exception as e:
            print(f"   [API Error] Analyze failed: {e}")
        return None

    def monitor_job(
        self,
        job_id: str,
        poll_interval: int = 2,
        max_attempts: int = 300,
    ) -> bool:
        """Monitor an async Orthanc job until completion.

        Args:
            job_id: Orthanc job ID.
            poll_interval: Seconds between status checks.
            max_attempts: Maximum number of status checks.

        Returns:
            True if job succeeded, False otherwise.
        """
        print(f"   [Job] Monitoring job: {job_id}...")
        attempt = 0

        while attempt < max_attempts:
            try:
                job_info = self._request("GET", f"jobs/{job_id}")
                state = job_info.get("State", "Unknown")
                progress = job_info.get("Progress", 0)

                print(f"\r   [Job] Progress: {progress}% (State: {state})    ", end="", flush=True)

                if state == "Success":
                    print("\n   [Job] ✓ Complete")
                    return True
                elif state == "Failure":
                    print(f"\n   [Job] ✗ Failed: {job_info.get('ErrorDetails')}")
                    return False

                time.sleep(poll_interval)
                attempt += 1
            except Exception:
                return False

        print("\n   [Job] ✗ Timeout")
        return False

    def move_resource(
        self,
        modality: str,
        level: str,
        study_uid: str,
        series_uid: Optional[str] = None,
        sop_uid: Optional[str] = None,
        target_aet: str = "ORTHANC",
        async_mode: bool = True,
    ) -> Optional[str]:
        """Execute C-MOVE to retrieve DICOM resources.

        Args:
            modality: Source DICOM modality/AET.
            level: DICOM query level (Study, Series, Instance).
            study_uid: Study Instance UID.
            series_uid: Optional Series Instance UID.
            sop_uid: Optional SOP Instance UID.
            target_aet: Target AET for C-MOVE.
            async_mode: Whether to run asynchronously.

        Returns:
            Job ID if async, None otherwise.
        """
        resource = {"StudyInstanceUID": study_uid}
        if series_uid:
            resource["SeriesInstanceUID"] = series_uid
        if sop_uid:
            resource["SOPInstanceUID"] = sop_uid

        payload = {
            "Level": level,
            "Resources": [resource],
            "TargetAet": target_aet,
            "Synchronous": not async_mode,
        }

        headers = {"Asynchronous": "true"} if async_mode else {}
        req_timeout = (5.0, 15.0) if not async_mode else (10.0, 60.0)

        resp = self._request(
            "POST",
            f"modalities/{modality}/move",
            json=payload,
            headers=headers,
            timeout=req_timeout,
        )

        return resp.get("ID") if async_mode else None

    def process(
        self,
        modality: str,
        accession: str,
        target_aet: str,
    ) -> None:
        """Process an accession number: query and download matching series.

        Args:
            modality: Source DICOM modality/AET.
            accession: Accession number to process.
            target_aet: Target AET for C-MOVE.
        """
        print(f"--- Processing Accession: {accession} ---")

        # Query for study
        q_payload = {"Level": "Study", "Query": {"AccessionNumber": accession}}
        try:
            q_resp = self._request("POST", f"modalities/{modality}/query", json=q_payload)
        except Exception as e:
            print(f"✗ Query failed: {e}")
            return

        q_id = q_resp.get("ID")
        answers = self._request("GET", f"queries/{q_id}/answers")

        if not answers:
            print("✗ Accession number not found")
            return

        content = self._request("GET", f"queries/{q_id}/answers/0/content")
        study_uid = content.get("0020,000d", {}).get("Value")

        local_uids = self.get_local_series_uids(study_uid)
        remote_series = self.query_remote_series(modality, study_uid)

        for series in remote_series:
            s_uid = series["SeriesInstanceUID"]
            s_desc = series["SeriesDescription"]

            print(f"\n[*] Series: {s_desc}")

            if s_uid in local_uids:
                print("   => [Skip] Already exists locally")
                continue

            should_download = False

            # Check direct download keywords
            if s_desc in self.DIRECT_DOWNLOAD_KEYWORDS:
                print(f"   => [Match] Keyword match ({s_desc}), forcing download")
                should_download = True
            else:
                print("   => [Sample] Analyzing sample...")
                sample_sop = self.get_remote_sample_uid(modality, s_uid)
                if sample_sop:
                    try:
                        self.move_resource(
                            modality=modality,
                            level="Instance",
                            study_uid=study_uid,
                            series_uid=s_uid,
                            sop_uid=sample_sop,
                            target_aet=target_aet,
                            async_mode=False,
                        )

                        local_uuid = self.find_local_uuid(sample_sop)
                        if local_uuid:
                            dicom_data = self.session.get(
                                f"{self.base_url}/instances/{local_uuid}/file",
                                timeout=30,
                            ).content
                            series_type = self.analyze_dicom(dicom_data)
                            print(f"   => [Analyze] Type: {series_type}")

                            if series_type in self.SERIES_WHITELIST:
                                should_download = True

                            # Clean up sample
                            self._request("DELETE", f"instances/{local_uuid}")
                        else:
                            print("   => [Error] Sample not found after download")
                    except Exception as e:
                        print(f"   => [Error] Sample analysis failed: {e}")

            if should_download:
                print("   => [Download] Starting job...")
                try:
                    job_id = self.move_resource(
                        modality=modality,
                        level="Series",
                        study_uid=study_uid,
                        series_uid=s_uid,
                        target_aet=target_aet,
                        async_mode=True,
                    )
                    if job_id:
                        self.monitor_job(job_id)
                except Exception as e:
                    print(f"   => [Error] Download failed: {e}")
            else:
                print("   => [Pass] Skipping")
