//! CT series processing strategy
//!
//! This module implements the strategy for identifying and classifying CT series
//! including:
//! - CTA (CT Angiography)
//! - NCCTBONE (Non-Contrast CT Bone Window)
//! - NCCT_COR (Non-Contrast CT Coronal)
//! - CECT5mm (Contrast-Enhanced CT 5mm)
//! - NCCT5mm (Non-Contrast CT 5mm - default)

use crate::config::{CTSeriesRename, ImageOrientationEnum};
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for CTA (CT Angiography) series
    static ref CTA_PATTERN: Regex = Regex::new(r"(?i).*(CTA|ANGIO).*").unwrap();

    /// Pattern for bone window series
    static ref BONE_PATTERN: Regex = Regex::new(r"(?i).*BONE.*").unwrap();

    /// Pattern for contrast-enhanced series
    static ref CONTRAST_PATTERN: Regex = Regex::new(r"(?i).*(\+C|C\+|CONTRAST).*").unwrap();
}

/// CT series processing strategy
///
/// Classification logic (in priority order):
/// 1. CTA: "CTA" or "ANGIO" in description
/// 2. NCCTBONE: "BONE" in description (bone window)
/// 3. NCCT_COR: Coronal orientation without contrast
/// 4. CECT5mm: Contrast-enhanced CT ("+C", "C+", or "CONTRAST" in description)
/// 5. NCCT5mm: Non-contrast CT (default)
pub struct CtSeriesProcessingStrategy {
    cta_pattern: Regex,
    bone_pattern: Regex,
    contrast_pattern: Regex,
}

impl CtSeriesProcessingStrategy {
    /// Create a new CT series processing strategy
    pub fn new() -> Self {
        Self {
            cta_pattern: CTA_PATTERN.clone(),
            bone_pattern: BONE_PATTERN.clone(),
            contrast_pattern: CONTRAST_PATTERN.clone(),
        }
    }

    /// Classify CT series based on metadata
    fn classify_series(&self, metadata: &DicomMetadata) -> CTSeriesRename {
        let series_desc = metadata
            .series_description
            .as_deref()
            .unwrap_or("")
            .to_uppercase();

        // Priority 1: Check for CTA (CT Angiography)
        if self.cta_pattern.is_match(&series_desc) {
            return CTSeriesRename::CTA;
        }

        // Priority 2: Check for bone window
        if self.bone_pattern.is_match(&series_desc) {
            return CTSeriesRename::NCCTBONE;
        }

        // Priority 3: Check for coronal orientation (non-contrast)
        if let Some(orientation) = metadata.get_orientation() {
            if matches!(
                orientation,
                ImageOrientationEnum::COR | ImageOrientationEnum::CORr
            ) && !self.has_contrast(metadata)
            {
                return CTSeriesRename::NCCT_COR;
            }
        }

        // Priority 4: Check for contrast enhancement
        if self.has_contrast(metadata) {
            return CTSeriesRename::CECT5mm;
        }

        // Default: Non-contrast CT 5mm
        CTSeriesRename::NCCT5mm
    }

    /// Check if the series has contrast enhancement
    fn has_contrast(&self, metadata: &DicomMetadata) -> bool {
        // Check contrast agent tag
        if metadata.contrast_agent.is_some() {
            return true;
        }

        // Check series description for contrast indicators
        if let Some(ref desc) = metadata.series_description {
            if self.contrast_pattern.is_match(desc) {
                return true;
            }
        }

        false
    }
}

impl Default for CtSeriesProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for CtSeriesProcessingStrategy {
    fn name(&self) -> &'static str {
        "CT Series"
    }

    fn priority(&self) -> i32 {
        100 // Default priority for CT strategies
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("CT")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Verify this is a CT modality
        let modality = metadata.modality.as_deref().unwrap_or("");
        if !self.supports_modality(modality) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify the series
        let series = self.classify_series(metadata);

        Ok(ProcessingResult::matched(series.to_string()))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        None // CT classification uses multiple patterns, not a single one
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cta_pattern() {
        assert!(CTA_PATTERN.is_match("CTA HEAD"));
        assert!(CTA_PATTERN.is_match("Head CTA"));
        assert!(CTA_PATTERN.is_match("CT ANGIO"));
        assert!(CTA_PATTERN.is_match("ANGIOGRAPHY"));
        assert!(!CTA_PATTERN.is_match("CT HEAD"));
    }

    #[test]
    fn test_bone_pattern() {
        assert!(BONE_PATTERN.is_match("BONE WINDOW"));
        assert!(BONE_PATTERN.is_match("CT BONE"));
        assert!(BONE_PATTERN.is_match("HEAD BONE RECON"));
        assert!(!BONE_PATTERN.is_match("CT HEAD"));
    }

    #[test]
    fn test_contrast_pattern() {
        assert!(CONTRAST_PATTERN.is_match("CT +C"));
        assert!(CONTRAST_PATTERN.is_match("CT C+"));
        assert!(CONTRAST_PATTERN.is_match("CT CONTRAST"));
        assert!(CONTRAST_PATTERN.is_match("HEAD W/CONTRAST"));
        assert!(!CONTRAST_PATTERN.is_match("CT HEAD"));
    }

    #[test]
    fn test_ct_strategy_supports_modality() {
        let strategy = CtSeriesProcessingStrategy::new();

        assert!(strategy.supports_modality("CT"));
        assert!(strategy.supports_modality("ct"));
        assert!(!strategy.supports_modality("MR"));
        assert!(!strategy.supports_modality(""));
    }

    #[test]
    fn test_ct_strategy_priority() {
        let strategy = CtSeriesProcessingStrategy::new();
        assert_eq!(strategy.priority(), 100);
    }

    #[test]
    fn test_classify_cta() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CTA HEAD NECK".to_string());

        let series = strategy.classify_series(&metadata);
        assert_eq!(series, CTSeriesRename::CTA);
    }

    #[test]
    fn test_classify_bone() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CT HEAD BONE WINDOW".to_string());

        let series = strategy.classify_series(&metadata);
        assert_eq!(series, CTSeriesRename::NCCTBONE);
    }

    #[test]
    fn test_classify_contrast() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CT HEAD +C".to_string());

        let series = strategy.classify_series(&metadata);
        assert_eq!(series, CTSeriesRename::CECT5mm);
    }

    #[test]
    fn test_classify_default_ncct() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CT HEAD".to_string());

        let series = strategy.classify_series(&metadata);
        assert_eq!(series, CTSeriesRename::NCCT5mm);
    }

    #[test]
    fn test_process_ct_series() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CTA HEAD".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("CTA"));
    }

    #[test]
    fn test_process_non_ct_modality() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("MR".to_string());
        metadata.series_description = Some("T1 BRAVO".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_has_contrast_from_agent() {
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.contrast_agent = Some("Omnipaque".to_string());
        metadata.series_description = Some("CT HEAD".to_string());

        assert!(strategy.has_contrast(&metadata));
    }

    #[test]
    fn test_cta_priority_over_contrast() {
        // CTA should be classified even if contrast indicators are present
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CTA HEAD +C".to_string());
        metadata.contrast_agent = Some("Omnipaque".to_string());

        let series = strategy.classify_series(&metadata);
        assert_eq!(series, CTSeriesRename::CTA);
    }

    #[test]
    fn test_bone_priority_over_contrast() {
        // Bone window should be classified as NCCTBONE even with contrast
        let strategy = CtSeriesProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.modality = Some("CT".to_string());
        metadata.series_description = Some("CT BONE WINDOW +C".to_string());

        let series = strategy.classify_series(&metadata);
        assert_eq!(series, CTSeriesRename::NCCTBONE);
    }
}
