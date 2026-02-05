//! Command implementations
//!
//! This module implements the actual logic for each CLI command.

use crate::cli::args::*;
use crate::config::{
    EnumExt, MRSeriesRenameEnum, ModalityEnum, T1SeriesRenameEnum, T2SeriesRenameEnum,
};
use crate::manager::{ConvertManager, OrganizeResult, SeriesOrganizer};
use crate::nifti::NiftiConverter;
use crate::postprocess::{DicomPostProcessManager, NiftiPostProcessManager};
use crate::strategies::StrategyRegistry;
use crate::utils::fs::{collect_dicom_files, ensure_dir, remove_dir_if_exists};
use crate::utils::ProcessingTimer;

use anyhow::{Context, Result};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::Arc;
use tracing::{info, warn};

/// Run the rename command
pub fn rename(args: RenameArgs) -> Result<()> {
    let _timer = ProcessingTimer::start("DICOM rename");

    info!("Starting DICOM rename");
    info!("  Input:  {:?}", args.input);
    info!("  Output: {:?}", args.output);

    // Validate input directory
    if !args.input.exists() {
        anyhow::bail!("Input directory does not exist: {:?}", args.input);
    }

    // Create strategy registry with all default strategies
    let registry = Arc::new(StrategyRegistry::with_all_default_strategies());

    // Create series organizer
    // Default is copy mode (--move flag disables copy mode)
    let organizer = SeriesOrganizer::new(registry).with_copy_mode(!args.r#move);

    // Collect all DICOM files
    println!("Scanning for DICOM files...");
    let dicom_files = collect_dicom_files(&args.input, true)?;
    let file_paths: Vec<_> = dicom_files.iter().map(|f| f.path.clone()).collect();

    if file_paths.is_empty() {
        println!("No DICOM files found in {:?}", args.input);
        return Ok(());
    }

    println!("Found {} DICOM files", file_paths.len());

    if args.dry_run {
        // Dry run: preview groups without making changes
        println!("\n=== Dry Run Mode - Preview ===\n");

        let groups = organizer.group_by_series(&file_paths)?;

        println!("Identified {} series groups:", groups.len());
        for (series_name, files) in &groups {
            println!("  {} ({} files)", series_name, files.len());
            if files.len() <= 3 {
                for f in files {
                    println!(
                        "    - {}",
                        f.file_name().unwrap_or_default().to_string_lossy()
                    );
                }
            } else {
                for f in files.iter().take(2) {
                    println!(
                        "    - {}",
                        f.file_name().unwrap_or_default().to_string_lossy()
                    );
                }
                println!("    ... and {} more files", files.len() - 2);
            }
        }

        println!("\nNo files were modified (dry-run mode)");
        return Ok(());
    }

    // Ensure output directory exists
    ensure_dir(&args.output)?;

    // Organize files
    println!("\nOrganizing files...");
    let result = organizer.organize_files(&file_paths, &args.output)?;

    // Print results
    println!("\n=== Rename Complete ===");
    println!("  Organized: {} files", result.success_count);
    println!("  Skipped:   {} files", result.skip_count);
    println!("  Failed:    {} files", result.fail_count);

    if !result.failed.is_empty() {
        println!("\nFailed files:");
        for (path, error) in result.failed.iter().take(10) {
            println!(
                "  {} - {}",
                path.file_name().unwrap_or_default().to_string_lossy(),
                error
            );
        }
        if result.failed.len() > 10 {
            println!("  ... and {} more", result.failed.len() - 10);
        }
    }

    // Write CSV report if requested
    if let Some(csv_path) = &args.report_csv {
        write_organize_csv_report(&result, csv_path)?;
        println!("\nCSV report written to: {:?}", csv_path);
    }

    Ok(())
}

/// Run the convert command
pub fn convert(args: ConvertArgs) -> Result<()> {
    let _timer = ProcessingTimer::start("DICOM to NIfTI conversion");

    info!("Starting DICOM to NIfTI conversion");
    info!("  Input:  {:?}", args.input);
    info!("  Output: {:?}", args.output);

    // Validate input directory
    if !args.input.exists() {
        anyhow::bail!("Input directory does not exist: {:?}", args.input);
    }

    // Check dcm2niix availability
    let converter = NiftiConverter::new();
    if !converter.is_available() {
        anyhow::bail!(
            "dcm2niix not found in PATH. Please install dcm2niix and ensure it's accessible."
        );
    }

    match converter.version() {
        Ok(version) => println!("Using dcm2niix: {}", version),
        Err(_) => println!("Using dcm2niix (version unknown)"),
    }

    // Create output directory
    ensure_dir(&args.output)?;

    // Create and run ConvertManager
    let manager = ConvertManager::new();

    println!("\nProcessing DICOM directory...");
    let result = manager.process_directory(&args.input, &args.output)?;

    // Print results
    println!("\n=== Conversion Complete ===");
    println!("Study folder: {}", result.study_folder);
    if let Some(pid) = &result.patient_id {
        println!("Patient ID:   {}", pid);
    }
    if let Some(date) = &result.study_date {
        println!("Study Date:   {}", date);
    }
    println!(
        "\nProcessed {} files in {} series",
        result.total_files, result.total_series
    );
    println!("  Successful: {}", result.successful);
    println!("  Failed:     {}", result.failed);

    if !result.series_results.is_empty() {
        println!("\nSeries results:");
        for series in &result.series_results {
            let status = if series.success { "OK" } else { "FAILED" };
            println!(
                "  [{}] {} ({} files)",
                status, series.series_name, series.file_count
            );
            if let Some(path) = &series.output_path {
                println!("      -> {:?}", path);
            }
            if let Some(error) = &series.error {
                println!("      Error: {}", error);
            }
        }
    }

    // Step 4: Post-processing
    if !args.skip_postprocess {
        println!("\nRunning post-processing...");

        // NIfTI post-processing
        let nifti_manager = NiftiPostProcessManager::new();
        if let Err(e) = nifti_manager.post_process(&args.output) {
            warn!("NIfTI post-processing warning: {}", e);
        }

        // DICOM post-processing (on input directory which contains organized DICOMs)
        let dicom_manager = DicomPostProcessManager::new();
        if let Err(e) = dicom_manager.post_process(&args.input) {
            warn!("DICOM post-processing warning: {}", e);
        }

        println!("Post-processing complete");
    }

    Ok(())
}

/// Run the pipeline command
///
/// Processes multiple studies sequentially, with parallel series conversion within each study.
pub fn pipeline(args: PipelineArgs) -> Result<()> {
    use rayon::prelude::*;

    let _timer = ProcessingTimer::start("Full pipeline");

    info!("Starting full pipeline");
    info!("  Input:  {:?}", args.input);
    info!("  Output: {:?}", args.output);

    // Validate input directory
    if !args.input.exists() {
        anyhow::bail!("Input directory does not exist: {:?}", args.input);
    }

    // Determine intermediate directory
    let intermediate_dir = args
        .intermediate
        .clone()
        .unwrap_or_else(|| args.output.join(".dicom_intermediate"));

    println!("=== Pipeline Configuration ===");
    println!("  Input:        {:?}", args.input);
    println!("  Intermediate: {:?}", intermediate_dir);
    println!("  Output:       {:?}", args.output);
    println!("  Parallel:     {} workers per study", args.parallel);
    println!();

    // Configure rayon thread pool for parallel series processing
    rayon::ThreadPoolBuilder::new()
        .num_threads(args.parallel.clamp(1, 16))
        .build_global()
        .ok();

    // Step 1: Organize DICOM files (groups by study/series)
    println!("Step 1: Organizing DICOM files...");
    let rename_args = RenameArgs {
        input: args.input.clone(),
        output: intermediate_dir.clone(),
        overwrite: args.overwrite,
        r#move: false, // Always copy in pipeline to preserve originals
        dry_run: false,
        report_csv: None,
    };
    rename(rename_args).context("Failed to organize DICOM files")?;

    // Step 2: Discover studies in intermediate directory
    println!("\nStep 2: Discovering studies...");
    let studies = discover_studies(&intermediate_dir)?;

    if studies.is_empty() {
        println!("No studies found in intermediate directory");
        return Ok(());
    }

    println!("Found {} study(ies) to process", studies.len());

    // Step 3: Process each study sequentially, series in parallel within each study
    let mut total_success = 0usize;
    let mut total_failed = 0usize;

    for (study_idx, (study_name, study_path)) in studies.iter().enumerate() {
        println!(
            "\n=== Processing Study {}/{}: {} ===",
            study_idx + 1,
            studies.len(),
            study_name
        );

        // Discover series within this study
        let series = discover_series(study_path)?;

        if series.is_empty() {
            println!("  No series found in study");
            continue;
        }

        println!("  Found {} series to convert", series.len());

        // Create output directory for this study
        let study_output_dir = args.output.join(study_name);
        ensure_dir(&study_output_dir)?;

        // Process series in parallel within this study
        // Output NIfTI directly to study folder: output/{study}/{series}.nii.gz
        let converter = NiftiConverter::new();

        let results: Vec<_> = series
            .par_iter()
            .map(|(series_name, series_path)| {
                // Convert series to NIfTI - output directly to study folder
                // Input:  intermediate/{study}/{series}/*.dcm
                // Output: output/{study}/{series}.nii.gz
                match converter.convert_directory(series_path, &study_output_dir, series_name) {
                    Ok(nifti_path) => {
                        info!("  [OK] {} -> {:?}", series_name, nifti_path);
                        (series_name.clone(), Ok(nifti_path))
                    }
                    Err(e) => {
                        warn!("  [FAILED] {}: {}", series_name, e);
                        (series_name.clone(), Err(e))
                    }
                }
            })
            .collect();

        // Count results for this study
        let study_success = results.iter().filter(|(_, r)| r.is_ok()).count();
        let study_failed = results.iter().filter(|(_, r)| r.is_err()).count();

        // Post-processing for this study
        if !args.skip_postprocess {
            info!("  Running post-processing for study...");

            // NIfTI post-processing on the study output directory
            let nifti_manager = NiftiPostProcessManager::new();
            if let Err(e) = nifti_manager.post_process(&study_output_dir) {
                warn!("  NIfTI post-processing warning: {}", e);
            }

            // DICOM post-processing on the intermediate study directory
            let dicom_manager = DicomPostProcessManager::new();
            if let Err(e) = dicom_manager.post_process(study_path) {
                warn!("  DICOM post-processing warning: {}", e);
            }
        }

        println!(
            "  Study complete: {} success, {} failed",
            study_success, study_failed
        );

        total_success += study_success;
        total_failed += study_failed;
    }

    // Step 4: Cleanup intermediate directory (if --delete-intermediate)
    if args.delete_intermediate {
        println!("\nStep 4: Cleaning up intermediate files...");
        match remove_dir_if_exists(&intermediate_dir) {
            Ok(true) => println!("  Removed intermediate directory"),
            Ok(false) => println!("  Intermediate directory already removed"),
            Err(e) => warn!("  Failed to remove intermediate directory: {}", e),
        }
    } else {
        println!(
            "\nStep 4: Keeping intermediate files at {:?}",
            intermediate_dir
        );
    }

    println!("\n=== Pipeline Complete ===");
    println!("Total: {} success, {} failed", total_success, total_failed);
    println!("Output files are in: {:?}", args.output);

    Ok(())
}

/// Discover studies in a directory (first-level subdirectories)
fn discover_studies(dir: &std::path::Path) -> Result<Vec<(String, std::path::PathBuf)>> {
    let mut studies = Vec::new();

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();
            studies.push((name, path));
        }
    }

    // Sort by name for consistent ordering
    studies.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(studies)
}

/// Discover series within a study directory (subdirectories containing files)
///
/// After rename, series directories contain DICOM files (may or may not have .dcm extension).
/// We consider any non-empty subdirectory as a potential series.
fn discover_series(study_dir: &std::path::Path) -> Result<Vec<(String, std::path::PathBuf)>> {
    let mut series = Vec::new();

    for entry in std::fs::read_dir(study_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // Check if this directory contains any files (DICOM files may not have .dcm extension)
            let has_files = std::fs::read_dir(&path)?
                .filter_map(|e| e.ok())
                .any(|e| e.path().is_file());

            if has_files {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                series.push((name, path));
            }
        }
    }

    // Sort by name for consistent ordering
    series.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(series)
}

/// Run the info command
pub fn info(args: InfoArgs) -> Result<()> {
    info!("Showing info for: {:?}", args.path);

    if !args.path.exists() {
        anyhow::bail!("Path does not exist: {:?}", args.path);
    }

    if args.path.is_file() {
        // Read DICOM file and show metadata
        match crate::DicomReader::read_metadata(&args.path) {
            Ok(metadata) => {
                if args.json {
                    // JSON output format
                    let mut json_obj = serde_json::json!({
                        "path": args.path.to_string_lossy(),
                        "patient_id": metadata.patient_id,
                        "study_date": metadata.study_date,
                        "modality": metadata.modality,
                        "series_description": metadata.series_description,
                    });

                    if args.detailed {
                        let obj = json_obj.as_object_mut().unwrap();
                        obj.insert(
                            "repetition_time".to_string(),
                            serde_json::json!(metadata.repetition_time),
                        );
                        obj.insert(
                            "echo_time".to_string(),
                            serde_json::json!(metadata.echo_time),
                        );
                        obj.insert("b_value".to_string(), serde_json::json!(metadata.b_value));
                        obj.insert(
                            "orientation".to_string(),
                            serde_json::json!(format!("{:?}", metadata.get_orientation())),
                        );
                        obj.insert(
                            "contrast".to_string(),
                            serde_json::json!(format!("{:?}", metadata.get_contrast())),
                        );
                    }

                    println!("{}", serde_json::to_string_pretty(&json_obj)?);
                } else {
                    // Text output format
                    println!("\n=== DICOM Metadata ===");
                    println!(
                        "Patient ID:   {}",
                        metadata.patient_id.as_deref().unwrap_or("N/A")
                    );
                    println!(
                        "Study Date:   {}",
                        metadata.study_date.as_deref().unwrap_or("N/A")
                    );
                    println!(
                        "Modality:     {}",
                        metadata.modality.as_deref().unwrap_or("N/A")
                    );
                    println!(
                        "Series:       {}",
                        metadata.series_description.as_deref().unwrap_or("N/A")
                    );

                    if args.detailed {
                        println!("\n--- Detailed ---");
                        println!("TR:           {:?}", metadata.repetition_time);
                        println!("TE:           {:?}", metadata.echo_time);
                        println!("b-value:      {:?}", metadata.b_value);
                        println!("Orientation:  {:?}", metadata.get_orientation());
                        println!("Contrast:     {:?}", metadata.get_contrast());
                    }
                }
            }
            Err(e) => {
                if args.json {
                    let error_json = serde_json::json!({
                        "error": format!("Error reading DICOM file: {}", e),
                        "path": args.path.to_string_lossy(),
                    });
                    println!("{}", serde_json::to_string_pretty(&error_json)?);
                } else {
                    println!("Error reading DICOM file: {}", e);
                }
            }
        }
    } else {
        // Directory info
        let dicom_files = collect_dicom_files(&args.path, true)?;

        // Group by parent directory
        let mut by_parent: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for file in &dicom_files {
            let parent = file
                .parent_name
                .clone()
                .unwrap_or_else(|| "root".to_string());
            *by_parent.entry(parent).or_insert(0) += 1;
        }

        if args.json {
            // JSON output format for directory
            let series_info: Vec<_> = by_parent
                .iter()
                .map(|(folder, count)| {
                    serde_json::json!({
                        "folder": folder,
                        "file_count": count,
                    })
                })
                .collect();

            let json_obj = serde_json::json!({
                "path": args.path.to_string_lossy(),
                "total_files": dicom_files.len(),
                "series": series_info,
            });

            println!("{}", serde_json::to_string_pretty(&json_obj)?);
        } else {
            // Text output format for directory
            println!("\n=== Directory Info ===");
            println!("Total DICOM files: {}", dicom_files.len());

            if !dicom_files.is_empty() {
                println!("\nFiles by series folder:");
                let mut entries: Vec<_> = by_parent.into_iter().collect();
                entries.sort_by(|a, b| b.1.cmp(&a.1));
                for (folder, count) in entries.iter().take(20) {
                    println!("  {} ({} files)", folder, count);
                }
                if entries.len() > 20 {
                    println!("  ... and {} more folders", entries.len() - 20);
                }
            }
        }
    }

    Ok(())
}

/// Run the list command
pub fn list(args: ListArgs) -> Result<()> {
    println!("\n=== Supported Series Types ===\n");

    if args.all || args.modality.as_deref() == Some("MR") {
        println!("General MR Series:");
        for series in MRSeriesRenameEnum::to_list() {
            println!("  - {}", series);
        }

        println!("\nT1 Weighted Series:");
        for series in T1SeriesRenameEnum::to_list() {
            println!("  - {}", series);
        }

        println!("\nT2 Weighted Series:");
        for series in T2SeriesRenameEnum::to_list() {
            println!("  - {}", series);
        }
    }

    println!("\n=== Modalities ===\n");
    for modality in ModalityEnum::to_list() {
        println!("  - {}", modality);
    }

    Ok(())
}

// ============================================================================
// Download Feature Commands
// ============================================================================

#[cfg(feature = "download")]
pub fn download(args: DownloadArgs) -> Result<()> {
    use dicom_download::{
        parse_input_file, AnalysisConfig, OrthancClient, DEFAULT_ANALYZE_URL, DEFAULT_MODALITY,
        DEFAULT_TARGET, DEFAULT_URL,
    };
    use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
    use std::time::Duration;
    use tokio::runtime::Runtime;

    let _timer = ProcessingTimer::start("DICOM download");

    info!("Starting DICOM download");
    info!("  Output: {:?}", args.output);

    // Collect accession numbers
    let mut accessions: Vec<String> = args.accession.clone();

    // Parse input file if provided
    if let Some(input_file) = &args.input_file {
        let file_accessions = parse_input_file(input_file)?;
        accessions.extend(file_accessions);
    }

    if accessions.is_empty() {
        anyhow::bail!("No accession numbers provided. Use --accession or --input-file");
    }

    println!("Processing {} accession(s)...", accessions.len());

    // Get configuration values with defaults
    let url = args.url.clone().unwrap_or_else(|| DEFAULT_URL.to_string());
    let analyze_url = args
        .analyze_url
        .clone()
        .unwrap_or_else(|| DEFAULT_ANALYZE_URL.to_string());
    let target_aet = args
        .target_aet
        .clone()
        .unwrap_or_else(|| DEFAULT_TARGET.to_string());
    let modality = args
        .modality
        .clone()
        .unwrap_or_else(|| DEFAULT_MODALITY.to_string());

    // Create async runtime
    let rt = Runtime::new().context("Failed to create async runtime")?;

    rt.block_on(async {
        // Create Orthanc client
        let client = Arc::new(OrthancClient::new(
            &url,
            &analyze_url,
            &target_aet,
            args.username.clone(),
            args.password.clone(),
        )?);

        // Create analysis config
        let config = Arc::new(AnalysisConfig::default());

        // Create progress display
        let mp = Arc::new(MultiProgress::new());

        // Process each accession
        let mut success_count = 0;
        let mut failed_count = 0;

        for accession in &accessions {
            let pb = mp.add(ProgressBar::new_spinner());
            pb.set_style(
                ProgressStyle::default_spinner()
                    .template("{spinner:.green} [{prefix}] {msg}")
                    .unwrap(),
            );
            pb.set_prefix(accession.clone());
            pb.enable_steady_tick(Duration::from_millis(100));
            pb.set_message("Querying study...");

            // Find study by accession
            match client.find_study_by_accession(accession, &modality).await {
                Ok(study_uid) => {
                    pb.set_message(format!(
                        "Found study: {}",
                        &study_uid[..8.min(study_uid.len())]
                    ));

                    // Get remote series
                    match client.get_remote_series(&modality, &study_uid).await {
                        Ok(series_list) => {
                            pb.set_message(format!("Found {} series", series_list.len()));

                            // Get local series to skip already downloaded
                            let local_uids = client
                                .get_local_series(&study_uid)
                                .await
                                .unwrap_or_default();

                            let mut downloaded = 0;
                            for series_json in &series_list {
                                let (series_uid, desc) = client.extract_series_info(series_json);
                                if local_uids.contains(&series_uid) {
                                    continue;
                                }

                                // Check if we should download based on analysis config
                                let should_dl = config.download_all
                                    || config.direct_download_keywords.contains(&desc);

                                if should_dl || config.series_whitelist.contains(&desc) {
                                    pb.set_message(format!("Downloading {}...", desc));

                                    // Issue C-MOVE
                                    let move_payload = serde_json::json!({
                                        "SeriesInstanceUID": series_uid,
                                        "StudyInstanceUID": study_uid,
                                    });

                                    match client
                                        .c_move(&modality, "Series", move_payload, true)
                                        .await
                                    {
                                        Ok(Some(job_id)) => {
                                            if let Err(e) = client.wait_for_job(&job_id, &pb).await
                                            {
                                                pb.set_message(format!("Job failed: {}", e));
                                            } else {
                                                downloaded += 1;
                                            }
                                        }
                                        Ok(None) => {
                                            // Synchronous move completed
                                            downloaded += 1;
                                        }
                                        Err(e) => {
                                            pb.set_message(format!("C-MOVE failed: {}", e));
                                        }
                                    }
                                }
                            }

                            pb.finish_with_message(format!("Downloaded {} series", downloaded));
                            success_count += 1;
                        }
                        Err(e) => {
                            pb.finish_with_message(format!("Failed to get series: {}", e));
                            failed_count += 1;
                        }
                    }
                }
                Err(e) => {
                    pb.finish_with_message(format!("Study not found: {}", e));
                    failed_count += 1;
                }
            }
        }

        println!("\n=== Download Summary ===");
        println!("Total:     {}", accessions.len());
        println!("Success:   {}", success_count);
        println!("Failed:    {}", failed_count);

        Ok(())
    })
}

#[cfg(feature = "download")]
pub fn check(args: CheckArgs) -> Result<()> {
    use dicom_download::{run_check, write_check_csv_report, write_check_json_report};
    use tokio::runtime::Runtime;

    let _timer = ProcessingTimer::start("DICOM check");

    info!("Starting DICOM structure check");
    info!("  Input: {:?}", args.input);

    if !args.input.exists() {
        anyhow::bail!("Input directory does not exist: {:?}", args.input);
    }

    // Create async runtime
    let rt = Runtime::new().context("Failed to create async runtime")?;

    rt.block_on(async {
        // Run the check
        let report = run_check(&args.input, args.dry_run).await?;

        // Print summary
        println!("\n=== Check Summary ===");
        println!("Total studies:       {}", report.summary.total_studies);
        println!(
            "Series checked:      {}",
            report.summary.total_series_checked
        );
        println!(
            "Files checked:       {}",
            report.summary.total_files_checked
        );
        println!("DWI fixes:           {}", report.summary.dwi_fixes);
        println!(
            "ADC duplicates:      {}",
            report.summary.adc_duplicates_removed
        );
        println!("Total moves:         {}", report.summary.total_moves);
        println!("Total deletes:       {}", report.summary.total_deletes);

        if args.dry_run {
            println!("\n(Dry run mode - no files were modified)");
        }

        // Write reports if requested
        if let Some(csv_path) = &args.report_csv {
            write_check_csv_report(&report, csv_path)?;
        }

        if let Some(json_path) = &args.report_json {
            write_check_json_report(&report, json_path)?;
        }

        Ok(())
    })
}

/// Write organize result to CSV file
fn write_organize_csv_report(result: &OrganizeResult, path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();

    // Create parent directory if it doesn't exist
    if let Some(parent) = path.parent() {
        ensure_dir(parent)?;
    }

    let file =
        File::create(path).with_context(|| format!("Failed to create CSV file: {:?}", path))?;
    let mut writer = BufWriter::new(file);

    // Write header
    writeln!(writer, "Status,Source,Destination,SeriesName,Reason")?;

    // Write entries
    for entry in &result.entries {
        let source = escape_csv_field(&entry.source.to_string_lossy());
        let dest = entry
            .destination
            .as_ref()
            .map(|p| escape_csv_field(&p.to_string_lossy()))
            .unwrap_or_default();
        let series = entry
            .series_name
            .as_ref()
            .map(|s| escape_csv_field(s))
            .unwrap_or_default();
        let reason = entry
            .reason
            .as_ref()
            .map(|s| escape_csv_field(s))
            .unwrap_or_default();

        writeln!(
            writer,
            "{},{},{},{},{}",
            entry.status, source, dest, series, reason
        )?;
    }

    writer.flush()?;
    Ok(())
}

/// Escape a field for CSV (handle commas, quotes, newlines)
fn escape_csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_command() {
        let args = ListArgs {
            modality: None,
            all: true,
        };
        assert!(list(args).is_ok());
    }

    #[test]
    fn test_escape_csv_field() {
        assert_eq!(escape_csv_field("simple"), "simple");
        assert_eq!(escape_csv_field("has,comma"), "\"has,comma\"");
        assert_eq!(escape_csv_field("has\"quote"), "\"has\"\"quote\"");
        assert_eq!(escape_csv_field("has\nnewline"), "\"has\nnewline\"");
    }
}
