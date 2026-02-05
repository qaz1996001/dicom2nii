//! ADC (Apparent Diffusion Coefficient) series processing strategy
//!
//! This module implements the strategy for identifying ADC MRI series.
//! ADC maps show restricted diffusion in stroke and other pathologies.
//!
//! Python logic reference (dicom_rename_mr.py:181-227):
//! - Pattern: `.*(?<!e)(ADC|Apparent Diffusion Coefficient).*` (excludes eADC)
//! - Requires: image_type[0] == "DERIVED" and instance_creation_time is not None
//! - Note: eADC is handled by separate EadcProcessingStrategy

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for ADC series description
    /// Python: `.*(?<!e)(ADC|Apparent Diffusion Coefficient).*`
    /// Note: Rust regex doesn't support lookbehind, so we check separately
    static ref ADC_PATTERN: Regex = Regex::new(r"(?i).*(ADC|APPARENT\s*DIFFUSION\s*COEFFICIENT).*").unwrap();

    /// Pattern for eADC (exponential ADC) - used to exclude eADC from this strategy
    static ref EADC_PATTERN: Regex = Regex::new(r"(?i).*(EADC|E[\s_-]?ADC|EXPONENTIAL[\s_-]?ADC|EXP[\s_-]?ADC).*").unwrap();
}

/// ADC series processing strategy
///
/// Python logic (dicom_rename_mr.py:181-227):
/// 1. Match series_description with `.*(?<!e)(ADC|Apparent Diffusion Coefficient).*`
/// 2. Requires: image_type[0] == "DERIVED" and instance_creation_time is not None
pub struct AdcProcessingStrategy;

impl AdcProcessingStrategy {
    /// Create a new ADC processing strategy
    pub fn new() -> Self {
        Self
    }

    /// Check if this is an eADC series (should be excluded)
    fn is_eadc(series_desc: &str) -> bool {
        EADC_PATTERN.is_match(series_desc)
    }
}

impl Default for AdcProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for AdcProcessingStrategy {
    fn name(&self) -> &'static str {
        "ADC"
    }

    fn priority(&self) -> i32 {
        31 // After eADC (29), after DWI (30)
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

        // Check if this matches ADC pattern
        if !ADC_PATTERN.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Exclude eADC (handled by EadcProcessingStrategy)
        // Python: `(?<!e)` lookbehind not supported in Rust regex
        if Self::is_eadc(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Python: requires image_type[0] == "DERIVED" and instance_creation_time is not None
        let is_derived = metadata
            .image_type
            .first()
            .map(|t| t == "DERIVED")
            .unwrap_or(false);

        if !is_derived || metadata.instance_creation_time.is_none() {
            return Ok(ProcessingResult::NotMatched);
        }

        Ok(ProcessingResult::matched(
            MRSeriesRenameEnum::ADC.to_string(),
        ))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&ADC_PATTERN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_metadata() -> DicomMetadata {
        DicomMetadata::default()
    }

    #[test]
    fn test_adc_pattern() {
        assert!(ADC_PATTERN.is_match("ADC"));
        assert!(ADC_PATTERN.is_match("AX ADC"));
        assert!(ADC_PATTERN.is_match("APPARENT DIFFUSION COEFFICIENT"));
        assert!(!ADC_PATTERN.is_match("DWI"));
    }

    #[test]
    fn test_eadc_pattern() {
        assert!(EADC_PATTERN.is_match("eADC"));
        assert!(EADC_PATTERN.is_match("EADC"));
        assert!(EADC_PATTERN.is_match("EXP ADC"));
        assert!(!EADC_PATTERN.is_match("ADC"));
    }

    #[test]
    fn test_adc_classification() {
        let strategy = AdcProcessingStrategy::new();

        // ADC with DERIVED image_type and instance_creation_time
        let mut metadata = create_metadata();
        metadata.series_description = Some("AX ADC".to_string());
        metadata.image_type = vec!["DERIVED".to_string(), "SECONDARY".to_string()];
        metadata.instance_creation_time = Some("120000".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("ADC"));
    }

    #[test]
    fn test_adc_not_derived() {
        let strategy = AdcProcessingStrategy::new();

        // ADC with ORIGINAL image_type should NOT match
        let mut metadata = create_metadata();
        metadata.series_description = Some("AX ADC".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string(), "PRIMARY".to_string()];
        metadata.instance_creation_time = Some("120000".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_adc_excludes_eadc() {
        let strategy = AdcProcessingStrategy::new();

        // eADC should NOT match ADC strategy
        let mut metadata = create_metadata();
        metadata.series_description = Some("AX eADC".to_string());
        metadata.image_type = vec!["DERIVED".to_string()];
        metadata.instance_creation_time = Some("120000".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }
}
