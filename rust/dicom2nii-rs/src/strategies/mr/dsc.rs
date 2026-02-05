//! DSC (Dynamic Susceptibility Contrast) series processing strategy
//!
//! This module implements the strategy for identifying DSC MRI perfusion series
//! including variants: raw DSC data and perfusion maps (rCBF, rCBV, MTT).
//!
//! Python reference: dicom_rename_mr.py:1933-2076
//! MR Acquisition Type: 2D or NULL
//!
//! Pattern matching:
//! - 2D: ".*(AUTOPWI|Perfusion).*" → DSC
//! - NULL: ".*(CBF).*" → rCBF (with functional_processing_name verification)
//! - NULL: ".*(CBV).*" → rCBV (with functional_processing_name verification)
//! - NULL: ".*(MTT).*" → MTT (with functional_processing_name verification)
//!
//! DSC-MRI is a perfusion imaging technique that uses an exogenous contrast agent
//! (typically gadolinium-based) to measure tissue perfusion.

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for DSC 2D acquisition
    /// Python: re.compile(".*(AUTOPWI|Perfusion).*", re.IGNORECASE)
    static ref DSC_2D_PATTERN: Regex = Regex::new(r"(?i).*(AUTOPWI|Perfusion).*").unwrap();

    /// Pattern for rCBF
    /// Python: re.compile(".*(CBF).*", re.IGNORECASE)
    static ref RCBF_PATTERN: Regex = Regex::new(r"(?i).*(CBF).*").unwrap();

    /// Pattern for rCBV
    /// Python: re.compile(".*(CBV).*", re.IGNORECASE)
    static ref RCBV_PATTERN: Regex = Regex::new(r"(?i).*(CBV).*").unwrap();

    /// Pattern for MTT
    /// Python: re.compile(".*(MTT).*", re.IGNORECASE)
    static ref MTT_PATTERN: Regex = Regex::new(r"(?i).*(MTT).*").unwrap();
}

/// DSC (Dynamic Susceptibility Contrast) series processing strategy
///
/// This strategy identifies various DSC perfusion series types:
/// - DSC: Raw perfusion data (2D acquisition with AUTOPWI/Perfusion pattern)
/// - rCBF: Relative Cerebral Blood Flow (NULL acquisition with CBF pattern)
/// - rCBV: Relative Cerebral Blood Volume (NULL acquisition with CBV pattern)
/// - MTT: Mean Transit Time (NULL acquisition with MTT pattern)
pub struct DscProcessingStrategy;

impl DscProcessingStrategy {
    /// Create a new DSC processing strategy
    pub fn new() -> Self {
        Self
    }

    /// Process 2D acquisitions
    /// Python: type_2D_series_rename_mapping: {DSC: ".*(AUTOPWI|Perfusion).*"}
    fn process_2d(&self, series_desc: &str) -> Option<MRSeriesRenameEnum> {
        if DSC_2D_PATTERN.is_match(series_desc) {
            return Some(MRSeriesRenameEnum::DSC_RAW);
        }
        None
    }

    /// Process NULL acquisitions (perfusion maps)
    /// Python: type_null_series_rename_mapping + functional_processing_name verification
    fn process_null(
        &self,
        series_desc: &str,
        metadata: &DicomMetadata,
    ) -> Option<MRSeriesRenameEnum> {
        // Get functional processing name for verification
        let fpn = metadata.get_functional_processing_name();

        // Check patterns in order
        // Python type_null_series_rename_dict uses set matching with functional_processing_name

        // rCBF: ".*(CBF).*"
        if RCBF_PATTERN.is_match(series_desc) {
            // Verify functional_processing_name == "rCBF"
            if fpn.map(|s| s == "rCBF").unwrap_or(false) {
                return Some(MRSeriesRenameEnum::DSCCBF_COLOR);
            }
            // If pattern matches but no functional_processing_name, still return rCBF
            // This matches Python behavior where series_group_set may just contain the pattern match
            if fpn.is_none() {
                return Some(MRSeriesRenameEnum::DSCCBF_COLOR);
            }
        }

        // rCBV: ".*(CBV).*"
        if RCBV_PATTERN.is_match(series_desc) {
            if fpn.map(|s| s == "rCBV").unwrap_or(false) {
                return Some(MRSeriesRenameEnum::DSCCBV_COLOR);
            }
            if fpn.is_none() {
                return Some(MRSeriesRenameEnum::DSCCBV_COLOR);
            }
        }

        // MTT: ".*(MTT).*"
        if MTT_PATTERN.is_match(series_desc) {
            if fpn.map(|s| s == "MTT").unwrap_or(false) {
                return Some(MRSeriesRenameEnum::DSCMTT_COLOR);
            }
            if fpn.is_none() {
                return Some(MRSeriesRenameEnum::DSCMTT_COLOR);
            }
        }

        None
    }
}

impl Default for DscProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for DscProcessingStrategy {
    fn name(&self) -> &'static str {
        "DSC"
    }

    fn priority(&self) -> i32 {
        25 // Same priority as ASL - perfusion imaging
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

        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_2D, NullEnum.NULL)
        // Process based on acquisition type
        if metadata.is_2d_acquisition() {
            if let Some(series) = self.process_2d(series_desc) {
                return Ok(ProcessingResult::matched(series.to_string()));
            }
        } else if metadata.is_null_acquisition() {
            if let Some(series) = self.process_null(series_desc, metadata) {
                return Ok(ProcessingResult::matched(series.to_string()));
            }
        }

        // Not matched (3D acquisition or no matching pattern)
        Ok(ProcessingResult::NotMatched)
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&DSC_2D_PATTERN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsc_2d_pattern() {
        // Python pattern: .*(AUTOPWI|Perfusion).*
        assert!(DSC_2D_PATTERN.is_match("AUTOPWI"));
        assert!(DSC_2D_PATTERN.is_match("AX AUTOPWI"));
        assert!(DSC_2D_PATTERN.is_match("Perfusion"));
        assert!(DSC_2D_PATTERN.is_match("DSC Perfusion"));
        assert!(!DSC_2D_PATTERN.is_match("T1 BRAVO"));
        assert!(!DSC_2D_PATTERN.is_match("DWI"));
    }

    #[test]
    fn test_rcbf_pattern() {
        assert!(RCBF_PATTERN.is_match("rCBF"));
        assert!(RCBF_PATTERN.is_match("CBF MAP"));
        assert!(RCBF_PATTERN.is_match("DSC_CBF"));
        assert!(!RCBF_PATTERN.is_match("CBV"));
    }

    #[test]
    fn test_rcbv_pattern() {
        assert!(RCBV_PATTERN.is_match("rCBV"));
        assert!(RCBV_PATTERN.is_match("CBV MAP"));
        assert!(RCBV_PATTERN.is_match("DSC_CBV"));
        assert!(!RCBV_PATTERN.is_match("CBF"));
    }

    #[test]
    fn test_mtt_pattern() {
        assert!(MTT_PATTERN.is_match("MTT"));
        assert!(MTT_PATTERN.is_match("MTT MAP"));
        assert!(MTT_PATTERN.is_match("DSC_MTT"));
        assert!(!MTT_PATTERN.is_match("CBF"));
    }

    /// Create test metadata for 2D acquisition
    fn create_2d_metadata(series_desc: &str) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: Some("2D".to_string()),
            ..Default::default()
        }
    }

    /// Create test metadata for NULL acquisition
    fn create_null_metadata(series_desc: &str, fpn: Option<&str>) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: None,
            functional_processing_name: fpn.map(|s| s.to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn test_process_dsc_2d() {
        let strategy = DscProcessingStrategy::new();

        // AUTOPWI pattern
        let metadata = create_2d_metadata("AX AUTOPWI");
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSC_RAW"));

        // Perfusion pattern
        let metadata = create_2d_metadata("DSC Perfusion Brain");
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSC_RAW"));
    }

    #[test]
    fn test_process_rcbf_null() {
        let strategy = DscProcessingStrategy::new();

        // With functional_processing_name
        let metadata = create_null_metadata("rCBF MAP", Some("rCBF"));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSCCBF_COLOR"));

        // Without functional_processing_name
        let metadata = create_null_metadata("CBF MAP", None);
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSCCBF_COLOR"));
    }

    #[test]
    fn test_process_rcbv_null() {
        let strategy = DscProcessingStrategy::new();

        let metadata = create_null_metadata("rCBV MAP", Some("rCBV"));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSCCBV_COLOR"));
    }

    #[test]
    fn test_process_mtt_null() {
        let strategy = DscProcessingStrategy::new();

        let metadata = create_null_metadata("MTT MAP", Some("MTT"));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSCMTT_COLOR"));
    }

    #[test]
    fn test_requires_2d_or_null() {
        let strategy = DscProcessingStrategy::new();

        // 3D acquisition should NOT match
        let mut metadata = create_2d_metadata("AUTOPWI");
        metadata.mr_acquisition_type = Some("3D".to_string());
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_strategy_priority() {
        let strategy = DscProcessingStrategy::new();
        assert_eq!(strategy.priority(), 25);
    }

    #[test]
    fn test_strategy_supports_modality() {
        let strategy = DscProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }

    #[test]
    fn test_strategy_name() {
        let strategy = DscProcessingStrategy::new();
        assert_eq!(strategy.name(), "DSC");
    }

    #[test]
    fn test_process_no_series_description() {
        let strategy = DscProcessingStrategy::new();
        let mut metadata = create_2d_metadata("AUTOPWI");
        metadata.series_description = None;
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }
}
