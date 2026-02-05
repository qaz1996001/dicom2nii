"""Pytest fixtures for dicom2nii native bindings tests.

This module provides shared fixtures for testing the PyO3 bindings.
"""

import pytest
from pathlib import Path


@pytest.fixture
def native_available():
    """Check if native bindings are available.

    Returns:
        bool: True if native backend is available, False otherwise.
    """
    from dicom2nii import is_native_available
    return is_native_available()


@pytest.fixture
def skip_if_no_native(native_available):
    """Skip test if native bindings are not available.

    Usage:
        def test_something(skip_if_no_native):
            # Test code that requires native backend
            pass
    """
    if not native_available:
        pytest.skip("Native backend not available")


@pytest.fixture
def sample_dicom_dir():
    """Provide path to test DICOM directory if available.

    Returns:
        Path: Path to test DICOM data directory.

    Raises:
        pytest.skip: If test data is not available.
    """
    # Check common test data locations
    possible_paths = [
        Path(__file__).parent / "test_data" / "dicom",
        Path(__file__).parent.parent / "test_data" / "dicom",
        Path(__file__).parent / "fixtures" / "dicom",
    ]

    for path in possible_paths:
        if path.exists() and any(path.iterdir()):
            return path

    pytest.skip("Test DICOM data not available")


@pytest.fixture
def sample_dicom_file(sample_dicom_dir):
    """Provide path to a single test DICOM file if available.

    Returns:
        Path: Path to a single DICOM file.

    Raises:
        pytest.skip: If no DICOM files are found.
    """
    # Find first .dcm file
    dcm_files = list(sample_dicom_dir.glob("**/*.dcm"))
    if not dcm_files:
        # Try files without extension (common for DICOM)
        dcm_files = [
            f for f in sample_dicom_dir.glob("**/*")
            if f.is_file() and not f.suffix
        ]

    if not dcm_files:
        pytest.skip("No DICOM files found in test data directory")

    return dcm_files[0]


@pytest.fixture
def temp_output_dir(tmp_path):
    """Provide a temporary directory for test outputs.

    Returns:
        Path: Temporary directory path that will be cleaned up after test.
    """
    output_dir = tmp_path / "output"
    output_dir.mkdir(exist_ok=True)
    return output_dir


@pytest.fixture
def mock_metadata():
    """Create a mock metadata dictionary for testing.

    Returns:
        dict: Dictionary with common DICOM metadata fields.
    """
    return {
        "patient_id": "TEST001",
        "study_date": "20240115",
        "modality": "MR",
        "accession_number": "ACC123",
        "series_description": "T1 BRAVO",
        "repetition_time": 2500.0,
        "echo_time": 20.0,
        "inversion_time": None,
        "contrast_agent": None,
        "pulse_sequence_name": "BRAVO",
        "image_type": ["ORIGINAL", "PRIMARY", "M"],
    }


# Markers for test categorization
def pytest_configure(config):
    """Register custom markers."""
    config.addinivalue_line(
        "markers", "native: marks tests that require native backend"
    )
    config.addinivalue_line(
        "markers", "slow: marks tests as slow (deselect with '-m \"not slow\"')"
    )
    config.addinivalue_line(
        "markers", "integration: marks tests that require real DICOM data"
    )
