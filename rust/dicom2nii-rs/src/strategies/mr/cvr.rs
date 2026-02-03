//! CVR (Cerebrovascular Reactivity) series processing strategy
//!
//! This module implements the strategy for identifying CVR MRI series
//! with CO2 challenge paradigms.
//!
//! Python reference: dicom_rename_mr.py:2078-2199
//! Pattern: `.*(CVR).*$` (case insensitive)
//! MR Acquisition Type: 2D only
//!
//! Classification uses set matching:
//! - {CVR, TR2000, EAR} → CVR2000_EAR
//! - {CVR, TR2000, EYE} → CVR2000_EYE
//! - {CVR, TR2000} → CVR2000
//! - {CVR, TR1000} → CVR1000
//! - {CVR} → CVR

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for CVR series description
    /// Python: re.compile(".*(CVR).*$", re.IGNORECASE)
    static ref CVR_PATTERN: Regex = Regex::new(r"(?i).*(CVR).*$").unwrap();
}

/// Python RepetitionTimeEnum values (exact string matching)
const TR_1000: &str = "1000";
const TR_2000: &str = "2000";

/// CVR (Cerebrovascular Reactivity) series processing strategy
///
/// This strategy identifies various CVR series types based on:
/// - Series description pattern (CVR only)
/// - Repetition Time (TR) values (exact string match: "1000" or "2000")
/// - Anatomical markers (EAR, EYE landmarks)
/// - MR Acquisition Type must be 2D
///
/// Classification outputs (in order of priority):
/// - CVR2000_EAR: TR=2000 + EAR landmark
/// - CVR2000_EYE: TR=2000 + EYE landmark
/// - CVR2000: TR=2000
/// - CVR1000: TR=1000
/// - CVR: Default (no TR match)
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

    /// Check if series description contains EAR
    /// Python: get_description_ear() checks if "ear" in series_description
    fn has_ear(&self, series_desc: &str) -> bool {
        series_desc.to_lowercase().contains("ear")
    }

    /// Check if series description contains EYE
    /// Python: get_description_eye() checks if "eye" in series_description
    fn has_eye(&self, series_desc: &str) -> bool {
        series_desc.to_lowercase().contains("eye")
    }

    /// Determine the CVR series type using Python's set matching logic
    ///
    /// Python type_2D_series_rename_dict order (checked first to last):
    /// 1. CVR2000_EAR: {CVR, TR2000, EAR}
    /// 2. CVR2000_EYE: {CVR, TR2000, EYE}
    /// 3. CVR2000: {CVR, TR2000}
    /// 4. CVR1000: {CVR, TR1000}
    /// 5. CVR: {CVR}
    fn classify_cvr_series(
        &self,
        series_desc: &str,
        metadata: &DicomMetadata,
    ) -> MRSeriesRenameEnum {
        // Get TR as string for exact matching (Python behavior)
        let tr_string = metadata.get_tr_string();
        let is_tr_2000 = tr_string.as_deref() == Some(TR_2000);
        let is_tr_1000 = tr_string.as_deref() == Some(TR_1000);

        let is_ear = self.has_ear(series_desc);
        let is_eye = self.has_eye(series_desc);

        // Check in order of Python dict (most specific first)
        if is_tr_2000 && is_ear {
            return MRSeriesRenameEnum::CVR2000_EAR;
        }
        if is_tr_2000 && is_eye {
            return MRSeriesRenameEnum::CVR2000_EYE;
        }
        if is_tr_2000 {
            return MRSeriesRenameEnum::CVR2000;
        }
        if is_tr_1000 {
            return MRSeriesRenameEnum::CVR1000;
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
        assert!(CVR_PATTERN.is_match("cvr_sequence"));
        assert!(CVR_PATTERN.is_match("3D CVR"));
        assert!(CVR_PATTERN.is_match("AX CVR 2000"));
        assert!(!CVR_PATTERN.is_match("T1 BRAVO"));
        assert!(!CVR_PATTERN.is_match("DWI"));
        assert!(!CVR_PATTERN.is_match("FLAIR"));
        // Note: BOLD and CO2 alone should NOT match (Python uses CVR only)
        assert!(!CVR_PATTERN.is_match("BOLD fMRI"));
        assert!(!CVR_PATTERN.is_match("CO2 Challenge"));
    }

    #[test]
    fn test_ear_eye_detection() {
        let strategy = CvrProcessingStrategy::new();
        assert!(strategy.has_ear("CVR EAR"));
        assert!(strategy.has_ear("cvr_ear_level"));
        assert!(!strategy.has_ear("CVR BOLD"));

        assert!(strategy.has_eye("CVR EYE"));
        assert!(strategy.has_eye("cvr_eye_level"));
        assert!(!strategy.has_eye("CVR BOLD"));
    }

    /// Create a test DicomMetadata with specified TR
    fn create_test_metadata(series_desc: &str, tr: Option<f64>, is_2d: bool) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            repetition_time: tr,
            mr_acquisition_type: if is_2d { Some("2D".to_string()) } else { None },
            ..Default::default()
        }
    }

    #[test]
    fn test_classify_cvr_default() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD", None, true);
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR
        );
    }

    #[test]
    fn test_classify_cvr1000() {
        let strategy = CvrProcessingStrategy::new();
        // Exact match: TR=1000
        let metadata = create_test_metadata("CVR BOLD", Some(1000.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR1000
        );
    }

    #[test]
    fn test_classify_cvr2000() {
        let strategy = CvrProcessingStrategy::new();
        // Exact match: TR=2000
        let metadata = create_test_metadata("CVR BOLD", Some(2000.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD", &metadata),
            MRSeriesRenameEnum::CVR2000
        );
    }

    #[test]
    fn test_classify_cvr2000_ear() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD EAR", Some(2000.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD EAR", &metadata),
            MRSeriesRenameEnum::CVR2000_EAR
        );
    }

    #[test]
    fn test_classify_cvr2000_eye() {
        let strategy = CvrProcessingStrategy::new();
        let metadata = create_test_metadata("CVR BOLD EYE", Some(2000.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR BOLD EYE", &metadata),
            MRSeriesRenameEnum::CVR2000_EYE
        );
    }

    #[test]
    fn test_ear_eye_requires_tr2000() {
        let strategy = CvrProcessingStrategy::new();

        // EAR marker without TR2000 - should be CVR1000
        let metadata = create_test_metadata("CVR EAR", Some(1000.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR EAR", &metadata),
            MRSeriesRenameEnum::CVR1000
        );

        // EYE marker without TR should default to CVR
        let metadata = create_test_metadata("CVR EYE", None, true);
        assert_eq!(
            strategy.classify_cvr_series("CVR EYE", &metadata),
            MRSeriesRenameEnum::CVR
        );
    }

    #[test]
    fn test_exact_tr_matching() {
        let strategy = CvrProcessingStrategy::new();

        // TR=1050 should NOT match TR1000 (Python uses exact string match)
        let metadata = create_test_metadata("CVR", Some(1050.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR", &metadata),
            MRSeriesRenameEnum::CVR
        );

        // TR=1999 should NOT match TR2000
        let metadata = create_test_metadata("CVR", Some(1999.0), true);
        assert_eq!(
            strategy.classify_cvr_series("CVR", &metadata),
            MRSeriesRenameEnum::CVR
        );
    }

    #[test]
    fn test_requires_2d_acquisition() {
        let strategy = CvrProcessingStrategy::new();

        // 2D acquisition should match
        let metadata = create_test_metadata("CVR BOLD", Some(2000.0), true);
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());

        // Non-2D (3D or NULL) should NOT match
        let mut metadata_3d = create_test_metadata("CVR BOLD", Some(2000.0), false);
        metadata_3d.mr_acquisition_type = Some("3D".to_string());
        let result = strategy.process(&metadata_3d).unwrap();
        assert!(!result.is_matched());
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
    }

    #[test]
    fn test_strategy_name() {
        let strategy = CvrProcessingStrategy::new();
        assert_eq!(strategy.name(), "CVR");
    }
}
