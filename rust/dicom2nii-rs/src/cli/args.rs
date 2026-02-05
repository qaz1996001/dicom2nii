//! Command-line argument definitions
//!
//! This module defines all CLI arguments and subcommands using clap.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// DICOM to NIfTI converter - High-performance medical image conversion tool
#[derive(Parser, Debug)]
#[command(name = "dicom2nii")]
#[command(author = "Brain Parcellation Team")]
#[command(version)]
#[command(about = "High-performance DICOM to NIfTI converter", long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Subcommand to execute
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose output (debug logging)
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Number of worker threads
    #[arg(short, long, global = true)]
    pub workers: Option<usize>,

    /// Disable progress bar
    #[arg(long, global = true)]
    pub no_progress: bool,
}

/// Available subcommands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Rename and organize DICOM files by series type
    Rename(RenameArgs),

    /// Convert DICOM files to NIfTI format
    Convert(ConvertArgs),

    /// Run the full pipeline: rename + convert + postprocess
    Pipeline(PipelineArgs),

    /// Show information about a DICOM file or directory
    Info(InfoArgs),

    /// List supported series types
    List(ListArgs),

    /// Download DICOM files from Orthanc PACS server
    #[cfg(feature = "download")]
    Download(Box<DownloadArgs>),

    /// Check and fix DWI/ADC file organization issues
    #[cfg(feature = "download")]
    Check(Box<CheckArgs>),
}

/// Arguments for the rename command
#[derive(Parser, Debug)]
pub struct RenameArgs {
    /// Input directory containing raw DICOM files
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory for organized DICOM files
    #[arg(short, long)]
    pub output: PathBuf,

    /// Overwrite existing output files
    #[arg(long)]
    pub overwrite: bool,

    /// Move files instead of copying (default is copy)
    #[arg(long, short = 'm')]
    pub r#move: bool,

    /// Run in dry-run mode (no actual file operations)
    #[arg(long)]
    pub dry_run: bool,

    /// CSV report output path (includes organized/skipped/failed file details)
    #[arg(long)]
    pub report_csv: Option<PathBuf>,
}

/// Arguments for the convert command
#[derive(Parser, Debug)]
pub struct ConvertArgs {
    /// Input directory containing organized DICOM files
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory for NIfTI files
    #[arg(short, long)]
    pub output: PathBuf,

    /// Skip post-processing step
    #[arg(long)]
    pub skip_postprocess: bool,

    /// Overwrite existing output files
    #[arg(long)]
    pub overwrite: bool,

    /// Keep intermediate JSON files from dcm2niix
    #[arg(long)]
    pub keep_json: bool,
}

/// Arguments for the pipeline command
#[derive(Parser, Debug)]
pub struct PipelineArgs {
    /// Input directory containing raw DICOM files (can contain multiple studies)
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory for final NIfTI files
    #[arg(short, long)]
    pub output: PathBuf,

    /// Intermediate directory for organized DICOM files
    #[arg(long)]
    pub intermediate: Option<PathBuf>,

    /// Delete intermediate DICOM files after conversion (default: keep)
    #[arg(long)]
    pub delete_intermediate: bool,

    /// Skip post-processing step
    #[arg(long)]
    pub skip_postprocess: bool,

    /// Overwrite existing output files
    #[arg(long)]
    pub overwrite: bool,

    /// Number of parallel workers for series conversion within each study
    #[arg(long, default_value = "4")]
    pub parallel: usize,
}

/// Arguments for the info command
#[derive(Parser, Debug)]
pub struct InfoArgs {
    /// Path to DICOM file or directory
    #[arg(short, long, visible_alias = "file")]
    pub path: PathBuf,

    /// Show detailed metadata
    #[arg(long)]
    pub detailed: bool,

    /// Output in JSON format
    #[arg(long)]
    pub json: bool,
}

/// Arguments for the list command
#[derive(Parser, Debug)]
pub struct ListArgs {
    /// Filter by modality (CT, MR)
    #[arg(long)]
    pub modality: Option<String>,

    /// Show all series types
    #[arg(long)]
    pub all: bool,
}

/// Arguments for the download command (requires download feature)
#[cfg(feature = "download")]
#[derive(Parser, Debug)]
pub struct DownloadArgs {
    /// Accession number(s) to download
    #[arg(short, long, action = clap::ArgAction::Append)]
    pub accession: Vec<String>,

    /// Input file containing accession numbers (one per line)
    #[arg(long)]
    pub input_file: Option<PathBuf>,

    /// Output directory for downloaded DICOM files
    #[arg(short, long)]
    pub output: PathBuf,

    /// Orthanc server URL (e.g., http://localhost:8042)
    #[arg(long)]
    pub url: Option<String>,

    /// Analysis API URL for series type detection
    #[arg(long)]
    pub analyze_url: Option<String>,

    /// Target AET for C-MOVE operations
    #[arg(long)]
    pub target_aet: Option<String>,

    /// PACS modality name configured in Orthanc
    #[arg(long)]
    pub modality: Option<String>,

    /// Orthanc username for authentication
    #[arg(long)]
    pub username: Option<String>,

    /// Orthanc password for authentication
    #[arg(long)]
    pub password: Option<String>,

    /// Configuration file path
    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Maximum concurrent downloads
    #[arg(long)]
    pub concurrency: Option<usize>,

    /// Path to dcm2niix executable
    #[arg(long)]
    pub dcm2niix_path: Option<String>,

    /// CSV report output path
    #[arg(long)]
    pub report_csv: Option<PathBuf>,

    /// JSON report output path
    #[arg(long)]
    pub report_json: Option<PathBuf>,

    /// Skip NIfTI conversion (download DICOM only)
    #[arg(long)]
    pub no_convert: bool,

    /// Keep DICOM files after conversion
    #[arg(long)]
    pub no_delete_dicom: bool,
}

/// Arguments for the check command (requires download feature)
#[cfg(feature = "download")]
#[derive(Parser, Debug)]
pub struct CheckArgs {
    /// Input directory to check for DWI/ADC issues
    #[arg(short, long)]
    pub input: PathBuf,

    /// Run in dry-run mode (preview changes without modifying files)
    #[arg(long)]
    pub dry_run: bool,

    /// CSV report output path
    #[arg(long)]
    pub report_csv: Option<PathBuf>,

    /// JSON report output path
    #[arg(long)]
    pub report_json: Option<PathBuf>,
}

impl Cli {
    /// Get the effective number of workers
    pub fn effective_workers(&self) -> usize {
        self.workers.unwrap_or(4).clamp(1, 16)
    }

    /// Check if progress bar should be shown
    pub fn show_progress(&self) -> bool {
        !self.quiet && !self.no_progress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parsing() {
        let cli = Cli::try_parse_from(["dicom2nii", "list", "--all"]).unwrap();
        assert!(matches!(cli.command, Commands::List(_)));
    }

    #[test]
    fn test_rename_args() {
        let cli = Cli::try_parse_from([
            "dicom2nii",
            "rename",
            "-i",
            "/input",
            "-o",
            "/output",
            "--dry-run",
        ])
        .unwrap();

        if let Commands::Rename(args) = cli.command {
            assert_eq!(args.input, PathBuf::from("/input"));
            assert_eq!(args.output, PathBuf::from("/output"));
            assert!(args.dry_run);
        } else {
            panic!("Expected Rename command");
        }
    }

    #[test]
    fn test_effective_workers_capping() {
        let cli = Cli::try_parse_from(["dicom2nii", "--workers", "100", "list", "--all"]).unwrap();
        assert_eq!(cli.effective_workers(), 16); // Capped at 16
    }
}
