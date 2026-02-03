//! MRA (MR Angiography) series processing strategy
//!
//! This module implements the strategy for identifying MRA MRI series
//! including brain MRA, neck MRA, volume rendering, and MR venography.

use crate::config::{ImageOrientationEnum, MRSeriesRenameEnum};
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for MRA/TOF/ANGIO series description
    static ref MRA_PATTERN: Regex = Regex::new(r"(?i).*(MRA|TOF|ANGIO).*").unwrap();

    /// Pattern for MRV (venography) series
    static ref MRV_PATTERN: Regex = Regex::new(r"(?i).*(MRV|VENOUS|VEIN).*").unwrap();

    /// Pattern for brain MRA
    static ref BRAIN_PATTERN: Regex = Regex::new(r"(?i).*(BRAIN|CIRCLE|WILLIS).*").unwrap();

    /// Pattern for neck MRA
    static ref NECK_PATTERN: Regex = Regex::new(r"(?i).*(NECK|CAROTID).*").unwrap();

    /// Pattern for volume rendering (VR/3D)
    static ref VR_PATTERN: Regex = Regex::new(r"(?i).*(VR|3D).*").unwrap();
}

/// MRA series processing strategy
pub struct MraProcessingStrategy {
    pattern: Regex,
}

impl MraProcessingStrategy {
    /// Create a new MRA processing strategy
    pub fn new() -> Self {
        Self {
            pattern: MRA_PATTERN.clone(),
        }
    }

    /// Determine the MRA series name based on description and metadata
    fn get_mra_series_name(&self, metadata: &DicomMetadata) -> MRSeriesRenameEnum {
        let series_desc = metadata.series_description.as_deref().unwrap_or("");

        // Check for MRV (venography) first - higher specificity
        if MRV_PATTERN.is_match(series_desc) {
            // Check for SAG orientation
            if let Some(orientation) = metadata.get_orientation() {
                if matches!(
                    orientation,
                    ImageOrientationEnum::SAG | ImageOrientationEnum::SAGr
                ) {
                    return MRSeriesRenameEnum::MRV_SAG;
                }
            }
            return MRSeriesRenameEnum::MRV;
        }

        // Check for volume rendering (VR/3D)
        let is_vr = VR_PATTERN.is_match(series_desc);

        // Check for neck MRA
        if NECK_PATTERN.is_match(series_desc) {
            return if is_vr {
                MRSeriesRenameEnum::MRAVR_NECK
            } else {
                MRSeriesRenameEnum::MRA_NECK
            };
        }

        // Check for brain MRA (or default if no specific region)
        if BRAIN_PATTERN.is_match(series_desc) || !NECK_PATTERN.is_match(series_desc) {
            return if is_vr {
                MRSeriesRenameEnum::MRAVR_BRAIN
            } else {
                MRSeriesRenameEnum::MRA_BRAIN
            };
        }

        // Default to brain MRA
        MRSeriesRenameEnum::MRA_BRAIN
    }
}

impl Default for MraProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for MraProcessingStrategy {
    fn name(&self) -> &'static str {
        "MRA"
    }

    fn priority(&self) -> i32 {
        40 // Priority for MRA processing
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check if this matches MRA pattern OR MRV pattern
        if !self.pattern.is_match(series_desc) && !MRV_PATTERN.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get the series name based on description analysis
        let series = self.get_mra_series_name(metadata);

        Ok(ProcessingResult::matched(series.to_string()))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&self.pattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mra_pattern() {
        assert!(MRA_PATTERN.is_match("MRA BRAIN"));
        assert!(MRA_PATTERN.is_match("TOF 3D"));
        assert!(MRA_PATTERN.is_match("ANGIOGRAPHY NECK"));
        assert!(MRA_PATTERN.is_match("3D TOF MRA"));
        assert!(!MRA_PATTERN.is_match("T1 BRAVO"));
        assert!(!MRA_PATTERN.is_match("DWI"));
    }

    #[test]
    fn test_mrv_pattern() {
        assert!(MRV_PATTERN.is_match("MRV"));
        assert!(MRV_PATTERN.is_match("VENOUS"));
        assert!(MRV_PATTERN.is_match("CEREBRAL VEIN"));
        assert!(!MRV_PATTERN.is_match("MRA BRAIN"));
    }

    #[test]
    fn test_brain_pattern() {
        assert!(BRAIN_PATTERN.is_match("MRA BRAIN"));
        assert!(BRAIN_PATTERN.is_match("CIRCLE OF WILLIS"));
        assert!(BRAIN_PATTERN.is_match("TOF WILLIS"));
        assert!(!BRAIN_PATTERN.is_match("MRA NECK"));
    }

    #[test]
    fn test_neck_pattern() {
        assert!(NECK_PATTERN.is_match("MRA NECK"));
        assert!(NECK_PATTERN.is_match("CAROTID"));
        assert!(NECK_PATTERN.is_match("NECK ANGIO"));
        assert!(!NECK_PATTERN.is_match("MRA BRAIN"));
    }

    #[test]
    fn test_vr_pattern() {
        assert!(VR_PATTERN.is_match("3D MRA"));
        assert!(VR_PATTERN.is_match("VR BRAIN"));
        assert!(VR_PATTERN.is_match("MRA 3D"));
        assert!(!VR_PATTERN.is_match("MRA BRAIN"));
    }

    #[test]
    fn test_mra_strategy_name() {
        let strategy = MraProcessingStrategy::new();
        assert_eq!(strategy.name(), "MRA");
    }

    #[test]
    fn test_mra_strategy_priority() {
        let strategy = MraProcessingStrategy::new();
        assert_eq!(strategy.priority(), 40);
    }

    #[test]
    fn test_mra_strategy_supports_modality() {
        let strategy = MraProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }
}
