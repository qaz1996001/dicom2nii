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

    /// Copy files instead of moving them
    #[arg(long)]
    pub copy: bool,

    /// Run in dry-run mode (no actual file operations)
    #[arg(long)]
    pub dry_run: bool,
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
    /// Input directory containing raw DICOM files
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory for final NIfTI files
    #[arg(short, long)]
    pub output: PathBuf,

    /// Intermediate directory for organized DICOM files
    #[arg(long)]
    pub intermediate: Option<PathBuf>,

    /// Keep intermediate DICOM files after conversion
    #[arg(long)]
    pub keep_intermediate: bool,

    /// Overwrite existing output files
    #[arg(long)]
    pub overwrite: bool,
}

/// Arguments for the info command
#[derive(Parser, Debug)]
pub struct InfoArgs {
    /// Path to DICOM file or directory
    #[arg(short, long)]
    pub path: PathBuf,

    /// Show detailed metadata
    #[arg(long)]
    pub detailed: bool,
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

impl Cli {
    /// Get the effective number of workers
    pub fn effective_workers(&self) -> usize {
        self.workers.unwrap_or(4).min(16).max(1)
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
