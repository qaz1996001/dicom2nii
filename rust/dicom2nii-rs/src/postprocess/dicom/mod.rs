//! DICOM post-processing module
//!
//! This module provides strategies for normalizing DICOM metadata
//! after series organization and before NIfTI conversion.
//!
//! # Strategies
//!
//! - `MrDicomPostprocessStrategy`: Normalizes Age/Time tag formats
//! - `AdcDicomPostprocessStrategy`: Copies spatial headers from DWI1000 to ADC
//!
//! # Manager
//!
//! `DicomPostProcessManager` orchestrates all strategies.

mod adc_header;
mod age_time_fix;

pub use adc_header::AdcDicomPostprocessStrategy;
pub use age_time_fix::MrDicomPostprocessStrategy;

use super::traits::DicomPostprocessStrategy;
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, info};

/// Manager for DICOM post-processing operations
///
/// Orchestrates multiple post-processing strategies.
pub struct DicomPostProcessManager {
    strategies: Vec<Arc<dyn DicomPostprocessStrategy>>,
}

impl DicomPostProcessManager {
    /// Create a new manager with default strategies
    ///
    /// Strategy order:
    /// 1. MrDicomPostprocessStrategy - normalizes Age/Time tags
    /// 2. AdcDicomPostprocessStrategy - copies spatial headers
    pub fn new() -> Self {
        Self {
            strategies: vec![
                Arc::new(MrDicomPostprocessStrategy::new()),
                Arc::new(AdcDicomPostprocessStrategy::new()),
            ],
        }
    }

    /// Get the number of registered strategies
    pub fn strategies(&self) -> &[Arc<dyn DicomPostprocessStrategy>] {
        &self.strategies
    }

    /// Run all post-processing on a study directory
    ///
    /// # Arguments
    /// * `study_path` - Path to the study's DICOM output directory
    ///
    /// # Returns
    /// * `Ok(())` if all processing completed successfully
    /// * `Err` if any strategy fails
    pub fn post_process(&self, study_path: &Path) -> Result<()> {
        info!("Starting DICOM post-processing for: {:?}", study_path);

        for strategy in &self.strategies {
            debug!("Running DICOM strategy: {}", strategy.name());
            strategy.process(study_path)?;
        }

        info!("DICOM post-processing completed for: {:?}", study_path);
        Ok(())
    }
}

impl Default for DicomPostProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Series names to exclude from Age/Time processing
///
/// These series either don't need processing or would be corrupted by it.
pub const EXCLUDE_DICOM_SERIES: &[&str] = &[
    "RESTING",
    "RESTING2000",
    "CVR",
    "CVR1000",
    "CVR2000",
    "CVR2000_EAR",
    "CVR2000_EYE",
    "eADC",
    "eSWAN",
    "DTI32D",
    "DTI64D",
    "MRAVR_NECK",
    "MRAVR_BRAIN",
    "DSC",
    "rCBV",
    "rCBF",
    "MTT",
    "ASLSEQ",
    "ASLSEQATT",
    "ASLSEQATT_COLOR",
    "ASLSEQCBF",
    "ASLSEQCBF_COLOR",
    "ASLSEQPW",
    "ASLPROD",
    "ASLPRODCBF",
    "ASLPRODCBF_COLOR",
];

/// Check if a series name should be excluded from processing
pub fn is_excluded_series(series_name: &str) -> bool {
    EXCLUDE_DICOM_SERIES.contains(&series_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dicom_manager_creation() {
        let manager = DicomPostProcessManager::new();
        assert_eq!(manager.strategies.len(), 2);
    }

    #[test]
    fn test_is_excluded_series() {
        assert!(is_excluded_series("RESTING"));
        assert!(is_excluded_series("eADC"));
        assert!(is_excluded_series("DSC"));
        assert!(!is_excluded_series("T1_BRAVO"));
        assert!(!is_excluded_series("DWI0"));
    }
}
