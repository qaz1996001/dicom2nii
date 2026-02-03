//! DWI (Diffusion Weighted Imaging) series processing strategy
//!
//! This module implements the strategy for identifying DWI MRI series
//! including b-value based classification (DWI0, DWI1000, etc.)
//!
//! Python reference: dicom_rename_mr.py:41-84
//! Pattern: `.*(DWI|AUTODIFF).*` (case insensitive)
//! Set matching: {DWI, B_VALUES_0, AXI} → DWI0, {DWI, B_VALUES_1000, AXI} → DWI1000

use crate::config::{get_config, ImageOrientationEnum, MRSeriesRenameEnum};
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for DWI series description
    /// Matches: DWI, AUTODIFF (Python), DIFFUSION, DW_
    /// Note: DTI excluded - has separate DTIProcessingStrategy
    static ref DWI_PATTERN: Regex = Regex::new(r"(?i).*(DWI|AUTODIFF|DIFFUSION|DW_).*").unwrap();

    /// Pattern to exclude from DWI (ADC, eADC, etc.)
    static ref DWI_EXCLUDE_PATTERN: Regex = Regex::new(r"(?i).*(ADC|EADC|APPARENT).*").unwrap();
}

/// DWI series processing strategy
pub struct DwiProcessingStrategy {
    pattern: Regex,
}

impl DwiProcessingStrategy {
    /// Create a new DWI processing strategy
    pub fn new() -> Self {
        Self {
            pattern: DWI_PATTERN.clone(),
        }
    }

    /// Determine the DWI series name based on b-value and orientation
    ///
    /// Python uses set matching (dicom_rename_mr.py:59-69):
    /// - `{DWI, B_VALUES_0, AXI}` → DWI0
    /// - `{DWI, B_VALUES_1000, AXI}` → DWI1000
    ///
    /// DWI0/DWI1000 require AXI orientation; other orientations get generic DWI
    fn get_dwi_series_name(&self, metadata: &DicomMetadata) -> MRSeriesRenameEnum {
        let config = get_config();
        let orientation = metadata.get_orientation().unwrap_or(ImageOrientationEnum::AXI);

        // Check b-value with orientation constraint (Python set matching)
        // DWI0/DWI1000 require AXI orientation
        if let Some(b_value) = metadata.b_value {
            match orientation {
                ImageOrientationEnum::AXI => {
                    if b_value <= config.dwi.b_value_0 {
                        return MRSeriesRenameEnum::DWI0;
                    } else if b_value >= config.dwi.b_value_1000 {
                        return MRSeriesRenameEnum::DWI1000;
                    }
                }
                _ => {
                    // Non-AXI orientation: return generic DWI
                    // Python set matching requires AXI for DWI0/DWI1000
                }
            }
        }

        // Default to generic DWI
        MRSeriesRenameEnum::DWI
    }
}

impl Default for DwiProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for DwiProcessingStrategy {
    fn name(&self) -> &'static str {
        "DWI"
    }

    fn priority(&self) -> i32 {
        30 // Higher priority than T1 (lower number = higher priority)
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

        // Check if this matches DWI pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Exclude ADC/eADC series
        if DWI_EXCLUDE_PATTERN.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get the series name based on b-value
        let series = self.get_dwi_series_name(metadata);

        // Check if this is a synthseg-eligible DWI0
        if series == MRSeriesRenameEnum::DWI0 && metadata.is_original() {
            return Ok(ProcessingResult::matched_with_metadata(
                MRSeriesRenameEnum::SynthsegDWI0OriginalDWI.to_string(),
                "synthseg_eligible",
            ));
        }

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
    fn test_dwi_pattern() {
        // Python pattern: .*(DWI|AUTODIFF).*
        assert!(DWI_PATTERN.is_match("AX DWI"));
        assert!(DWI_PATTERN.is_match("AUTODIFF"));  // Python matches this
        assert!(DWI_PATTERN.is_match("DIFFUSION"));
        assert!(DWI_PATTERN.is_match("DW_TRACE"));
        assert!(!DWI_PATTERN.is_match("T1 BRAVO"));
        // DTI excluded - has separate strategy
        assert!(!DWI_PATTERN.is_match("DTI"));
    }

    #[test]
    fn test_dwi_exclude_pattern() {
        assert!(DWI_EXCLUDE_PATTERN.is_match("ADC"));
        assert!(DWI_EXCLUDE_PATTERN.is_match("eADC"));
        assert!(DWI_EXCLUDE_PATTERN.is_match("APPARENT DIFFUSION"));
        assert!(!DWI_EXCLUDE_PATTERN.is_match("DWI"));
    }

    #[test]
    fn test_dwi_series_name_with_orientation() {
        let strategy = DwiProcessingStrategy::new();

        // AXI orientation with low b-value -> DWI0
        let mut metadata = DicomMetadata::default();
        metadata.b_value = Some(0);
        metadata.image_orientation = Some([1.0, 0.0, 0.0, 0.0, 1.0, 0.0]); // AXI
        assert_eq!(strategy.get_dwi_series_name(&metadata), MRSeriesRenameEnum::DWI0);

        // AXI orientation with high b-value -> DWI1000
        metadata.b_value = Some(1000);
        assert_eq!(strategy.get_dwi_series_name(&metadata), MRSeriesRenameEnum::DWI1000);

        // SAG orientation (non-AXI) with any b-value -> generic DWI
        metadata.image_orientation = Some([0.0, 1.0, 0.0, 0.0, 0.0, 1.0]); // SAG
        metadata.b_value = Some(0);
        assert_eq!(strategy.get_dwi_series_name(&metadata), MRSeriesRenameEnum::DWI);
    }
}
