//! Strategies module
//!
//! Processing strategies for different DICOM series types.

pub mod ct;
pub mod mr;
mod traits;

pub use traits::{ProcessingResult, ProcessingStrategy, StrategyRegistry};
