//! NIfTI module
//!
//! NIfTI file conversion using dcm2niix.

mod converter;

pub use converter::{ConvertOptions, NiftiConverter};
