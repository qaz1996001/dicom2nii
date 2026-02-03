//! Resting state fMRI series processing strategy
//!
//! This module implements the strategy for identifying resting state fMRI MRI series.
//!
//! Python reference: dicom_rename_mr.py:2208-2293
//! Pattern: `.*(resting).*$` (case insensitive)
//! MR Acquisition Type: 2D only
//!
//! Classification uses set matching:
//! - {RESTING, TR2000} → RESTING2000
//! - {RESTING} → RESTING

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for resting state fMRI series description
    /// Python: re.compile(".*(resting).*$", re.IGNORECASE)
    static ref RESTING_PATTERN: Regex = Regex::new(r"(?i).*(resting).*$").unwrap();
}

/// Python RepetitionTimeEnum value (exact string matching)
const TR_2000: &str = "2000";

/// Resting state fMRI series processing strategy
///
/// This strategy identifies resting state functional MRI series and classifies
/// them based on their repetition time (TR):
/// - TR = "2000" (exact string match): RESTING2000
/// - Other TR values: RESTING
///
/// MR Acquisition Type must be 2D.
pub struct RestingProcessingStrategy {
    pattern: Regex,
}

impl RestingProcessingStrategy {
    /// Create a new resting state fMRI processing strategy
    pub fn new() -> Self {
        Self {
            pattern: RESTING_PATTERN.clone(),
        }
    }

    /// Determine the resting state series name based on TR value
    ///
    /// Python type_2D_series_rename_dict order:
    /// 1. RESTING2000: {RESTING, TR2000}
    /// 2. RESTING: {RESTING}
    fn classify_resting_series(&self, metadata: &DicomMetadata) -> MRSeriesRenameEnum {
        // Get TR as string for exact matching (Python behavior)
        let tr_string = metadata.get_tr_string();

        if tr_string.as_deref() == Some(TR_2000) {
            return MRSeriesRenameEnum::RESTING2000;
        }

        // Default to generic RESTING
        MRSeriesRenameEnum::RESTING
    }
}

impl Default for RestingProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for RestingProcessingStrategy {
    fn name(&self) -> &'static str {
        "Resting"
    }

    fn priority(&self) -> i32 {
        22 // High priority - specific functional sequence
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_2D,)
        // Only process 2D acquisitions
        if !metadata.is_2d_acquisition() {
            return Ok(ProcessingResult::NotMatched);
        }

        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check if this matches resting state pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify based on TR value
        let series = self.classify_resting_series(metadata);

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
    fn test_resting_pattern() {
        // Should match "resting" only (Python behavior)
        assert!(RESTING_PATTERN.is_match("RESTING STATE"));
        assert!(RESTING_PATTERN.is_match("Resting"));
        assert!(RESTING_PATTERN.is_match("AX RESTING"));
        assert!(RESTING_PATTERN.is_match("resting_fmri"));

        // Should NOT match these (Python only uses "resting")
        assert!(!RESTING_PATTERN.is_match("REST STATE"));
        assert!(!RESTING_PATTERN.is_match("RS-FMRI"));
        assert!(!RESTING_PATTERN.is_match("FMRI BOLD"));
        assert!(!RESTING_PATTERN.is_match("T1 BRAVO"));
        assert!(!RESTING_PATTERN.is_match("DWI"));
    }

    /// Create a test DicomMetadata
    fn create_test_metadata(series_desc: &str, tr: Option<f64>, is_2d: bool) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            repetition_time: tr,
            mr_acquisition_type: if is_2d {
                Some("2D".to_string())
            } else {
                None
            },
            ..Default::default()
        }
    }

    #[test]
    fn test_classify_resting_tr_2000() {
        let strategy = RestingProcessingStrategy::new();

        // Exact TR=2000 should match RESTING2000
        let metadata = create_test_metadata("RESTING STATE", Some(2000.0), true);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING2000
        );
    }

    #[test]
    fn test_classify_resting_other_tr() {
        let strategy = RestingProcessingStrategy::new();

        // TR below 2000 should be generic RESTING
        let metadata = create_test_metadata("RESTING STATE", Some(1500.0), true);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );

        // TR above 2000 should be generic RESTING
        let metadata = create_test_metadata("RESTING STATE", Some(3000.0), true);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );

        // No TR value should be generic RESTING
        let metadata = create_test_metadata("RESTING STATE", None, true);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );
    }

    #[test]
    fn test_exact_tr_matching() {
        let strategy = RestingProcessingStrategy::new();

        // TR=1999 should NOT match TR2000 (exact string match)
        let metadata = create_test_metadata("RESTING", Some(1999.0), true);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );

        // TR=2001 should NOT match TR2000
        let metadata = create_test_metadata("RESTING", Some(2001.0), true);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );
    }

    #[test]
    fn test_requires_2d_acquisition() {
        let strategy = RestingProcessingStrategy::new();

        // 2D acquisition should match
        let metadata = create_test_metadata("RESTING STATE", Some(2000.0), true);
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());

        // Non-2D should NOT match
        let mut metadata_3d = create_test_metadata("RESTING STATE", Some(2000.0), false);
        metadata_3d.mr_acquisition_type = Some("3D".to_string());
        let result = strategy.process(&metadata_3d).unwrap();
        assert!(!result.is_matched());

        // NULL acquisition type should NOT match
        let metadata_null = create_test_metadata("RESTING STATE", Some(2000.0), false);
        let result = strategy.process(&metadata_null).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_strategy_priority() {
        let strategy = RestingProcessingStrategy::new();
        assert_eq!(strategy.priority(), 22);
    }

    #[test]
    fn test_strategy_supports_modality() {
        let strategy = RestingProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(strategy.supports_modality("Mr"));
        assert!(!strategy.supports_modality("CT"));
        assert!(!strategy.supports_modality("US"));
    }

    #[test]
    fn test_strategy_name() {
        let strategy = RestingProcessingStrategy::new();
        assert_eq!(strategy.name(), "Resting");
    }

    #[test]
    fn test_process_matched() {
        let strategy = RestingProcessingStrategy::new();
        let metadata = create_test_metadata("RESTING STATE", Some(2000.0), true);
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("RESTING2000"));
    }

    #[test]
    fn test_process_not_matched_pattern() {
        let strategy = RestingProcessingStrategy::new();
        let metadata = create_test_metadata("T1 BRAVO", Some(2000.0), true);
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_process_no_description() {
        let strategy = RestingProcessingStrategy::new();
        let mut metadata = create_test_metadata("RESTING", Some(2000.0), true);
        metadata.series_description = None;
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }
}
