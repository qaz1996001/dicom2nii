"""DICOM to NIfTI Converter

High-performance medical imaging format conversion with intelligent
series recognition and multi-language support.

This package provides:
- Native Rust acceleration (when available)
- Pure Python fallback implementation
- CLI interface for command-line usage
- Strategy pattern for extensible series recognition
"""

from __future__ import annotations

import sys
from typing import TYPE_CHECKING

__version__ = "3.0.0"

# Try to import native Rust extension
_NATIVE_AVAILABLE = False

try:
    from dicom2nii._native import (
        ConvertManager,
        DicomMetadata,
        StudyConversionResult,
        ModalityEnum,
        ContrastEnum,
        ImageOrientationEnum,
        __version__ as _native_version,
    )
    _NATIVE_AVAILABLE = True
except ImportError:
    # Fall back to pure Python implementation
    _NATIVE_AVAILABLE = False

    # Placeholder classes for type checking
    if TYPE_CHECKING:
        from dicom2nii._native import (
            ConvertManager,
            DicomMetadata,
            StudyConversionResult,
            ModalityEnum,
            ContrastEnum,
            ImageOrientationEnum,
        )


def is_native_available() -> bool:
    """Check if native Rust acceleration is available.

    Returns:
        True if native extension is loaded, False otherwise.
    """
    return _NATIVE_AVAILABLE


def get_backend() -> str:
    """Get the current backend being used.

    Returns:
        "native" if using Rust extension, "python" for pure Python.
    """
    return "native" if _NATIVE_AVAILABLE else "python"


# Re-export main classes if native is available
if _NATIVE_AVAILABLE:
    __all__ = [
        # Core classes
        "ConvertManager",
        "DicomMetadata",
        "StudyConversionResult",
        # Enums
        "ModalityEnum",
        "ContrastEnum",
        "ImageOrientationEnum",
        # Utility functions
        "is_native_available",
        "get_backend",
        # Version
        "__version__",
    ]
else:
    __all__ = [
        "is_native_available",
        "get_backend",
        "__version__",
    ]
