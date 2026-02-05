//! DICOM to NIfTI Converter Library
//!
//! High-performance DICOM to NIfTI converter with intelligent series recognition
//! and multi-language bindings (Python, Node.js).

pub mod cli;
pub mod config;
pub mod dicom;
pub mod manager;
pub mod nifti;
pub mod postprocess;
pub mod strategies;
pub mod utils;

// Python bindings (feature-gated)
#[cfg(feature = "python")]
pub mod python;

// Node.js bindings (feature-gated)
#[cfg(feature = "node")]
pub mod node;

// Re-export commonly used types
pub use config::{
    ContrastEnum, ImageOrientationEnum, MRSeriesRenameEnum, ModalityEnum, T1SeriesRenameEnum,
    T2SeriesRenameEnum,
};
pub use dicom::{DicomMetadata, DicomReader};
pub use manager::{ConvertManager, SeriesOrganizer};
pub use nifti::NiftiConverter;
pub use postprocess::{DicomPostProcessManager, NiftiPostProcessManager};
pub use strategies::{ProcessingStrategy, StrategyRegistry};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Library name
pub const NAME: &str = env!("CARGO_PKG_NAME");
