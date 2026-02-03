//! DICOM to NIfTI Converter CLI
//!
//! Command-line interface for the dicom2nii library.

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use dicom2nii::cli::{Cli, Commands};

fn main() -> Result<()> {
    // Parse CLI arguments first to get verbose/quiet flags
    let cli = Cli::parse();

    // Determine log level based on flags
    // -v/--verbose: info level (shows per-file details)
    // -q/--quiet: error level only
    // default: warn level (only summary, no per-file logs)
    let log_level = if cli.quiet {
        "error"
    } else if cli.verbose {
        "info"
    } else {
        "warn"
    };

    // Initialize logging with appropriate level
    let filter = EnvFilter::from_default_env()
        .add_directive(format!("dicom2nii={}", log_level).parse()?);

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .init();

    // Set thread count if specified
    if let Some(workers) = cli.workers {
        rayon::ThreadPoolBuilder::new()
            .num_threads(workers)
            .build_global()
            .ok();
    }

    // Execute command
    match cli.command {
        Commands::Rename(args) => dicom2nii::cli::commands::rename(args),
        Commands::Convert(args) => dicom2nii::cli::commands::convert(args),
        Commands::Pipeline(args) => dicom2nii::cli::commands::pipeline(args),
        Commands::Info(args) => dicom2nii::cli::commands::info(args),
        Commands::List(args) => dicom2nii::cli::commands::list(args),
        #[cfg(feature = "download")]
        Commands::Download(args) => dicom2nii::cli::commands::download(*args),
        #[cfg(feature = "download")]
        Commands::Check(args) => dicom2nii::cli::commands::check(*args),
    }
}
