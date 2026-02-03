"""Test dicom2nii package initialization and basic functionality."""

import pytest


def test_package_import():
    """Test that the package can be imported."""
    import dicom2nii
    assert dicom2nii is not None


def test_version_exists():
    """Test that version is defined."""
    from dicom2nii import __version__
    assert __version__ is not None
    assert isinstance(__version__, str)
    assert __version__ == "3.0.0"


def test_backend_functions():
    """Test backend detection functions."""
    from dicom2nii import is_native_available, get_backend

    native_available = is_native_available()
    assert isinstance(native_available, bool)

    backend = get_backend()
    assert backend in ("native", "python")

    # Backend should match native availability
    if native_available:
        assert backend == "native"
    else:
        assert backend == "python"


def test_exports_when_native():
    """Test exports when native backend is available."""
    from dicom2nii import is_native_available

    if is_native_available():
        from dicom2nii import (
            ConvertManager,
            DicomMetadata,
            StudyConversionResult,
            ModalityEnum,
            ContrastEnum,
            ImageOrientationEnum,
        )
        assert ConvertManager is not None
        assert DicomMetadata is not None
        assert StudyConversionResult is not None
        assert ModalityEnum is not None
        assert ContrastEnum is not None
        assert ImageOrientationEnum is not None
    else:
        pytest.skip("Native backend not available")


class TestCLI:
    """Tests for CLI module."""

    def test_cli_import(self):
        """Test that CLI module can be imported."""
        from dicom2nii.cli import main, create_parser
        assert main is not None
        assert create_parser is not None

    def test_parser_creation(self):
        """Test argument parser creation."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        assert parser is not None
        assert parser.prog == "dicom2nii"

    def test_parser_has_subcommands(self):
        """Test that parser has expected subcommands."""
        from dicom2nii.cli import create_parser

        parser = create_parser()

        # Test that help doesn't raise
        try:
            parser.parse_args(["--help"])
        except SystemExit as e:
            assert e.code == 0

    def test_rename_subcommand(self):
        """Test rename subcommand parsing."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        args = parser.parse_args(["rename", "--input", "/input", "--output", "/output"])
        assert args.command == "rename"
        assert args.input == "/input"
        assert args.output == "/output"

    def test_convert_subcommand(self):
        """Test convert subcommand parsing."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        args = parser.parse_args(["convert", "-i", "/input", "-o", "/output"])
        assert args.command == "convert"
        assert args.input == "/input"
        assert args.output == "/output"

    def test_pipeline_subcommand(self):
        """Test pipeline subcommand parsing."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        args = parser.parse_args([
            "pipeline",
            "-i", "/input",
            "--output-dicom", "/dicom",
            "--output-nifti", "/nifti",
        ])
        assert args.command == "pipeline"
        assert args.input == "/input"
        assert args.output_dicom == "/dicom"
        assert args.output_nifti == "/nifti"

    def test_info_subcommand(self):
        """Test info subcommand parsing."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        args = parser.parse_args(["info", "--file", "/path/to/dicom.dcm"])
        assert args.command == "info"
        assert args.file == "/path/to/dicom.dcm"

    def test_workers_default(self):
        """Test default worker count."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        args = parser.parse_args(["rename", "-i", "/in", "-o", "/out"])
        assert args.workers == 4

    def test_workers_custom(self):
        """Test custom worker count."""
        from dicom2nii.cli import create_parser

        parser = create_parser()
        args = parser.parse_args(["rename", "-i", "/in", "-o", "/out", "-w", "8"])
        assert args.workers == 8


class TestDownloadModule:
    """Tests for download module."""

    def test_download_import(self):
        """Test that download module can be imported."""
        from dicom2nii.download import OrthancClient
        assert OrthancClient is not None

    def test_orthanc_client_init(self):
        """Test OrthancClient initialization."""
        from dicom2nii.download import OrthancClient

        client = OrthancClient(
            base_url="http://localhost:8042",
            analyze_url="http://localhost:8000/analyze",
            username="test",
            password="test",
        )
        assert client.base_url == "http://localhost:8042"
        assert client.analyze_url == "http://localhost:8000/analyze"

    def test_orthanc_client_whitelist(self):
        """Test that series whitelist is configured."""
        from dicom2nii.download import OrthancClient

        assert "ADC" in OrthancClient.SERIES_WHITELIST
        assert "DWI" in OrthancClient.SERIES_WHITELIST
        assert "SWAN" in OrthancClient.SERIES_WHITELIST
        assert "MRA_BRAIN" in OrthancClient.SERIES_WHITELIST


class TestConvertModule:
    """Tests for convert module."""

    def test_convert_config_import(self):
        """Test that config module can be imported."""
        from dicom2nii.convert.config import (
            MRSeriesRenameEnum,
            ImageOrientationEnum,
            ContrastEnum,
            ModalityEnum,
        )
        assert MRSeriesRenameEnum is not None
        assert ImageOrientationEnum is not None
        assert ContrastEnum is not None

    def test_convert_manager_import(self):
        """Test that ConvertManager can be imported from convert module."""
        from dicom2nii.convert.dicom_rename_mr import ConvertManager
        assert ConvertManager is not None

    def test_postprocess_manager_import(self):
        """Test that PostProcessManager can be imported."""
        from dicom2nii.convert.dicom_rename_mr_postprocess import PostProcessManager
        assert PostProcessManager is not None

    def test_nifti_converter_import(self):
        """Test that Dicm2NiixConverter can be imported."""
        from dicom2nii.convert.convert_nifti import Dicm2NiixConverter
        assert Dicm2NiixConverter is not None
