//! Post-processing module for DICOM and NIfTI files
//!
//! This module provides strategies for cleaning up and normalizing
//! files after conversion from DICOM to NIfTI format.
//!
//! # Modules
//!
//! - `traits`: Core traits for postprocess strategies
//! - `nifti`: NIfTI file post-processing (cleanup, rename, header correction)
//! - `dicom`: DICOM file post-processing (metadata normalization)
//!
//! # Example
//!
//! ```ignore
//! use dicom2nii::postprocess::{NiftiPostProcessManager, DicomPostProcessManager};
//! use std::path::Path;
//!
//! let nifti_manager = NiftiPostProcessManager::new();
//! nifti_manager.post_process(Path::new("/path/to/nifti/study"))?;
//!
//! let dicom_manager = DicomPostProcessManager::new();
//! dicom_manager.post_process(Path::new("/path/to/dicom/study"))?;
//! ```

pub mod dicom;
pub mod nifti;
pub mod traits;

pub use dicom::DicomPostProcessManager;
pub use nifti::NiftiPostProcessManager;
pub use traits::{DicomPostprocessStrategy, NiftiPostprocessStrategy};
