"""DICOM to NIfTI CLI module.

Provides command-line interface for DICOM processing operations:
- rename: Rename DICOM series based on intelligent classification
- convert: Convert DICOM to NIfTI format using dcm2niix
- pipeline: Complete rename + convert workflow
- download: Download DICOM from Orthanc PACS
- check: Validate DICOM files and organization
- info: Display DICOM metadata information
"""

from __future__ import annotations

import argparse
import sys
from typing import Optional, Sequence

from .commands import (
    rename_command,
    convert_command,
    pipeline_command,
    download_command,
    check_command,
    info_command,
)


def create_parser() -> argparse.ArgumentParser:
    """Create the main argument parser with subcommands."""
    parser = argparse.ArgumentParser(
        prog="dicom2nii",
        description="High-performance DICOM to NIfTI converter with intelligent series recognition",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  dicom2nii rename --input ./raw_dicom --output ./renamed_dicom
  dicom2nii convert --input ./renamed_dicom --output ./nifti
  dicom2nii pipeline --input ./raw_dicom --output-dicom ./renamed --output-nifti ./nifti
  dicom2nii download --accession ACC123456 --url http://orthanc:8042
  dicom2nii check --input ./dicom_folder
  dicom2nii info --file ./dicom/IM0001.dcm
        """,
    )

    parser.add_argument(
        "--version",
        action="version",
        version=_get_version_string(),
    )

    parser.add_argument(
        "--backend",
        choices=["auto", "native", "python"],
        default="auto",
        help="Processing backend: auto (default), native (Rust), or python",
    )

    subparsers = parser.add_subparsers(
        title="commands",
        description="Available commands",
        dest="command",
        required=True,
    )

    # Rename command
    rename_parser = subparsers.add_parser(
        "rename",
        help="Rename DICOM series based on intelligent classification",
        description="Scan DICOM files, classify series types, and organize into standardized folders",
    )
    rename_parser.add_argument(
        "--input", "-i",
        required=True,
        help="Input directory containing raw DICOM files",
    )
    rename_parser.add_argument(
        "--output", "-o",
        required=True,
        help="Output directory for renamed DICOM files",
    )
    rename_parser.add_argument(
        "--workers", "-w",
        type=int,
        default=4,
        help="Number of parallel workers (default: 4)",
    )
    rename_parser.set_defaults(func=rename_command)

    # Convert command
    convert_parser = subparsers.add_parser(
        "convert",
        help="Convert DICOM to NIfTI format using dcm2niix",
        description="Convert renamed DICOM directories to NIfTI format",
    )
    convert_parser.add_argument(
        "--input", "-i",
        required=True,
        help="Input directory containing renamed DICOM files",
    )
    convert_parser.add_argument(
        "--output", "-o",
        required=True,
        help="Output directory for NIfTI files",
    )
    convert_parser.add_argument(
        "--workers", "-w",
        type=int,
        default=4,
        help="Number of parallel workers (default: 4)",
    )
    convert_parser.set_defaults(func=convert_command)

    # Pipeline command
    pipeline_parser = subparsers.add_parser(
        "pipeline",
        help="Complete rename + convert workflow",
        description="Run full DICOM to NIfTI pipeline: rename, postprocess, convert",
    )
    pipeline_parser.add_argument(
        "--input", "-i",
        required=True,
        help="Input directory containing raw DICOM files",
    )
    pipeline_parser.add_argument(
        "--output-dicom", "-od",
        required=True,
        help="Output directory for renamed DICOM files",
    )
    pipeline_parser.add_argument(
        "--output-nifti", "-on",
        required=True,
        help="Output directory for NIfTI files",
    )
    pipeline_parser.add_argument(
        "--workers", "-w",
        type=int,
        default=4,
        help="Number of parallel workers (default: 4)",
    )
    pipeline_parser.set_defaults(func=pipeline_command)

    # Download command
    download_parser = subparsers.add_parser(
        "download",
        help="Download DICOM from Orthanc PACS",
        description="Download DICOM series from Orthanc PACS server using C-MOVE",
    )
    download_parser.add_argument(
        "--accession", "-a",
        help="Accession number to download",
    )
    download_parser.add_argument(
        "--csv",
        help="CSV file with accession numbers",
    )
    download_parser.add_argument(
        "--url",
        default="http://localhost:8042",
        help="Orthanc base URL (default: http://localhost:8042)",
    )
    download_parser.add_argument(
        "--analyze-url",
        help="Analysis API URL for series classification",
    )
    download_parser.add_argument(
        "--modality",
        default="PACS",
        help="Source modality name (default: PACS)",
    )
    download_parser.add_argument(
        "--target-aet",
        default="ORTHANC",
        help="Target AET (default: ORTHANC)",
    )
    download_parser.add_argument(
        "--username", "-u",
        help="Orthanc username",
    )
    download_parser.add_argument(
        "--password", "-p",
        help="Orthanc password",
    )
    download_parser.add_argument(
        "--output", "-o",
        help="Output directory for downloaded DICOM files",
    )
    download_parser.add_argument(
        "--concurrent", "-c",
        type=int,
        default=3,
        help="Number of concurrent downloads (default: 3)",
    )
    download_parser.set_defaults(func=download_command)

    # Check command
    check_parser = subparsers.add_parser(
        "check",
        help="Validate DICOM files and organization",
        description="Check DICOM files for validity and proper organization",
    )
    check_parser.add_argument(
        "--input", "-i",
        required=True,
        help="Input directory to check",
    )
    check_parser.add_argument(
        "--fix",
        action="store_true",
        help="Attempt to fix issues automatically",
    )
    check_parser.add_argument(
        "--report",
        help="Output report file (JSON format)",
    )
    check_parser.set_defaults(func=check_command)

    # Info command
    info_parser = subparsers.add_parser(
        "info",
        help="Display DICOM metadata information",
        description="Read and display DICOM file metadata",
    )
    info_parser.add_argument(
        "--file", "-f",
        required=True,
        help="DICOM file to read",
    )
    info_parser.add_argument(
        "--json",
        action="store_true",
        help="Output as JSON",
    )
    info_parser.add_argument(
        "--identify",
        action="store_true",
        help="Also identify series type",
    )
    info_parser.set_defaults(func=info_command)

    return parser


def _get_version_string() -> str:
    """Get version string with backend information."""
    from dicom2nii import __version__, get_backend, is_native_available

    backend_info = f"backend: {get_backend()}"
    if is_native_available():
        backend_info += " (Rust acceleration enabled)"
    else:
        backend_info += " (pure Python)"

    return f"dicom2nii {__version__} ({backend_info})"


def main(argv: Optional[Sequence[str]] = None) -> int:
    """Main CLI entry point.

    Args:
        argv: Command line arguments. If None, uses sys.argv[1:].

    Returns:
        Exit code (0 for success, non-zero for errors).
    """
    parser = create_parser()
    args = parser.parse_args(argv)

    # Set backend preference
    if args.backend != "auto":
        import os
        os.environ["DICOM2NII_BACKEND"] = args.backend

    try:
        return args.func(args)
    except KeyboardInterrupt:
        print("\nOperation cancelled by user")
        return 130
    except Exception as e:
        print(f"Error: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
