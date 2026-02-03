//! Resting state fMRI series processing strategy
//!
//! This module implements the strategy for identifying resting state fMRI MRI series.
//! Resting state fMRI (rs-fMRI) measures brain activity when a subject is at rest,
//! typically with eyes closed or fixating on a point, not performing any specific task.
//!
//! The strategy distinguishes between different TR (repetition time) variants:
//! - RESTING2000: TR approximately 2000ms (1800-2200ms range)
//! - RESTING: All other TR values

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for resting state fMRI series description
    /// Matches: RESTING, REST, FMRI, RS-FMRI, RS_FMRI (case insensitive)
    static ref RESTING_PATTERN: Regex = Regex::new(r"(?i).*(RESTING|REST[\s_-]?STATE|RS[\s_-]?FMRI|FMRI|^REST$).*").unwrap();

    /// Pattern to exclude task-based fMRI (not resting state)
    static ref RESTING_EXCLUDE_PATTERN: Regex = Regex::new(r"(?i).*(TASK|MOTOR|VISUAL|AUDITORY|LANGUAGE|MEMORY|CVR).*").unwrap();
}

/// TR threshold range for RESTING2000 classification (in milliseconds)
const TR_2000_MIN: f64 = 1800.0;
const TR_2000_MAX: f64 = 2200.0;

/// Resting state fMRI series processing strategy
///
/// This strategy identifies resting state functional MRI series and classifies
/// them based on their repetition time (TR):
/// - TR between 1800-2200ms: RESTING2000
/// - Other TR values: RESTING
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
    /// Classification:
    /// - TR in range [1800, 2200]ms: RESTING2000
    /// - Other TR values or no TR: RESTING
    fn classify_resting_series(&self, metadata: &DicomMetadata) -> MRSeriesRenameEnum {
        if let Some(tr) = metadata.repetition_time {
            if (TR_2000_MIN..=TR_2000_MAX).contains(&tr) {
                return MRSeriesRenameEnum::RESTING2000;
            }
        }

        // Default to generic RESTING for other TR values or missing TR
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
        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check if this matches resting state pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Exclude task-based fMRI (not resting state)
        if RESTING_EXCLUDE_PATTERN.is_match(series_desc) {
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
        assert!(RESTING_PATTERN.is_match("RESTING STATE"));
        assert!(RESTING_PATTERN.is_match("Resting"));
        assert!(RESTING_PATTERN.is_match("REST STATE"));
        assert!(RESTING_PATTERN.is_match("REST-STATE"));
        assert!(RESTING_PATTERN.is_match("REST_STATE"));
        assert!(RESTING_PATTERN.is_match("RS-FMRI"));
        assert!(RESTING_PATTERN.is_match("RS_FMRI"));
        assert!(RESTING_PATTERN.is_match("FMRI BOLD"));
        assert!(RESTING_PATTERN.is_match("BOLD FMRI"));
        assert!(RESTING_PATTERN.is_match("AX RESTING"));
        assert!(RESTING_PATTERN.is_match("REST"));
        assert!(!RESTING_PATTERN.is_match("T1 BRAVO"));
        assert!(!RESTING_PATTERN.is_match("DWI"));
        assert!(!RESTING_PATTERN.is_match("T2 FLAIR"));
    }

    #[test]
    fn test_resting_exclude_pattern() {
        assert!(RESTING_EXCLUDE_PATTERN.is_match("TASK FMRI"));
        assert!(RESTING_EXCLUDE_PATTERN.is_match("MOTOR TASK"));
        assert!(RESTING_EXCLUDE_PATTERN.is_match("VISUAL TASK"));
        assert!(RESTING_EXCLUDE_PATTERN.is_match("AUDITORY FMRI"));
        assert!(RESTING_EXCLUDE_PATTERN.is_match("LANGUAGE"));
        assert!(RESTING_EXCLUDE_PATTERN.is_match("MEMORY TASK"));
        assert!(RESTING_EXCLUDE_PATTERN.is_match("CVR BOLD"));
        assert!(!RESTING_EXCLUDE_PATTERN.is_match("RESTING STATE"));
        assert!(!RESTING_EXCLUDE_PATTERN.is_match("RS-FMRI"));
    }

    #[test]
    fn test_classify_resting_tr_2000() {
        let strategy = RestingProcessingStrategy::new();

        // Test TR in 2000ms range
        let mut metadata = create_test_metadata();
        metadata.repetition_time = Some(2000.0);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING2000
        );

        // Test TR at lower bound
        metadata.repetition_time = Some(1800.0);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING2000
        );

        // Test TR at upper bound
        metadata.repetition_time = Some(2200.0);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING2000
        );
    }

    #[test]
    fn test_classify_resting_other_tr() {
        let strategy = RestingProcessingStrategy::new();

        // Test TR below range
        let mut metadata = create_test_metadata();
        metadata.repetition_time = Some(1500.0);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );

        // Test TR above range
        metadata.repetition_time = Some(3000.0);
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );

        // Test no TR value
        metadata.repetition_time = None;
        assert_eq!(
            strategy.classify_resting_series(&metadata),
            MRSeriesRenameEnum::RESTING
        );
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

    /// Helper function to create test metadata
    fn create_test_metadata() -> DicomMetadata {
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
            series_description: Some("RESTING STATE".to_string()),
            series_number: None,
            image_type: vec![],
            instance_creation_time: None,
            image_orientation: None,
            image_position: None,
            mr_acquisition_type: None,
            repetition_time: None,
            echo_time: None,
            inversion_time: None,
            contrast_agent: None,
            pulse_sequence_name: None,
            b_value: None,
            dti_diffusion_directions: None,
            manufacturer_model: None,
        }
    }
}
