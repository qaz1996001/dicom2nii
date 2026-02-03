//! DICOM module
//!
//! DICOM file reading and metadata extraction.

mod metadata;
mod reader;

pub use metadata::DicomMetadata;
pub use reader::DicomReader;
