//! Command implementations
//!
//! This module implements the actual logic for each CLI command.

use crate::cli::args::*;
use crate::config::{EnumExt, MRSeriesRenameEnum, ModalityEnum, T1SeriesRenameEnum, T2SeriesRenameEnum};
use crate::utils::ProcessingTimer;

use anyhow::Result;
use tracing::info;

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

    if args.dry_run {
        println!("Dry run mode - no files will be modified");
        println!("  Would process: {:?} -> {:?}", args.input, args.output);
        return Ok(());
    }

    // TODO: Implement actual rename logic
    println!("Rename command structure ready.");
    println!("Actual rename requires strategy implementations.");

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

    // TODO: Implement actual conversion logic
    println!("Convert command structure ready.");
    println!("Actual conversion requires dcm2niix integration.");

    Ok(())
}

/// Run the pipeline command
pub fn pipeline(args: PipelineArgs) -> Result<()> {
    let _timer = ProcessingTimer::start("Full pipeline");

    info!("Starting full pipeline");
    info!("  Input:  {:?}", args.input);
    info!("  Output: {:?}", args.output);

    // Validate input directory
    if !args.input.exists() {
        anyhow::bail!("Input directory does not exist: {:?}", args.input);
    }

    // TODO: Implement actual pipeline logic
    println!("Pipeline command structure ready.");
    println!("Actual pipeline requires full implementation.");

    Ok(())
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
                println!("\n=== DICOM Metadata ===");
                println!("Patient ID:   {}", metadata.patient_id.as_deref().unwrap_or("N/A"));
                println!("Study Date:   {}", metadata.study_date.as_deref().unwrap_or("N/A"));
                println!("Modality:     {}", metadata.modality.as_deref().unwrap_or("N/A"));
                println!("Series:       {}", metadata.series_description.as_deref().unwrap_or("N/A"));

                if args.detailed {
                    println!("\n--- Detailed ---");
                    println!("TR:           {:?}", metadata.repetition_time);
                    println!("TE:           {:?}", metadata.echo_time);
                    println!("b-value:      {:?}", metadata.b_value);
                    println!("Orientation:  {:?}", metadata.get_orientation());
                    println!("Contrast:     {:?}", metadata.get_contrast());
                }
            }
            Err(e) => {
                println!("Error reading DICOM file: {}", e);
            }
        }
    } else {
        println!("Directory info not yet implemented");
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
}
