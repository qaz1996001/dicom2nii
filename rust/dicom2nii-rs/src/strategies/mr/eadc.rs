//! eADC (Exponential ADC) series processing strategy
//!
//! This module implements the strategy for identifying eADC MRI series.
//! eADC is a derived diffusion map that shows signal changes opposite to ADC,
//! useful for visualization of restricted diffusion.

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for eADC series description
    /// Matches: EADC, eADC, EXPONENTIAL ADC, EXP_ADC, EXP ADC (case insensitive)
    static ref EADC_PATTERN: Regex = Regex::new(
        r"(?i).*(EADC|E[\s_-]?ADC|EXPONENTIAL[\s_-]?ADC|EXP[\s_-]?ADC).*"
    ).unwrap();
}

/// eADC (Exponential ADC) series processing strategy
pub struct EadcProcessingStrategy {
    pattern: Regex,
}

impl EadcProcessingStrategy {
    /// Create a new eADC processing strategy
    pub fn new() -> Self {
        Self {
            pattern: EADC_PATTERN.clone(),
        }
    }
}

impl Default for EadcProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for EadcProcessingStrategy {
    fn name(&self) -> &'static str {
        "eADC"
    }

    fn priority(&self) -> i32 {
        29 // Higher priority than DWI (30), must match before ADC (25)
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

        // Check if this matches eADC pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        Ok(ProcessingResult::matched(
            MRSeriesRenameEnum::EADC.to_string(),
        ))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&self.pattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eadc_pattern_basic() {
        assert!(EADC_PATTERN.is_match("EADC"));
        assert!(EADC_PATTERN.is_match("eADC"));
        assert!(EADC_PATTERN.is_match("AX EADC"));
        assert!(EADC_PATTERN.is_match("AX eADC MAP"));
    }

    #[test]
    fn test_eadc_pattern_exponential() {
        assert!(EADC_PATTERN.is_match("EXPONENTIAL ADC"));
        assert!(EADC_PATTERN.is_match("Exponential ADC"));
        assert!(EADC_PATTERN.is_match("EXPONENTIAL_ADC"));
        assert!(EADC_PATTERN.is_match("AX EXPONENTIAL ADC"));
    }

    #[test]
    fn test_eadc_pattern_exp() {
        assert!(EADC_PATTERN.is_match("EXP_ADC"));
        assert!(EADC_PATTERN.is_match("EXP ADC"));
        assert!(EADC_PATTERN.is_match("EXP-ADC"));
        assert!(EADC_PATTERN.is_match("AX EXP_ADC MAP"));
    }

    #[test]
    fn test_eadc_pattern_no_match() {
        // Standard ADC should NOT match
        assert!(!EADC_PATTERN.is_match("ADC"));
        assert!(!EADC_PATTERN.is_match("AX ADC"));
        assert!(!EADC_PATTERN.is_match("APPARENT DIFFUSION COEFFICIENT"));
        // DWI should NOT match
        assert!(!EADC_PATTERN.is_match("DWI"));
        assert!(!EADC_PATTERN.is_match("AX DWI"));
    }

    #[test]
    fn test_eadc_strategy_name() {
        let strategy = EadcProcessingStrategy::new();
        assert_eq!(strategy.name(), "eADC");
    }

    #[test]
    fn test_eadc_strategy_priority() {
        let strategy = EadcProcessingStrategy::new();
        assert_eq!(strategy.priority(), 29);
    }

    #[test]
    fn test_eadc_strategy_modality() {
        let strategy = EadcProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }
}
