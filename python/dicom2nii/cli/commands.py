"""CLI command implementations.

Each command function takes an argparse.Namespace and returns an exit code.
Commands attempt to use native Rust bindings when available, falling back to Python.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from typing import Any, Dict, Optional


def _get_native_available() -> bool:
    """Check if native Rust bindings are available."""
    from dicom2nii import is_native_available
    return is_native_available()


def _use_native_backend(args: argparse.Namespace) -> bool:
    """Determine if native backend should be used based on args and availability."""
    import os
    backend_pref = os.environ.get("DICOM2NII_BACKEND", "auto")

    if backend_pref == "python":
        return False
    if backend_pref == "native":
        if not _get_native_available():
            print("Warning: Native backend requested but not available, using Python")
            return False
        return True
    # auto mode
    return _get_native_available()


def rename_command(args: argparse.Namespace) -> int:
    """Execute the rename command.

    Rename DICOM series based on intelligent classification.
    """
    input_path = pathlib.Path(args.input)
    output_path = pathlib.Path(args.output)
    workers = args.workers

    if not input_path.exists():
        print(f"Error: Input directory does not exist: {input_path}", file=sys.stderr)
        return 1

    output_path.mkdir(parents=True, exist_ok=True)

    print(f"Renaming DICOM series...")
    print(f"  Input:   {input_path}")
    print(f"  Output:  {output_path}")
    print(f"  Workers: {workers}")

    start_time = time.time()

    if _use_native_backend(args):
        # Use native Rust implementation
        print("  Backend: native (Rust)")
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(str(input_path), str(output_path))

        print(f"\nCompleted in {time.time() - start_time:.2f}s")
        print(f"  Total files:  {result.total_files}")
        print(f"  Total series: {result.total_series}")
        print(f"  Successful:   {result.successful}")
        print(f"  Failed:       {result.failed}")
        print(f"  Success rate: {result.success_rate():.1f}%")

        return 0 if result.is_complete() else 1
    else:
        # Use Python implementation
        print("  Backend: python")
        from dicom2nii.convert.dicom_rename_mr import ConvertManager

        dicom_work = min(4, max(1, workers))
        executor = ProcessPoolExecutor(max_workers=dicom_work)

        with executor:
            convert_manager = ConvertManager(input_path=str(input_path), output_path=str(output_path))
            output_study_set = convert_manager.run(executor=executor)

        elapsed = time.time() - start_time
        print(f"\nCompleted in {elapsed:.2f}s")
        if output_study_set:
            print(f"  Studies processed: {len(output_study_set)}")
        return 0


def convert_command(args: argparse.Namespace) -> int:
    """Execute the convert command.

    Convert DICOM to NIfTI format using dcm2niix.
    """
    input_path = pathlib.Path(args.input)
    output_path = pathlib.Path(args.output)
    workers = args.workers

    if not input_path.exists():
        print(f"Error: Input directory does not exist: {input_path}", file=sys.stderr)
        return 1

    output_path.mkdir(parents=True, exist_ok=True)

    print(f"Converting DICOM to NIfTI...")
    print(f"  Input:   {input_path}")
    print(f"  Output:  {output_path}")
    print(f"  Workers: {workers}")

    start_time = time.time()

    # Always use Python implementation for dcm2niix wrapper
    print("  Backend: python (dcm2niix)")
    from dicom2nii.convert.convert_nifti import Dicm2NiixConverter

    nii_work = min(4, max(1, workers))
    executor = ProcessPoolExecutor(max_workers=nii_work)

    with executor:
        converter = Dicm2NiixConverter(input_path=str(input_path), output_path=str(output_path))
        converter.convert_dicom_to_nifti(executor=executor)

    elapsed = time.time() - start_time
    print(f"\nCompleted in {elapsed:.2f}s")
    return 0


def pipeline_command(args: argparse.Namespace) -> int:
    """Execute the pipeline command.

    Complete rename + convert workflow.
    """
    input_path = pathlib.Path(args.input)
    output_dicom = pathlib.Path(args.output_dicom)
    output_nifti = pathlib.Path(args.output_nifti)
    workers = args.workers

    if not input_path.exists():
        print(f"Error: Input directory does not exist: {input_path}", file=sys.stderr)
        return 1

    output_dicom.mkdir(parents=True, exist_ok=True)
    output_nifti.mkdir(parents=True, exist_ok=True)

    print(f"Running DICOM to NIfTI pipeline...")
    print(f"  Input:       {input_path}")
    print(f"  DICOM out:   {output_dicom}")
    print(f"  NIfTI out:   {output_nifti}")
    print(f"  Workers:     {workers}")

    start_time = time.time()

    # Step 1: Rename
    print("\n[Step 1/4] Renaming DICOM series...")
    if _use_native_backend(args):
        print("  Backend: native (Rust)")
        from dicom2nii import ConvertManager

        manager = ConvertManager()
        result = manager.process_directory(str(input_path), str(output_dicom))
        output_study_set = [output_dicom / result.study_folder] if result.study_folder else []
    else:
        print("  Backend: python")
        from dicom2nii.convert.dicom_rename_mr import ConvertManager

        dicom_work = min(4, max(1, workers))
        executor = ProcessPoolExecutor(max_workers=dicom_work)

        with executor:
            convert_manager = ConvertManager(input_path=str(input_path), output_path=str(output_dicom))
            output_study_set = convert_manager.run(executor=executor) or []

    print(f"  Rename complete. Studies: {len(output_study_set)}")

    # Step 2: Post-process DICOM
    print("\n[Step 2/4] Post-processing DICOM...")
    from dicom2nii.convert.dicom_rename_mr_postprocess import PostProcessManager

    post_manager = PostProcessManager()
    for study_path in output_study_set:
        post_manager.post_process(study_path=study_path)
    print("  Post-process complete.")

    # Step 3: List DICOM
    print("\n[Step 3/4] Listing DICOM files...")
    from dicom2nii.convert.list_dicom import list_dicom
    list_dicom(data_path=output_dicom)
    print("  Listing complete.")

    # Step 4: Convert to NIfTI
    print("\n[Step 4/4] Converting to NIfTI...")
    from dicom2nii.convert.convert_nifti import Dicm2NiixConverter

    nii_work = min(4, max(1, workers))
    executor = ProcessPoolExecutor(max_workers=nii_work)

    nifti_output_set = set()
    with executor:
        for study_path in output_study_set:
            converter = Dicm2NiixConverter(input_path=str(study_path), output_path=str(output_nifti))
            result = converter.convert_dicom_to_nifti(executor=executor)
            if result:
                nifti_output_set.update(result if isinstance(result, set) else {result})

    # Step 5: Post-process NIfTI
    print("\n[Step 5/5] Post-processing NIfTI...")
    from dicom2nii.convert.convert_nifti_postprocess import PostProcessManager as NiftiPostProcessor

    nifti_post_manager = NiftiPostProcessor()
    for study_path in nifti_output_set:
        nifti_post_manager.post_process(study_path=study_path)

    elapsed = time.time() - start_time
    print(f"\nPipeline completed in {elapsed:.2f}s")
    print(f"  Studies processed: {len(output_study_set)}")
    print(f"  NIfTI outputs:     {len(nifti_output_set)}")

    return 0


def download_command(args: argparse.Namespace) -> int:
    """Execute the download command.

    Download DICOM from Orthanc PACS.
    """
    if not args.accession and not args.csv:
        print("Error: Either --accession or --csv is required", file=sys.stderr)
        return 1

    print(f"Downloading DICOM from Orthanc PACS...")
    print(f"  URL:        {args.url}")
    print(f"  Modality:   {args.modality}")
    print(f"  Target AET: {args.target_aet}")
    print(f"  Concurrent: {args.concurrent}")

    # Check if native download is available
    if _use_native_backend(args):
        print("  Backend: native (Rust)")
        # Native implementation placeholder - would use dicom-download crate
        print("  Note: Native download not yet implemented, falling back to Python")

    # Python implementation
    print("  Backend: python")

    try:
        import requests
        from urllib3.exceptions import InsecureRequestWarning
        requests.packages.urllib3.disable_warnings(InsecureRequestWarning)
    except ImportError:
        print("Error: requests library required for download", file=sys.stderr)
        return 1

    # Import OrthancClient from download module if available
    try:
        from dicom2nii.download.client import OrthancClient
    except ImportError:
        # Fallback to inline implementation
        print("Warning: Download module not found, using basic implementation")
        return _download_basic(args)

    client = OrthancClient(
        base_url=args.url,
        analyze_url=args.analyze_url,
        username=args.username,
        password=args.password,
    )

    if args.accession:
        accessions = [args.accession]
    else:
        # Read from CSV
        import csv
        accessions = []
        with open(args.csv, 'r') as f:
            reader = csv.DictReader(f)
            for row in reader:
                if 'accession' in row:
                    accessions.append(row['accession'])
                elif 'AccessionNumber' in row:
                    accessions.append(row['AccessionNumber'])

    success_count = 0
    fail_count = 0

    for accession in accessions:
        try:
            print(f"\nProcessing: {accession}")
            client.process(args.modality, accession, args.target_aet)
            success_count += 1
        except Exception as e:
            print(f"  Failed: {e}")
            fail_count += 1

    print(f"\nDownload complete:")
    print(f"  Success: {success_count}")
    print(f"  Failed:  {fail_count}")

    return 0 if fail_count == 0 else 1


def _download_basic(args: argparse.Namespace) -> int:
    """Basic download implementation without full OrthancClient."""
    print("Basic download not implemented - please install full download module")
    return 1


def check_command(args: argparse.Namespace) -> int:
    """Execute the check command.

    Validate DICOM files and organization.
    """
    input_path = pathlib.Path(args.input)

    if not input_path.exists():
        print(f"Error: Input directory does not exist: {input_path}", file=sys.stderr)
        return 1

    print(f"Checking DICOM files...")
    print(f"  Input: {input_path}")

    # Check for native backend
    if _use_native_backend(args):
        print("  Backend: native (Rust)")
        # Placeholder for native checker
        print("  Note: Native checker not yet implemented, falling back to Python")

    # Python implementation
    print("  Backend: python")

    report = {
        "input_path": str(input_path),
        "valid_files": 0,
        "invalid_files": 0,
        "series_count": 0,
        "issues": [],
    }

    try:
        import pydicom
        from pydicom.errors import InvalidDicomError
    except ImportError:
        print("Error: pydicom required for check command", file=sys.stderr)
        return 1

    # Walk through directory
    dicom_files = list(input_path.rglob("*"))
    series_uids = set()

    for file_path in dicom_files:
        if file_path.is_dir():
            continue

        try:
            ds = pydicom.dcmread(str(file_path), stop_before_pixels=True)
            report["valid_files"] += 1

            series_uid = ds.get("SeriesInstanceUID")
            if series_uid:
                series_uids.add(str(series_uid))
        except InvalidDicomError:
            report["invalid_files"] += 1
            report["issues"].append({
                "file": str(file_path),
                "issue": "Invalid DICOM file",
            })
        except Exception as e:
            report["invalid_files"] += 1
            report["issues"].append({
                "file": str(file_path),
                "issue": str(e),
            })

    report["series_count"] = len(series_uids)

    # Print report
    print(f"\nCheck Results:")
    print(f"  Valid files:   {report['valid_files']}")
    print(f"  Invalid files: {report['invalid_files']}")
    print(f"  Series count:  {report['series_count']}")

    if report["issues"]:
        print(f"\nIssues ({len(report['issues'])}):")
        for issue in report["issues"][:10]:  # Show first 10
            print(f"  - {issue['file']}: {issue['issue']}")
        if len(report["issues"]) > 10:
            print(f"  ... and {len(report['issues']) - 10} more")

    # Write report if requested
    if args.report:
        with open(args.report, 'w') as f:
            json.dump(report, f, indent=2)
        print(f"\nReport written to: {args.report}")

    return 0 if report["invalid_files"] == 0 else 1


def info_command(args: argparse.Namespace) -> int:
    """Execute the info command.

    Display DICOM metadata information.
    """
    file_path = pathlib.Path(args.file)

    if not file_path.exists():
        print(f"Error: File does not exist: {file_path}", file=sys.stderr)
        return 1

    # Check for native backend
    if _use_native_backend(args):
        print("Using native (Rust) backend")
        from dicom2nii import DicomMetadata

        try:
            metadata = DicomMetadata.from_file(str(file_path))

            info = {
                "patient_id": metadata.patient_id,
                "patient_birth_date": metadata.patient_birth_date,
                "patient_sex": metadata.patient_sex,
                "patient_age": metadata.patient_age,
                "study_date": metadata.study_date,
                "study_time": metadata.study_time,
                "accession_number": metadata.accession_number,
                "modality": metadata.modality,
                "study_description": metadata.study_description,
                "series_date": metadata.series_date,
                "series_time": metadata.series_time,
                "series_description": metadata.series_description,
                "series_number": metadata.series_number,
                "image_type": metadata.image_type,
                "mr_acquisition_type": metadata.mr_acquisition_type,
                "repetition_time": metadata.repetition_time,
                "echo_time": metadata.echo_time,
                "inversion_time": metadata.inversion_time,
                "contrast_agent": metadata.contrast_agent,
                "pulse_sequence_name": metadata.pulse_sequence_name,
                "b_value": metadata.b_value,
                "dti_diffusion_directions": metadata.dti_diffusion_directions,
                "manufacturer_model": metadata.manufacturer_model,
            }

            if args.identify:
                from dicom2nii import ConvertManager
                manager = ConvertManager()
                info["identified_series"] = manager.identify_series(str(file_path))

        except Exception as e:
            print(f"Error reading DICOM: {e}", file=sys.stderr)
            return 1
    else:
        # Python implementation
        try:
            import pydicom
        except ImportError:
            print("Error: pydicom required for info command", file=sys.stderr)
            return 1

        try:
            ds = pydicom.dcmread(str(file_path), stop_before_pixels=True)

            info = {
                "patient_id": str(ds.get("PatientID", "")),
                "patient_birth_date": str(ds.get("PatientBirthDate", "")),
                "patient_sex": str(ds.get("PatientSex", "")),
                "patient_age": str(ds.get("PatientAge", "")),
                "study_date": str(ds.get("StudyDate", "")),
                "study_time": str(ds.get("StudyTime", "")),
                "accession_number": str(ds.get("AccessionNumber", "")),
                "modality": str(ds.get("Modality", "")),
                "study_description": str(ds.get("StudyDescription", "")),
                "series_date": str(ds.get("SeriesDate", "")),
                "series_time": str(ds.get("SeriesTime", "")),
                "series_description": str(ds.get("SeriesDescription", "")),
                "series_number": ds.get("SeriesNumber"),
                "image_type": list(ds.get("ImageType", [])),
                "mr_acquisition_type": str(ds.get("MRAcquisitionType", "")),
                "repetition_time": ds.get("RepetitionTime"),
                "echo_time": ds.get("EchoTime"),
                "inversion_time": ds.get("InversionTime"),
                "contrast_agent": str(ds.get("ContrastBolusAgent", "")),
                "manufacturer_model": str(ds.get("ManufacturerModelName", "")),
            }

            if args.identify:
                from dicom2nii.convert.dicom_rename_mr import ConvertManager
                manager = ConvertManager(input_path=".", output_path=".")
                # Note: This would need the actual identify method
                info["identified_series"] = "unknown"

        except Exception as e:
            print(f"Error reading DICOM: {e}", file=sys.stderr)
            return 1

    # Output
    if args.json:
        print(json.dumps(info, indent=2, default=str))
    else:
        print(f"DICOM Metadata: {file_path.name}")
        print("-" * 50)
        for key, value in info.items():
            if value is not None and value != "" and value != []:
                key_display = key.replace("_", " ").title()
                print(f"  {key_display}: {value}")

    return 0
