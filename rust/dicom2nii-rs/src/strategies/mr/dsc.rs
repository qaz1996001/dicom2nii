//! DSC (Dynamic Susceptibility Contrast) series processing strategy
//!
//! This module implements the strategy for identifying DSC MRI perfusion series
//! including variants: raw DSC data and color maps for CBF, CBV, and MTT.
//!
//! DSC-MRI is a perfusion imaging technique that uses an exogenous contrast agent
//! (typically gadolinium-based) to measure tissue perfusion by tracking the
//! transient signal loss during the first pass of the contrast bolus.
//!
//! Common output maps:
//! - CBF (Cerebral Blood Flow): blood volume per unit tissue mass per unit time
//! - CBV (Cerebral Blood Volume): blood volume per unit tissue mass
//! - MTT (Mean Transit Time): average time for blood to traverse the capillary bed

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for DSC series description (matches DSC, PERFUSION, PWI, Dynamic Susceptibility)
    static ref DSC_PATTERN: Regex = Regex::new(r"(?i).*(DSC|PERFUSION|PWI|SUSCEPTIBILITY).*").unwrap();

    /// Pattern for Cerebral Blood Flow maps
    static ref CBF_PATTERN: Regex = Regex::new(r"(?i).*CBF.*").unwrap();

    /// Pattern for Cerebral Blood Volume maps
    static ref CBV_PATTERN: Regex = Regex::new(r"(?i).*CBV.*").unwrap();

    /// Pattern for Mean Transit Time maps
    static ref MTT_PATTERN: Regex = Regex::new(r"(?i).*MTT.*").unwrap();

    /// Pattern for color maps or processed maps
    static ref COLOR_MAP_PATTERN: Regex = Regex::new(r"(?i).*(COLOR|COLOU?R[\s_-]?MAP|MAP).*").unwrap();

    /// Pattern for raw DSC data
    static ref RAW_PATTERN: Regex = Regex::new(r"(?i).*(RAW|SOURCE|ORIGINAL|DYNAMIC).*").unwrap();
}

/// DSC (Dynamic Susceptibility Contrast) series processing strategy
///
/// This strategy identifies various DSC perfusion series types:
/// - Raw DSC data (DSC_RAW)
/// - CBF color maps (DSCCBF_COLOR)
/// - CBV color maps (DSCCBV_COLOR)
/// - MTT color maps (DSCMTT_COLOR)
///
/// DSC imaging is used for:
/// - Stroke assessment (ischemic penumbra identification)
/// - Brain tumor perfusion analysis
/// - Cerebrovascular disease evaluation
pub struct DscProcessingStrategy {
    pattern: Regex,
}

impl DscProcessingStrategy {
    /// Create a new DSC processing strategy
    pub fn new() -> Self {
        Self {
            pattern: DSC_PATTERN.clone(),
        }
    }

    /// Determine the DSC series type based on description analysis
    ///
    /// Classification priority (checked in order):
    /// 1. CBF + (Color/Map) -> DSCCBF_COLOR
    /// 2. CBV + (Color/Map) -> DSCCBV_COLOR
    /// 3. MTT + (Color/Map) -> DSCMTT_COLOR
    /// 4. Raw/Source/Dynamic -> DSC_RAW
    /// 5. Default (DSC/PERFUSION/PWI without specific type) -> DSC_RAW
    fn classify_dsc_series(&self, series_desc: &str) -> MRSeriesRenameEnum {
        let is_cbf = CBF_PATTERN.is_match(series_desc);
        let is_cbv = CBV_PATTERN.is_match(series_desc);
        let is_mtt = MTT_PATTERN.is_match(series_desc);
        let is_color_map = COLOR_MAP_PATTERN.is_match(series_desc);
        let is_raw = RAW_PATTERN.is_match(series_desc);

        // Check for specific perfusion parameter maps with color/map indication
        // CBF, CBV, MTT are typically post-processed color maps
        if is_cbf && is_color_map {
            return MRSeriesRenameEnum::DSCCBF_COLOR;
        }
        if is_cbv && is_color_map {
            return MRSeriesRenameEnum::DSCCBV_COLOR;
        }
        if is_mtt && is_color_map {
            return MRSeriesRenameEnum::DSCMTT_COLOR;
        }

        // Even without explicit "color" or "map", CBF/CBV/MTT are derived maps
        // Only mark as color if the series name suggests it's a processed map
        if is_cbf {
            return MRSeriesRenameEnum::DSCCBF_COLOR;
        }
        if is_cbv {
            return MRSeriesRenameEnum::DSCCBV_COLOR;
        }
        if is_mtt {
            return MRSeriesRenameEnum::DSCMTT_COLOR;
        }

        // Raw/source DSC data
        if is_raw {
            return MRSeriesRenameEnum::DSC_RAW;
        }

        // Default to raw DSC data for general perfusion sequences
        MRSeriesRenameEnum::DSC_RAW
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

        // Check if this matches DSC pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify the DSC series type
        let series = self.classify_dsc_series(series_desc);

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
    fn test_dsc_pattern() {
        assert!(DSC_PATTERN.is_match("DSC PERFUSION"));
        assert!(DSC_PATTERN.is_match("dsc raw"));
        assert!(DSC_PATTERN.is_match("PWI BRAIN"));
        assert!(DSC_PATTERN.is_match("PERFUSION MRI"));
        assert!(DSC_PATTERN.is_match("Dynamic Susceptibility Contrast"));
        assert!(!DSC_PATTERN.is_match("T1 BRAVO"));
        assert!(!DSC_PATTERN.is_match("DWI"));
        assert!(!DSC_PATTERN.is_match("ASL CBF"));
    }

    #[test]
    fn test_cbf_pattern() {
        assert!(CBF_PATTERN.is_match("DSC CBF MAP"));
        assert!(CBF_PATTERN.is_match("CBF"));
        assert!(CBF_PATTERN.is_match("perfusion_cbf"));
        assert!(!CBF_PATTERN.is_match("DSC PERFUSION"));
    }

    #[test]
    fn test_cbv_pattern() {
        assert!(CBV_PATTERN.is_match("DSC CBV MAP"));
        assert!(CBV_PATTERN.is_match("CBV"));
        assert!(CBV_PATTERN.is_match("perfusion_cbv"));
        assert!(!CBV_PATTERN.is_match("DSC PERFUSION"));
    }

    #[test]
    fn test_mtt_pattern() {
        assert!(MTT_PATTERN.is_match("DSC MTT MAP"));
        assert!(MTT_PATTERN.is_match("MTT"));
        assert!(MTT_PATTERN.is_match("perfusion_mtt"));
        assert!(!MTT_PATTERN.is_match("DSC PERFUSION"));
    }

    #[test]
    fn test_color_map_pattern() {
        assert!(COLOR_MAP_PATTERN.is_match("CBF COLOR"));
        assert!(COLOR_MAP_PATTERN.is_match("COLOR MAP"));
        assert!(COLOR_MAP_PATTERN.is_match("Colour Map"));
        assert!(COLOR_MAP_PATTERN.is_match("CBF MAP"));
        assert!(!COLOR_MAP_PATTERN.is_match("CBF"));
    }

    #[test]
    fn test_raw_pattern() {
        assert!(RAW_PATTERN.is_match("DSC RAW"));
        assert!(RAW_PATTERN.is_match("SOURCE DATA"));
        assert!(RAW_PATTERN.is_match("ORIGINAL"));
        assert!(RAW_PATTERN.is_match("DYNAMIC PERFUSION"));
        assert!(!RAW_PATTERN.is_match("CBF MAP"));
    }

    #[test]
    fn test_classify_dsc_raw() {
        let strategy = DscProcessingStrategy::new();
        assert_eq!(
            strategy.classify_dsc_series("DSC PERFUSION"),
            MRSeriesRenameEnum::DSC_RAW
        );
        assert_eq!(
            strategy.classify_dsc_series("DSC RAW DATA"),
            MRSeriesRenameEnum::DSC_RAW
        );
        assert_eq!(
            strategy.classify_dsc_series("PWI SOURCE"),
            MRSeriesRenameEnum::DSC_RAW
        );
        assert_eq!(
            strategy.classify_dsc_series("PERFUSION DYNAMIC"),
            MRSeriesRenameEnum::DSC_RAW
        );
    }

    #[test]
    fn test_classify_dsc_cbf_color() {
        let strategy = DscProcessingStrategy::new();
        assert_eq!(
            strategy.classify_dsc_series("DSC CBF COLOR"),
            MRSeriesRenameEnum::DSCCBF_COLOR
        );
        assert_eq!(
            strategy.classify_dsc_series("PERFUSION CBF MAP"),
            MRSeriesRenameEnum::DSCCBF_COLOR
        );
        assert_eq!(
            strategy.classify_dsc_series("PWI CBF"),
            MRSeriesRenameEnum::DSCCBF_COLOR
        );
    }

    #[test]
    fn test_classify_dsc_cbv_color() {
        let strategy = DscProcessingStrategy::new();
        assert_eq!(
            strategy.classify_dsc_series("DSC CBV COLOR"),
            MRSeriesRenameEnum::DSCCBV_COLOR
        );
        assert_eq!(
            strategy.classify_dsc_series("PERFUSION CBV MAP"),
            MRSeriesRenameEnum::DSCCBV_COLOR
        );
        assert_eq!(
            strategy.classify_dsc_series("PWI CBV"),
            MRSeriesRenameEnum::DSCCBV_COLOR
        );
    }

    #[test]
    fn test_classify_dsc_mtt_color() {
        let strategy = DscProcessingStrategy::new();
        assert_eq!(
            strategy.classify_dsc_series("DSC MTT COLOR"),
            MRSeriesRenameEnum::DSCMTT_COLOR
        );
        assert_eq!(
            strategy.classify_dsc_series("PERFUSION MTT MAP"),
            MRSeriesRenameEnum::DSCMTT_COLOR
        );
        assert_eq!(
            strategy.classify_dsc_series("PWI MTT"),
            MRSeriesRenameEnum::DSCMTT_COLOR
        );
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
    fn test_process_with_metadata() {
        let strategy = DscProcessingStrategy::new();

        // Test with matching DSC series
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("DSC PERFUSION BRAIN".to_string());
        metadata.modality = Some("MR".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSC_RAW"));

        // Test with CBF map
        metadata.series_description = Some("DSC CBF COLOR MAP".to_string());
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DSCCBF_COLOR"));

        // Test with non-matching series
        metadata.series_description = Some("T1 BRAVO".to_string());
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_process_no_series_description() {
        let strategy = DscProcessingStrategy::new();
        let metadata = DicomMetadata::default();

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }
}
