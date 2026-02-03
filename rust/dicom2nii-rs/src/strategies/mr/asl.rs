//! ASL (Arterial Spin Labeling) series processing strategy
//!
//! This module implements the strategy for identifying ASL MRI series
//! including variants: PCASL, PASL, CBF, ATT, PW maps, and production/processed outputs.
//!
//! ASL is a non-invasive perfusion imaging technique that uses magnetically
//! labeled blood water as an endogenous tracer.

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for ASL series description (matches ASL, PCASL, PASL)
    static ref ASL_PATTERN: Regex = Regex::new(r"(?i).*(ASL|PCASL|PASL).*").unwrap();

    /// Pattern for Cerebral Blood Flow maps
    static ref CBF_PATTERN: Regex = Regex::new(r"(?i).*CBF.*").unwrap();

    /// Pattern for Arterial Transit Time maps
    static ref ATT_PATTERN: Regex = Regex::new(r"(?i).*ATT.*").unwrap();

    /// Pattern for Perfusion Weighted images
    static ref PW_PATTERN: Regex = Regex::new(r"(?i).*(PW|PERFUSION[\s_-]?WEIGHT).*").unwrap();

    /// Pattern for color maps
    static ref COLOR_PATTERN: Regex = Regex::new(r"(?i).*(COLOR|COLOU?R[\s_-]?MAP).*").unwrap();

    /// Pattern for production/processed ASL
    static ref PROD_PATTERN: Regex = Regex::new(r"(?i).*(PROD|PROCESSED|POST[\s_-]?PROC).*").unwrap();
}

/// ASL series processing strategy
///
/// This strategy identifies various ASL (Arterial Spin Labeling) series types:
/// - Basic ASL sequences (ASLSEQ)
/// - CBF (Cerebral Blood Flow) maps
/// - ATT (Arterial Transit Time) maps
/// - PW (Perfusion Weighted) images
/// - Production/processed outputs
/// - Color map variants
pub struct AslProcessingStrategy {
    pattern: Regex,
}

impl AslProcessingStrategy {
    /// Create a new ASL processing strategy
    pub fn new() -> Self {
        Self {
            pattern: ASL_PATTERN.clone(),
        }
    }

    /// Determine the ASL series type based on description analysis
    ///
    /// Classification priority (checked in order):
    /// 1. Production + CBF + Color -> ASLPRODCBF_COLOR
    /// 2. Production + CBF -> ASLPRODCBF
    /// 3. Production -> ASLPROD
    /// 4. CBF + Color -> ASLSEQCBF_COLOR
    /// 5. CBF -> ASLSEQCBF
    /// 6. ATT + Color -> ASLSEQATT_COLOR
    /// 7. ATT -> ASLSEQATT
    /// 8. PW -> ASLSEQPW
    /// 9. Default -> ASLSEQ
    fn classify_asl_series(&self, series_desc: &str) -> MRSeriesRenameEnum {
        let is_prod = PROD_PATTERN.is_match(series_desc);
        let is_cbf = CBF_PATTERN.is_match(series_desc);
        let is_att = ATT_PATTERN.is_match(series_desc);
        let is_pw = PW_PATTERN.is_match(series_desc);
        let is_color = COLOR_PATTERN.is_match(series_desc);

        // Production/processed ASL types
        if is_prod {
            if is_cbf && is_color {
                return MRSeriesRenameEnum::ASLPRODCBF_COLOR;
            }
            if is_cbf {
                return MRSeriesRenameEnum::ASLPRODCBF;
            }
            return MRSeriesRenameEnum::ASLPROD;
        }

        // Sequence-based ASL types
        if is_cbf && is_color {
            return MRSeriesRenameEnum::ASLSEQCBF_COLOR;
        }
        if is_cbf {
            return MRSeriesRenameEnum::ASLSEQCBF;
        }
        if is_att && is_color {
            return MRSeriesRenameEnum::ASLSEQATT_COLOR;
        }
        if is_att {
            return MRSeriesRenameEnum::ASLSEQATT;
        }
        if is_pw {
            return MRSeriesRenameEnum::ASLSEQPW;
        }

        // Default to basic ASL sequence
        MRSeriesRenameEnum::ASLSEQ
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

        // Check if this matches ASL pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify the ASL series type
        let series = self.classify_asl_series(series_desc);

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
    fn test_asl_pattern() {
        assert!(ASL_PATTERN.is_match("3D PCASL"));
        assert!(ASL_PATTERN.is_match("PASL"));
        assert!(ASL_PATTERN.is_match("ASL CBF"));
        assert!(ASL_PATTERN.is_match("asl_sequence"));
        assert!(ASL_PATTERN.is_match("pCASL BRAIN"));
        assert!(!ASL_PATTERN.is_match("T1 BRAVO"));
        assert!(!ASL_PATTERN.is_match("DWI"));
    }

    #[test]
    fn test_cbf_pattern() {
        assert!(CBF_PATTERN.is_match("ASL CBF MAP"));
        assert!(CBF_PATTERN.is_match("CBF"));
        assert!(CBF_PATTERN.is_match("pcasl_cbf"));
        assert!(!CBF_PATTERN.is_match("ASL SEQUENCE"));
    }

    #[test]
    fn test_att_pattern() {
        assert!(ATT_PATTERN.is_match("ASL ATT"));
        assert!(ATT_PATTERN.is_match("ATT MAP"));
        assert!(ATT_PATTERN.is_match("pcasl_att"));
        assert!(!ATT_PATTERN.is_match("ASL CBF"));
    }

    #[test]
    fn test_pw_pattern() {
        assert!(PW_PATTERN.is_match("ASL PW"));
        assert!(PW_PATTERN.is_match("Perfusion Weighted"));
        assert!(PW_PATTERN.is_match("PERFUSION_WEIGHT"));
        assert!(!PW_PATTERN.is_match("ASL CBF"));
    }

    #[test]
    fn test_color_pattern() {
        assert!(COLOR_PATTERN.is_match("CBF COLOR"));
        assert!(COLOR_PATTERN.is_match("COLOR MAP"));
        assert!(COLOR_PATTERN.is_match("Colour Map"));
        assert!(!COLOR_PATTERN.is_match("CBF"));
    }

    #[test]
    fn test_prod_pattern() {
        assert!(PROD_PATTERN.is_match("ASL PROD"));
        assert!(PROD_PATTERN.is_match("PROCESSED"));
        assert!(PROD_PATTERN.is_match("POST PROC"));
        assert!(PROD_PATTERN.is_match("post-proc"));
        assert!(!PROD_PATTERN.is_match("ASL CBF"));
    }

    #[test]
    fn test_classify_asl_basic() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("3D PCASL"),
            MRSeriesRenameEnum::ASLSEQ
        );
        assert_eq!(
            strategy.classify_asl_series("ASL SEQUENCE"),
            MRSeriesRenameEnum::ASLSEQ
        );
    }

    #[test]
    fn test_classify_asl_cbf() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL CBF"),
            MRSeriesRenameEnum::ASLSEQCBF
        );
        assert_eq!(
            strategy.classify_asl_series("PCASL CBF MAP"),
            MRSeriesRenameEnum::ASLSEQCBF
        );
    }

    #[test]
    fn test_classify_asl_cbf_color() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL CBF COLOR"),
            MRSeriesRenameEnum::ASLSEQCBF_COLOR
        );
        assert_eq!(
            strategy.classify_asl_series("CBF COLOR MAP"),
            MRSeriesRenameEnum::ASLSEQCBF_COLOR
        );
    }

    #[test]
    fn test_classify_asl_att() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL ATT"),
            MRSeriesRenameEnum::ASLSEQATT
        );
        assert_eq!(
            strategy.classify_asl_series("ATT MAP"),
            MRSeriesRenameEnum::ASLSEQATT
        );
    }

    #[test]
    fn test_classify_asl_att_color() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL ATT COLOR"),
            MRSeriesRenameEnum::ASLSEQATT_COLOR
        );
        assert_eq!(
            strategy.classify_asl_series("ATT COLOR MAP"),
            MRSeriesRenameEnum::ASLSEQATT_COLOR
        );
    }

    #[test]
    fn test_classify_asl_pw() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL PW"),
            MRSeriesRenameEnum::ASLSEQPW
        );
        assert_eq!(
            strategy.classify_asl_series("Perfusion Weighted"),
            MRSeriesRenameEnum::ASLSEQPW
        );
    }

    #[test]
    fn test_classify_asl_prod() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL PROD"),
            MRSeriesRenameEnum::ASLPROD
        );
        assert_eq!(
            strategy.classify_asl_series("PROCESSED ASL"),
            MRSeriesRenameEnum::ASLPROD
        );
    }

    #[test]
    fn test_classify_asl_prod_cbf() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL PROD CBF"),
            MRSeriesRenameEnum::ASLPRODCBF
        );
        assert_eq!(
            strategy.classify_asl_series("PROCESSED CBF MAP"),
            MRSeriesRenameEnum::ASLPRODCBF
        );
    }

    #[test]
    fn test_classify_asl_prod_cbf_color() {
        let strategy = AslProcessingStrategy::new();
        assert_eq!(
            strategy.classify_asl_series("ASL PROD CBF COLOR"),
            MRSeriesRenameEnum::ASLPRODCBF_COLOR
        );
        assert_eq!(
            strategy.classify_asl_series("PROCESSED CBF COLOR MAP"),
            MRSeriesRenameEnum::ASLPRODCBF_COLOR
        );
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
