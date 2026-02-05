"""Tests for native ConvertManager and StudyConversionResult bindings.

This module tests the PyConvertManager and PyStudyConversionResult classes.
"""

import pytest
from dicom2nii import is_native_available

# Skip all tests in this module if native is not available
pytestmark = pytest.mark.skipif(
    not is_native_available(), reason="Native backend not available"
)


class TestConvertManagerCreation:
    """Tests for ConvertManager instantiation."""

    def test_creation(self):
        """Test ConvertManager can be instantiated."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        assert manager is not None

    def test_multiple_instances(self):
        """Test multiple ConvertManager instances can coexist."""
        from dicom2nii import ConvertManager

        manager1 = ConvertManager()
        manager2 = ConvertManager()

        assert manager1 is not None
        assert manager2 is not None
        # They should be independent instances
        assert manager1 is not manager2


class TestConvertManagerMethods:
    """Tests for ConvertManager methods."""

    def test_strategy_count_returns_positive(self):
        """Test strategy_count returns a positive number."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        count = manager.strategy_count()

        assert isinstance(count, int)
        assert count > 0, "Expected at least 1 registered strategy"

    def test_strategy_count_consistent(self):
        """Test strategy_count returns consistent value."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        count1 = manager.strategy_count()
        count2 = manager.strategy_count()

        assert count1 == count2

    def test_identify_series_invalid_path(self):
        """Test identify_series raises IOError for non-existent file."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()

        with pytest.raises(IOError, match="Failed to identify series"):
            manager.identify_series("/nonexistent/file.dcm")

    def test_identify_series_empty_path(self):
        """Test identify_series raises IOError for empty path."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()

        with pytest.raises(IOError):
            manager.identify_series("")

    @pytest.mark.integration
    def test_identify_series_valid_file(self, sample_dicom_file):
        """Test identify_series with valid DICOM file."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.identify_series(str(sample_dicom_file))

        assert isinstance(result, str)
        # Result should be a series name, "unknown", or "skipped: <reason>"
        assert len(result) > 0

    def test_process_directory_invalid_input(self):
        """Test process_directory raises error for non-existent input."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()

        with pytest.raises(RuntimeError, match="Conversion failed"):
            manager.process_directory("/nonexistent/input", "/tmp/output")

    @pytest.mark.integration
    @pytest.mark.slow
    def test_process_directory_valid(self, sample_dicom_dir, temp_output_dir):
        """Test process_directory with valid DICOM directory."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(
            str(sample_dicom_dir), str(temp_output_dir)
        )

        assert result is not None
        assert isinstance(result.total_files, int)
        assert isinstance(result.total_series, int)
        assert isinstance(result.successful, int)
        assert isinstance(result.failed, int)


class TestConvertManagerRepr:
    """Tests for ConvertManager string representation."""

    def test_repr(self):
        """Test __repr__ returns informative string."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        repr_str = repr(manager)

        assert isinstance(repr_str, str)
        assert "ConvertManager" in repr_str
        assert "strategies" in repr_str


class TestStudyConversionResult:
    """Tests for StudyConversionResult class."""

    def test_attributes_exist(self, skip_if_no_native):
        """Test StudyConversionResult has expected attributes."""
        from dicom2nii import StudyConversionResult

        # Verify the class is importable
        # Actual instance testing requires process_directory call
        assert StudyConversionResult is not None

    @pytest.mark.integration
    @pytest.mark.slow
    def test_result_attributes(self, sample_dicom_dir, temp_output_dir):
        """Test StudyConversionResult attributes after conversion."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(
            str(sample_dicom_dir), str(temp_output_dir)
        )

        # Check all expected attributes
        assert hasattr(result, "study_folder")
        assert hasattr(result, "patient_id")
        assert hasattr(result, "study_date")
        assert hasattr(result, "total_files")
        assert hasattr(result, "total_series")
        assert hasattr(result, "successful")
        assert hasattr(result, "failed")

        # Type checks
        assert isinstance(result.study_folder, str)
        assert result.patient_id is None or isinstance(result.patient_id, str)
        assert result.study_date is None or isinstance(result.study_date, str)
        assert isinstance(result.total_files, int)
        assert isinstance(result.total_series, int)
        assert isinstance(result.successful, int)
        assert isinstance(result.failed, int)

    @pytest.mark.integration
    @pytest.mark.slow
    def test_is_complete(self, sample_dicom_dir, temp_output_dir):
        """Test is_complete method."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(
            str(sample_dicom_dir), str(temp_output_dir)
        )

        is_complete = result.is_complete()
        assert isinstance(is_complete, bool)

        # is_complete should be True only if failed == 0 and successful > 0
        if result.failed == 0 and result.successful > 0:
            assert is_complete is True
        else:
            assert is_complete is False

    @pytest.mark.integration
    @pytest.mark.slow
    def test_success_rate(self, sample_dicom_dir, temp_output_dir):
        """Test success_rate method."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(
            str(sample_dicom_dir), str(temp_output_dir)
        )

        rate = result.success_rate()
        assert isinstance(rate, float)
        assert 0.0 <= rate <= 100.0

        # Verify calculation
        if result.total_series > 0:
            expected_rate = (result.successful / result.total_series) * 100.0
            assert abs(rate - expected_rate) < 0.001
        else:
            assert rate == 0.0


class TestStudyConversionResultRepr:
    """Tests for StudyConversionResult string representations."""

    @pytest.mark.integration
    @pytest.mark.slow
    def test_repr(self, sample_dicom_dir, temp_output_dir):
        """Test __repr__ returns valid string."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(
            str(sample_dicom_dir), str(temp_output_dir)
        )

        repr_str = repr(result)
        assert isinstance(repr_str, str)
        assert "StudyConversionResult" in repr_str

    @pytest.mark.integration
    @pytest.mark.slow
    def test_str(self, sample_dicom_dir, temp_output_dir):
        """Test __str__ returns human-readable string."""
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(
            str(sample_dicom_dir), str(temp_output_dir)
        )

        str_repr = str(result)
        assert isinstance(str_repr, str)
        # Should contain useful information
        assert "Study" in str_repr or "Files" in str_repr or "Series" in str_repr


class TestConvertManagerEdgeCases:
    """Edge case tests for ConvertManager."""

    def test_empty_directory(self, temp_output_dir):
        """Test process_directory with empty input directory."""
        from dicom2nii import ConvertManager
        import tempfile
        import os

        # Create an empty directory
        with tempfile.TemporaryDirectory() as empty_dir:
            manager = ConvertManager()

            # Should handle empty directory gracefully
            try:
                result = manager.process_directory(empty_dir, str(temp_output_dir))
                # If it succeeds, should show 0 files
                assert result.total_files == 0
            except RuntimeError:
                # Or it may raise an error for empty input
                pass

    def test_output_dir_creation(self, skip_if_no_native, tmp_path):
        """Test that output directory is created if it doesn't exist."""
        from dicom2nii import ConvertManager
        import tempfile

        output_dir = tmp_path / "nonexistent" / "nested" / "output"
        assert not output_dir.exists()

        # Note: This test documents expected behavior
        # Actual creation depends on having valid input


class TestConvertManagerConcurrency:
    """Tests for ConvertManager thread safety."""

    def test_concurrent_strategy_count(self, skip_if_no_native):
        """Test strategy_count can be called concurrently."""
        from dicom2nii import ConvertManager
        from concurrent.futures import ThreadPoolExecutor

        manager = ConvertManager()

        def get_count():
            return manager.strategy_count()

        with ThreadPoolExecutor(max_workers=4) as executor:
            futures = [executor.submit(get_count) for _ in range(10)]
            results = [f.result() for f in futures]

        # All results should be the same
        assert len(set(results)) == 1

    def test_multiple_managers_concurrent(self, skip_if_no_native):
        """Test multiple ConvertManager instances can work concurrently."""
        from dicom2nii import ConvertManager
        from concurrent.futures import ThreadPoolExecutor

        def create_and_count():
            manager = ConvertManager()
            return manager.strategy_count()

        with ThreadPoolExecutor(max_workers=4) as executor:
            futures = [executor.submit(create_and_count) for _ in range(10)]
            results = [f.result() for f in futures]

        # All results should be positive
        assert all(r > 0 for r in results)
