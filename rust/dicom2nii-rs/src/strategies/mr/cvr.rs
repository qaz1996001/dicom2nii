//! CVR (Cerebrovascular Reactivity) series processing strategy
//!
//! This module implements the strategy for identifying CVR MRI series
//! including BOLD fMRI sequences used for cerebrovascular reactivity studies
//! with CO2 challenge paradigms.
//!
//! CVR imaging is used to assess the brain's vascular response to vasoactive
//! stimuli (typically CO2) and is valuable for presurgical planning and
//! cerebrovascular disease assessment.

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for CVR series description (matches CVR, BOLD, CO2)
    /// Case insensitive matching
    static ref CVR_PATTERN: Regex = Regex::new(r"(?i).*(CVR|BOLD|CO2).*").unwrap();

    /// Pattern for EAR anatomical marker
    static ref EAR_PATTERN: Regex = Regex::new(r"(?i).*EAR.*").unwrap();

    /// Pattern for EYE anatomical marker
    static ref EYE_PATTERN: Regex = Regex::new(r"(?i).*EYE.*").unwrap();
}

/// TR threshold tolerance in milliseconds for classification
/// CVR sequences typically have TR around 1000ms or 2000ms
const TR_TOLERANCE_MS: f64 = 200.0;

/// TR value for CVR1000 classification (ms)
const TR_1000_MS: f64 = 1000.0;

/// TR value for CVR2000 classification (ms)
const TR_2000_MS: f64 = 2000.0;

/// CVR (Cerebrovascular Reactivity) series processing strategy
///
/// This strategy identifies various CVR series types based on:
/// - Series description patterns (CVR, BOLD, CO2)
/// - Repetition Time (TR) values (~1000ms or ~2000ms)
/// - Anatomical markers (EAR, EYE landmarks)
///
/// Classification outputs:
/// - CVR: Default/generic CVR sequence
/// - CVR1000: TR approximately 1000ms
/// - CVR2000: TR approximately 2000ms
/// - CVR2000_EAR: TR ~2000ms with EAR landmark
/// - CVR2000_EYE: TR ~2000ms with EYE landmark
pub struct CvrProcessingStrategy {
    pattern: Regex,
}

impl CvrProcessingStrategy {
    /// Create a new CVR processing strategy
    pub fn new() -> Self {
        Self {
            pattern: CVR_PATTERN.clone(),
        }
    }

    /// Check if TR is approximately equal to target value within tolerance
    fn tr_matches(&self, tr: f64, target: f64) -> bool {
        (tr - target).abs() <= TR_TOLERANCE_MS
    }

    /// Determine the CVR series type based on TR and description analysis
    ///
    /// Classification priority (checked in order):
    /// 1. TR ~2000ms + EAR marker -> CVR2000_EAR
    /// 2. TR ~2000ms + EYE marker -> CVR2000_EYE
    /// 3. TR ~2000ms -> CVR2000
    /// 4. TR ~1000ms -> CVR1000
    /// 5. Default -> CVR
    fn classify_cvr_series(
        &self,
        series_desc: &str,
        metadata: &DicomMetadata,
    ) -> MRSeriesRenameEnum {
        let is_ear = EAR_PATTERN.is_match(series_desc);
        let is_eye = EYE_PATTERN.is_match(series_desc);

        // Check TR value for classification
        if let Some(tr) = metadata.repetition_time {
            // TR ~2000ms variants
            if self.tr_matches(tr, TR_2000_MS) {
                if is_ear {
                    return MRSeriesRenameEnum::CVR2000_EAR;
                }
                if is_eye {
                    return MRSeriesRenameEnum::CVR2000_EYE;
                }
                return MRSeriesRenameEnum::CVR2000;
            }

            // TR ~1000ms variant
            if self.tr_matches(tr, TR_1000_MS) {
                return MRSeriesRenameEnum::CVR1000;
            }
        }

        // Default to generic CVR
        MRSeriesRenameEnum::CVR
    }
}

impl Default for CvrProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for CvrProcessingStrategy {
    fn name(&self) -> &'static str {
        "CVR"
    }

    fn priority(&self) -> i32 {
        20 // High priority (lower number = higher priority)
           // CVR patterns are very specific sequences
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

        // Check if this matches CVR pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify the CVR series type
        let series = self.classify_cvr_series(series_desc, metadata);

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
    fn test_cvr_pattern() {
        assert!(CVR_PATTERN.is_match("CVR BOLD"));
        assert!(CVR_PATTERN.is_match("BOLD fMRI"));
        assert!(CVR_PATTERN.is_match("CO2 Challenge"));
        assert!(CVR_PATTERN.is_match("cvr_sequence"));
        assert!(CVR_PATTERN.is_match("3D BOLD CVR"));
        assert!(!CVR_PATTERN.is_match("T1 BRAVO"));
        assert!(!CVR_PATTERN.is_match("DWI"));
        assert!(!CVR_PATTERN.is_match("FLAIR"));
    }

    #[test]
    fn test_ear_pattern() {
        assert!(EAR_PATTERN.is_match("CVR EAR"));
        assert!(EAR_PATTERN.is_match("BOLD_EAR_LEVEL"));
        assert!(EAR_PATTERN.is_match("ear marker"));
        assert!(!EAR_PATTERN.is_match("CVR BOLD"));
        assert!(!EAR_PATTERN.is_match("EYE"));
    }

    #[test]
    fn test_eye_pattern() {
        assert!(EYE_PATTERN.is_match("CVR EYE"));
        assert!(EYE_PATTERN.is_match("BOLD_EYE_LEVEL"));
        assert!(EYE_PATTERN.is_match("eye marker"));
        assert!(!EYE_PATTERN.is_match("CVR BOLD"));
        assert!(!EYE_PATTERN.is_match("EAR"));
    }

    /// Create a test DicomMetadata with specified TR
    fn create_test_metadata(series_desc: &str, tr: Option<f64>) -> DicomMetadata {
        DicomMetadata {
            patient_id: None,
            patient_birth_date: None,
            patient_sex: None,
            patient_age: None,
            study_date: None,
            study_time: None,
            accession_number: None,
            modality: Some("MR".to_string()),
            study_description: None,
            series_date: None,
            series_time: None,
            series_description: Some(series_desc.to_string()),
            series_number: None,
            image_type: vec![],
            instance_creation_time: None,
            image_orientation: None,
            image_position: None,
            mr_acquisition_type: None,
            repetition_time: tr,
            echo_time: None,
            inversion_time: None,
            contrast_agent: None,
            pulse_sequence_name: None,
            b_value: None,
            dti_diffusion_directions: None,
            manufacturer_model: None,
        }
    }

    #[test]
    fn test_tr_matches() {
        let strategy = CvrProcessingStrategy::new();

        // Exact matches
        assert!(strategy.tr_matches(1000.0, TR_1000_MS));
        assert!(strategy.tr_matches(2000.0, TR_2000_MS));

        // Within tolerance
        assert!(strategy.tr_matches(1100.0, TR_1000_MS));
        assert!(strategy.tr_matches(900.0, TR_1000_MS));
        assert!(strategy.tr_matches(1900.0, TR_2000_MS));
        assert!(strategy.tr_matches(2100.0, TR_2000_MS));

        // Outside tolerance
        assert!(!strategy.tr_matches(1300.0, TR_1000_MS));
        assert!(!strategy.tr_matches(700.0, TR_1000_MS));
        assert!(!strategy.tr_matches(2300.0, TR_2000_MS));
        assert!(!strategy.tr_matches(1600.0, TR_2000_MS));
    }

    #[test]
    fn test_classify_cvr_default() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD", None);
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR
        );
    }

    #[test]
    fn test_classify_cvr1000() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD", Some(1000.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR1000
        );

        // With tolerance
        let metadata = create_test_metadata("CVR BOLD", Some(1050.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR1000
        );
    }

    #[test]
    fn test_classify_cvr2000() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD", Some(2000.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR2000
        );

        // With tolerance
        let metadata = create_test_metadata("CVR BOLD", Some(1950.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR2000
        );
    }

    #[test]
    fn test_classify_cvr2000_ear() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD EAR", Some(2000.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD EAR", &metadata),
            MRSeriesRenameEnum::CVR2000_EAR
        );

        // Case insensitive
        let metadata = create_test_metadata("cvr_ear_level", Some(2050.0));
        assert_eq!(
            strategy.classify_cvr_series("cvr_ear_level", &metadata),
            MRSeriesRenameEnum::CVR2000_EAR
        );
    }

    #[test]
    fn test_classify_cvr2000_eye() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD EYE", Some(2000.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD EYE", &metadata),
            MRSeriesRenameEnum::CVR2000_EYE
        );

        // Case insensitive
        let metadata = create_test_metadata("cvr_eye_level", Some(1900.0));
        assert_eq!(
            strategy.classify_cvr_series("cvr_eye_level", &metadata),
            MRSeriesRenameEnum::CVR2000_EYE
        );
    }

    #[test]
    fn test_ear_eye_requires_tr2000() {
        let strategy = CvrProcessingStrategy::new();

        // EAR marker without TR2000 should default to CVR
        let metadata = create_test_metadata("CVR EAR", Some(1000.0));
        assert_eq!(
            strategy.classify_cvr_series("CVR EAR", &metadata),
            MRSeriesRenameEnum::CVR1000
        );

        // EYE marker without TR should default to CVR
        let metadata = create_test_metadata("CVR EYE", None);
        assert_eq!(
            strategy.classify_cvr_series("CVR EYE", &metadata),
            MRSeriesRenameEnum::CVR
        );
    }

    #[test]
    fn test_strategy_priority() {
        let strategy = CvrProcessingStrategy::new();
        assert_eq!(strategy.priority(), 20);
    }

    #[test]
    fn test_strategy_supports_modality() {
        let strategy = CvrProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
        assert!(!strategy.supports_modality("PT"));
    }

    #[test]
    fn test_strategy_name() {
        let strategy = CvrProcessingStrategy::new();
        assert_eq!(strategy.name(), "CVR");
    }

    #[test]
    fn test_process_matched() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD fMRI", Some(2000.0));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("CVR2000"));
    }

    #[test]
    fn test_process_not_matched() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("T1 BRAVO", Some(2000.0));
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_process_no_description() {
        let strategy = CvrProcessingStrategy::new();
        let mut metadata = create_test_metadata("CVR", Some(2000.0));
        metadata.series_description = None;
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_co2_pattern_matching() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CO2 Challenge BOLD", Some(2000.0));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("CVR2000"));
    }

    #[test]
    fn test_bold_pattern_matching() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("BOLD fMRI Resting", Some(1000.0));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("CVR1000"));
    }
}
