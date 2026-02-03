//! NIfTI module
//!
//! NIfTI file conversion using dcm2niix.

mod converter;
mod embedded;

pub use converter::{ConvertOptions, NiftiConverter};
pub use embedded::{
    cleanup_cached_binary, embedded_binary_size, extract_embedded_dcm2niix, get_cached_binary_path,
    has_embedded_binary, is_placeholder_binary,
};
