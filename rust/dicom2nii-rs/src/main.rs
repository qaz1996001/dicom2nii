//! DICOM to NIfTI Converter CLI
//!
//! Command-line interface for the dicom2nii library.

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use dicom2nii::cli::{Cli, Commands};

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive("dicom2nii=info".parse()?))
        .init();

    // Parse CLI arguments
    let cli = Cli::parse();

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
