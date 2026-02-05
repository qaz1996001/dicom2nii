"""DICOM Download module.

Provides functionality for downloading DICOM from Orthanc PACS servers.
"""

from __future__ import annotations

from .client import OrthancClient

__all__ = ["OrthancClient"]
