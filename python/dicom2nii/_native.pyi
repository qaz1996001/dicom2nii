"""Type stubs for dicom2nii native Rust extension.

This module provides high-performance DICOM to NIfTI conversion
powered by Rust with PyO3 bindings.
"""

from __future__ import annotations
from typing import Optional, List
from enum import Enum

__version__: str

# =============================================================================
# Enumerations
# =============================================================================

class ModalityEnum:
    """Medical imaging modality."""

    CT: ModalityEnum
    MR: ModalityEnum

    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

    @classmethod
    def from_str(cls, s: str) -> ModalityEnum:
        """Parse modality from string (case-insensitive)."""
        ...


class ContrastEnum:
    """Contrast agent status."""

    CE: ContrastEnum  # Contrast Enhanced
    NE: ContrastEnum  # Non-Enhanced

    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

    @classmethod
    def from_str(cls, s: str) -> ContrastEnum:
        """Parse contrast from string (case-insensitive)."""
        ...


class ImageOrientationEnum:
    """Image orientation/plane."""

    AXI: ImageOrientationEnum   # Axial (transverse)
    SAG: ImageOrientationEnum   # Sagittal
    COR: ImageOrientationEnum   # Coronal
    AXIr: ImageOrientationEnum  # Axial reformatted
    SAGr: ImageOrientationEnum  # Sagittal reformatted
    CORr: ImageOrientationEnum  # Coronal reformatted

    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __hash__(self) -> int: ...

    def is_reformatted(self) -> bool:
        """Check if this orientation is from a reformatted (derived) image."""
        ...

    def base_orientation(self) -> ImageOrientationEnum:
        """Get the base orientation (without reformatted suffix)."""
        ...

    @classmethod
    def from_str(cls, s: str) -> ImageOrientationEnum:
        """Parse orientation from string (case-sensitive)."""
        ...


# =============================================================================
# Data Classes
# =============================================================================

class DicomMetadata:
    """DICOM metadata extracted from a file.

    This class provides read-only access to DICOM tags commonly used
    for series identification and organization.
    """

    # Patient Information
    @property
    def patient_id(self) -> Optional[str]: ...

    @property
    def patient_birth_date(self) -> Optional[str]: ...

    @property
    def patient_sex(self) -> Optional[str]: ...

    @property
    def patient_age(self) -> Optional[str]: ...

    # Study Information
    @property
    def study_date(self) -> Optional[str]: ...

    @property
    def study_time(self) -> Optional[str]: ...

    @property
    def accession_number(self) -> Optional[str]: ...

    @property
    def modality(self) -> Optional[str]: ...

    @property
    def study_description(self) -> Optional[str]: ...

    # Series Information
    @property
    def series_date(self) -> Optional[str]: ...

    @property
    def series_time(self) -> Optional[str]: ...

    @property
    def series_description(self) -> Optional[str]: ...

    @property
    def series_number(self) -> Optional[int]: ...

    # Image Information
    @property
    def image_type(self) -> List[str]: ...

    # MR-specific Parameters
    @property
    def mr_acquisition_type(self) -> Optional[str]: ...

    @property
    def repetition_time(self) -> Optional[float]: ...

    @property
    def echo_time(self) -> Optional[float]: ...

    @property
    def inversion_time(self) -> Optional[float]: ...

    @property
    def contrast_agent(self) -> Optional[str]: ...

    @property
    def pulse_sequence_name(self) -> Optional[str]: ...

    # Diffusion Parameters
    @property
    def b_value(self) -> Optional[int]: ...

    @property
    def dti_diffusion_directions(self) -> Optional[int]: ...

    # Vendor Information
    @property
    def manufacturer_model(self) -> Optional[str]: ...

    @classmethod
    def from_file(cls, path: str) -> DicomMetadata:
        """Read DICOM metadata from a file.

        Args:
            path: Path to the DICOM file.

        Returns:
            DicomMetadata instance with extracted values.

        Raises:
            IOError: If the file cannot be read.
            ValueError: If the file is not a valid DICOM file.
        """
        ...

    def modality_enum(self) -> Optional[ModalityEnum]:
        """Get the parsed modality as an enum."""
        ...

    def get_contrast(self) -> ContrastEnum:
        """Determine contrast status from tags and description."""
        ...

    def generate_study_folder(self) -> str:
        """Generate a standardized study folder name.

        Format: PatientID_StudyDate_Modality_AccessionNumber
        """
        ...


class StudyConversionResult:
    """Result of converting a complete DICOM study to NIfTI.

    Contains summary statistics and metadata about the conversion process.
    """

    @property
    def study_folder(self) -> str:
        """Output study folder name."""
        ...

    @property
    def patient_id(self) -> Optional[str]:
        """Patient ID from DICOM tags."""
        ...

    @property
    def study_date(self) -> Optional[str]:
        """Study date from DICOM tags."""
        ...

    @property
    def total_files(self) -> int:
        """Total number of DICOM files processed."""
        ...

    @property
    def total_series(self) -> int:
        """Total number of series identified."""
        ...

    @property
    def successful(self) -> int:
        """Number of successfully converted series."""
        ...

    @property
    def failed(self) -> int:
        """Number of failed conversions."""
        ...

    def is_complete(self) -> bool:
        """Check if all series were successfully converted."""
        ...

    def success_rate(self) -> float:
        """Get the success rate as a percentage (0-100)."""
        ...


# =============================================================================
# Conversion Manager
# =============================================================================

class ConvertManager:
    """High-level manager for DICOM to NIfTI conversion.

    This class orchestrates the complete conversion pipeline:
    1. Scan input directory for DICOM files
    2. Group files by series
    3. Identify series type using strategy registry
    4. Convert each series to NIfTI format

    Example:
        >>> manager = ConvertManager()
        >>> result = manager.process_directory("/path/to/dicom", "/path/to/output")
        >>> print(f"Converted {result.successful}/{result.total_series} series")
    """

    def __init__(self) -> None:
        """Create a new ConvertManager with default settings."""
        ...

    def process_directory(self, input_dir: str, output_dir: str) -> StudyConversionResult:
        """Process a directory of DICOM files.

        Scans the input directory for DICOM files, groups them by series,
        identifies series types, and converts each to NIfTI format.

        Args:
            input_dir: Path to directory containing DICOM files.
            output_dir: Path to output directory for NIfTI files.

        Returns:
            StudyConversionResult with conversion statistics.

        Raises:
            IOError: If directories cannot be accessed.
        """
        ...

    def identify_series(self, path: str) -> str:
        """Identify the series type of a single DICOM file.

        Args:
            path: Path to a DICOM file.

        Returns:
            Identified series name (e.g., "T1BRAVO_AXI") or "unknown".
        """
        ...

    def strategy_count(self) -> int:
        """Get the number of registered processing strategies."""
        ...


# =============================================================================
# Module-level Functions
# =============================================================================

def get_version() -> str:
    """Get the native library version."""
    ...
