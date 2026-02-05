//! ASL (Arterial Spin Labeling) series processing strategy
//!
//! This module implements the strategy for identifying ASL MRI series
//! including variants: ASLSEQ, ASLPROD, CBF, ATT, PW maps.
//!
//! Python reference: dicom_rename_mr.py:1688-1930
//! MR Acquisition Type: 3D or NULL
//!
//! Pattern matching uses specific patterns for different ASL subtypes:
//! - "(multi-Delay ASL SEQ)" → ASLSEQ
//! - "([(]Transit delay[)])" → ASLSEQATT
//! - "([(]Color Transit delay[)])" → ASLSEQATT_COLOR
//! - "([(]Transit corrected CBF[)])" → ASLSEQCBF
//! - "([(]Color Transit corrected CBF[)])" → ASLSEQCBF_COLOR
//! - "([(]per del, mean PW, REF[)])" → ASLSEQPW
//! - ".*(ASL).*" → ASLPROD (with ASL tag verification)
//! - ".*(CBF|Cerebral Blood Flow).*" → ASLPRODCBF (excluding rCBF)
//!
//! For NULL acquisition type (ASLPRODCBF_COLOR):
//! - ".*(CBF|SCREENSAVE).*" + conversion_type exists

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    // 3D pattern mappings (in order of matching priority)
    /// multi-Delay ASL SEQ pattern
    static ref ASLSEQ_PATTERN: Regex = Regex::new(r"(?i)(multi-Delay ASL SEQ)").unwrap();

    /// Transit delay pattern (parentheses required)
    static ref ASLSEQATT_PATTERN: Regex = Regex::new(r"(?i)\(Transit delay\)").unwrap();

    /// Color Transit delay pattern
    static ref ASLSEQATT_COLOR_PATTERN: Regex = Regex::new(r"(?i)\(Color Transit delay\)").unwrap();

    /// Transit corrected CBF pattern
    static ref ASLSEQCBF_PATTERN: Regex = Regex::new(r"(?i)\(Transit corrected CBF\)").unwrap();

    /// Color Transit corrected CBF pattern
    static ref ASLSEQCBF_COLOR_PATTERN: Regex = Regex::new(r"(?i)\(Color Transit corrected CBF\)").unwrap();

    /// per del, mean PW, REF pattern
    static ref ASLSEQPW_PATTERN: Regex = Regex::new(r"(?i)\(per del, mean PW, REF\)").unwrap();

    /// General ASL pattern - used for ASLPROD
    static ref ASLPROD_PATTERN: Regex = Regex::new(r"(?i).*(ASL).*").unwrap();

    /// CBF pattern - used for ASLPRODCBF
    /// Note: Python uses (?<!r)CBF but Rust doesn't support look-behind
    /// We'll check separately to exclude rCBF
    static ref CBF_PATTERN: Regex = Regex::new(r"(?i).*(CBF|Cerebral Blood Flow).*").unwrap();

    /// NULL acquisition type pattern for ASLPRODCBF_COLOR
    static ref CBF_SCREENSAVE_PATTERN: Regex = Regex::new(r"(?i).*(CBF|SCREENSAVE).*").unwrap();

    /// Pattern to detect rCBF (which should be excluded from ASL)
    static ref RCBF_PATTERN: Regex = Regex::new(r"(?i).*rCBF.*").unwrap();
}

/// ASL series processing strategy
///
/// This strategy identifies various ASL (Arterial Spin Labeling) series types
/// using the same pattern matching logic as Python.
///
/// Classification priority (3D acquisitions):
/// 1. ASLSEQ: "(multi-Delay ASL SEQ)"
/// 2. ASLSEQATT: "(Transit delay)"
/// 3. ASLSEQATT_COLOR: "(Color Transit delay)"
/// 4. ASLSEQCBF: "(Transit corrected CBF)"
/// 5. ASLSEQCBF_COLOR: "(Color Transit corrected CBF)"
/// 6. ASLSEQPW: "(per del, mean PW, REF)"
/// 7. ASLPROD: ".*(ASL).*" + ASL tag verification
/// 8. ASLPRODCBF: ".*(CBF).*" (excluding rCBF) + ASL/CBF tag verification
///
/// For NULL acquisitions:
/// - ASLPRODCBF_COLOR: ".*(CBF|SCREENSAVE).*" + COLOR tag
pub struct AslProcessingStrategy;

impl AslProcessingStrategy {
    /// Create a new ASL processing strategy
    pub fn new() -> Self {
        Self
    }

    /// Check if CBF pattern matches but NOT rCBF
    /// Python: r".*((?<!r)CBF|Cerebral Blood Flow).*"
    fn is_cbf_not_rcbf(&self, series_desc: &str) -> bool {
        CBF_PATTERN.is_match(series_desc) && !RCBF_PATTERN.is_match(series_desc)
    }

    /// Get ASL tag from metadata
    /// Python: get_asl() checks pulse_sequence_name == "ASL" or asl_technique contains "ASL"
    fn has_asl_tag(&self, metadata: &DicomMetadata) -> bool {
        metadata.is_asl_by_pulse_sequence() || metadata.is_asl_by_technique()
    }

    /// Get CBF tag from metadata
    /// Python: get_cbf() checks functional_processing_name == "CBF" or "Cerebral Blood Flow"
    ///         or (MR360 + SCREEN SAVE)
    fn has_cbf_tag(&self, metadata: &DicomMetadata) -> bool {
        if let Some(fpn) = metadata.get_functional_processing_name() {
            let fpn_lower = fpn.to_lowercase();
            if fpn_lower == "cbf" || fpn_lower == "cerebral blood flow" {
                return true;
            }
        }

        // MR360 special case
        if metadata.is_mr360() && metadata.is_screen_save() {
            return true;
        }

        false
    }

    /// Process 3D acquisitions
    /// Python: type_3D_series_rename_mapping + type_3D_series_rename_dict
    fn process_3d(
        &self,
        series_desc: &str,
        metadata: &DicomMetadata,
    ) -> Option<MRSeriesRenameEnum> {
        // Check patterns in order (most specific first)
        // More specific patterns (those with additional qualifiers) must be checked before general patterns

        // 1. ASLSEQATT_COLOR: "(Color Transit delay)" - most specific
        if ASLSEQATT_COLOR_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::ASLSEQATT_COLOR);
        }

        // 2. ASLSEQCBF_COLOR: "(Color Transit corrected CBF)"
        if ASLSEQCBF_COLOR_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::ASLSEQCBF_COLOR);
        }

        // 3. ASLSEQATT: "(Transit delay)" - check before ASLSEQ
        if ASLSEQATT_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::ASLSEQATT);
        }

        // 4. ASLSEQCBF: "(Transit corrected CBF)"
        if ASLSEQCBF_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::ASLSEQCBF);
        }

        // 5. ASLSEQPW: "(per del, mean PW, REF)"
        if ASLSEQPW_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::ASLSEQPW);
        }

        // 6. ASLSEQ: "(multi-Delay ASL SEQ)" - general pattern after specific ones
        if ASLSEQ_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::ASLSEQ);
        }

        // 7. ASLPROD: ".*(ASL).*" with tag verification
        // Python type_3D_series_rename_dict: {ASLPROD, ASL}
        if ASLPROD_PATTERN.is_match(series_desc) && self.has_asl_tag(metadata) {
            return Some(MRSeriesRenameEnum::ASLPROD);
        }

        // 8. ASLPRODCBF: ".*(CBF).*" (excluding rCBF) with tag verification
        // Python type_3D_series_rename_dict: {ASLPRODCBF, ASL, CBF}
        if self.is_cbf_not_rcbf(series_desc)
            && self.has_asl_tag(metadata)
            && self.has_cbf_tag(metadata)
        {
            return Some(MRSeriesRenameEnum::ASLPRODCBF);
        }

        None
    }

    /// Process NULL acquisitions (no MR Acquisition Type)
    /// Python: type_null_series_rename_mapping + type_null_series_rename_dict
    fn process_null(
        &self,
        series_desc: &str,
        metadata: &DicomMetadata,
    ) -> Option<MRSeriesRenameEnum> {
        // ASLPRODCBF_COLOR: ".*(CBF|SCREENSAVE).*"
        // Python type_null_series_rename_dict: {ASLPRODCBF_COLOR, ASL, CBF, COLOR}
        if CBF_SCREENSAVE_PATTERN.is_match(series_desc) {
            // Verify tags: ASL, CBF, and COLOR (conversion_type exists)
            if self.has_asl_tag(metadata)
                && self.has_cbf_tag(metadata)
                && metadata.has_conversion_type()
            {
                return Some(MRSeriesRenameEnum::ASLPRODCBF_COLOR);
            }
        }

        None
    }
}

impl Default for AslProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for AslProcessingStrategy {
    fn name(&self) -> &'static str {
        "ASL"
    }

    fn priority(&self) -> i32 {
        25 // Higher priority (lower number) since ASL patterns are very specific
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

        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D, NullEnum.NULL)
        // Process based on acquisition type
        if metadata.is_3d_acquisition() {
            if let Some(series) = self.process_3d(series_desc, metadata) {
                return Ok(ProcessingResult::matched(series.to_string()));
            }
        } else if metadata.is_null_acquisition() {
            if let Some(series) = self.process_null(series_desc, metadata) {
                return Ok(ProcessingResult::matched(series.to_string()));
            }
        }

        // Not matched (2D acquisition or no matching pattern)
        Ok(ProcessingResult::NotMatched)
    }

    fn get_pattern(&self) -> Option<&Regex> {
        // Return the most general ASL pattern
        Some(&ASLPROD_PATTERN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aslseq_pattern() {
        assert!(ASLSEQ_PATTERN.is_match("multi-Delay ASL SEQ"));
        assert!(ASLSEQ_PATTERN.is_match("Multi-Delay ASL SEQ test"));
        assert!(!ASLSEQ_PATTERN.is_match("ASL SEQ"));
    }

    #[test]
    fn test_aslseqatt_pattern() {
        assert!(ASLSEQATT_PATTERN.is_match("(Transit delay)"));
        assert!(ASLSEQATT_PATTERN.is_match("test (Transit delay) test"));
        assert!(!ASLSEQATT_PATTERN.is_match("Transit delay"));
    }

    #[test]
    fn test_aslseqatt_color_pattern() {
        assert!(ASLSEQATT_COLOR_PATTERN.is_match("(Color Transit delay)"));
        assert!(!ASLSEQATT_COLOR_PATTERN.is_match("(Transit delay)"));
    }

    #[test]
    fn test_aslseqcbf_pattern() {
        assert!(ASLSEQCBF_PATTERN.is_match("(Transit corrected CBF)"));
        assert!(!ASLSEQCBF_PATTERN.is_match("(CBF)"));
    }

    #[test]
    fn test_aslseqcbf_color_pattern() {
        assert!(ASLSEQCBF_COLOR_PATTERN.is_match("(Color Transit corrected CBF)"));
        assert!(!ASLSEQCBF_COLOR_PATTERN.is_match("(Transit corrected CBF)"));
    }

    #[test]
    fn test_aslseqpw_pattern() {
        assert!(ASLSEQPW_PATTERN.is_match("(per del, mean PW, REF)"));
        assert!(!ASLSEQPW_PATTERN.is_match("PW REF"));
    }

    #[test]
    fn test_cbf_not_rcbf() {
        let strategy = AslProcessingStrategy::new();
        assert!(strategy.is_cbf_not_rcbf("ASL CBF MAP"));
        assert!(strategy.is_cbf_not_rcbf("Cerebral Blood Flow"));
        assert!(!strategy.is_cbf_not_rcbf("rCBF MAP")); // rCBF should be excluded
        assert!(!strategy.is_cbf_not_rcbf("DSC rCBF"));
    }

    /// Create test metadata for 3D acquisition
    fn create_3d_metadata(series_desc: &str) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: Some("3D".to_string()),
            ..Default::default()
        }
    }

    /// Create test metadata for 3D acquisition with ASL tag
    fn create_3d_asl_metadata(series_desc: &str) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: Some("3D".to_string()),
            pulse_sequence_name: Some("ASL".to_string()),
            ..Default::default()
        }
    }

    /// Create test metadata for NULL acquisition
    fn create_null_metadata(series_desc: &str, has_color: bool) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: None,
            pulse_sequence_name: Some("ASL".to_string()),
            functional_processing_name: Some("CBF".to_string()),
            conversion_type: if has_color {
                Some("WSD".to_string())
            } else {
                None
            },
            ..Default::default()
        }
    }

    #[test]
    fn test_process_aslseq() {
        let strategy = AslProcessingStrategy::new();
        let metadata = create_3d_metadata("multi-Delay ASL SEQ");
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("ASLSEQ"));
    }

    #[test]
    fn test_process_aslseqatt() {
        let strategy = AslProcessingStrategy::new();
        let metadata = create_3d_metadata("(Transit delay) multi-Delay ASL SEQ");
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        // Note: ASLSEQATT matches before ASLSEQ in pattern order
        assert_eq!(result.series_name(), Some("ASLSEQATT"));
    }

    #[test]
    fn test_process_aslprod() {
        let strategy = AslProcessingStrategy::new();
        let metadata = create_3d_asl_metadata("3D ASL BRAIN");
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("ASLPROD"));
    }

    #[test]
    fn test_process_aslprodcbf_color() {
        let strategy = AslProcessingStrategy::new();
        let metadata = create_null_metadata("SCREENSAVE ASL CBF", true);
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("ASLPRODCBF_COLOR"));
    }

    #[test]
    fn test_requires_3d_or_null() {
        let strategy = AslProcessingStrategy::new();

        // 2D acquisition should NOT match
        let mut metadata = create_3d_metadata("multi-Delay ASL SEQ");
        metadata.mr_acquisition_type = Some("2D".to_string());
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_aslprod_requires_asl_tag() {
        let strategy = AslProcessingStrategy::new();

        // Without ASL tag, should not match ASLPROD
        let mut metadata = create_3d_metadata("3D ASL BRAIN");
        metadata.pulse_sequence_name = None;
        metadata.asl_technique = None;
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());

        // With ASL tag, should match ASLPROD
        metadata.pulse_sequence_name = Some("ASL".to_string());
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("ASLPROD"));
    }

    #[test]
    fn test_strategy_priority() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(strategy.priority(), 25);
    }

    #[test]
    fn test_strategy_supports_modality() {
        let strategy = AslProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }

    #[test]
    fn test_strategy_name() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(strategy.name(), "ASL");
    }
}
