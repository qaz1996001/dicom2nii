//! MRA (MR Angiography) series processing strategies
//!
//! This module implements 4 MRA strategies matching Python `dicom_rename_mr.py`:
//! - MraBrainProcessingStrategy: TOF without Neck + ORIGINAL + 3D
//! - MraNeckProcessingStrategy: TOF with Neck + ORIGINAL + 3D
//! - MravrBrainProcessingStrategy: MRA without TOF/Neck + 3D
//! - MravrNeckProcessingStrategy: MRA with Neck without TOF + 3D
//!
//! Note: Rust regex doesn't support look-around, so we use helper functions
//! for exclusion logic instead of patterns like `(?!Neck)`.

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for TOF (Time of Flight) - used by MRABrain and MRANeck
    static ref TOF_PATTERN: Regex = Regex::new(r"(?i).*TOF.*").unwrap();

    /// Pattern for Neck region
    static ref NECK_PATTERN: Regex = Regex::new(r"(?i).*Neck.*").unwrap();

    /// Pattern for MRA (used by MRAVR strategies)
    static ref MRA_PATTERN: Regex = Regex::new(r"(?i).*MRA.*").unwrap();
}

// ============================================================================
// Helper functions for pattern matching (replaces look-around)
// ============================================================================

/// Check if series description contains TOF but NOT Neck
/// Python: `.+(TOF)(((?!Neck).)*)$`
fn is_tof_without_neck(series_desc: &str) -> bool {
    TOF_PATTERN.is_match(series_desc) && !NECK_PATTERN.is_match(series_desc)
}

/// Check if series description contains both TOF and Neck
/// Python: `.*(TOF).*((Neck+).*)$`
fn is_tof_with_neck(series_desc: &str) -> bool {
    TOF_PATTERN.is_match(series_desc) && NECK_PATTERN.is_match(series_desc)
}

/// Check if series description contains MRA but NOT TOF and NOT Neck
/// Python: `((?!TOF|Neck).)*(MRA)((?!Neck).)*$`
fn is_mra_without_tof_and_neck(series_desc: &str) -> bool {
    MRA_PATTERN.is_match(series_desc)
        && !TOF_PATTERN.is_match(series_desc)
        && !NECK_PATTERN.is_match(series_desc)
}

/// Check if series description contains MRA and Neck but NOT TOF
/// Python: `((?!TOF).)*(Neck.*MRA)|(MRA.*Neck).*$`
fn is_mra_with_neck_without_tof(series_desc: &str) -> bool {
    MRA_PATTERN.is_match(series_desc)
        && NECK_PATTERN.is_match(series_desc)
        && !TOF_PATTERN.is_match(series_desc)
}

// ============================================================================
// MRABrainProcessingStrategy
// ============================================================================

/// MRA Brain processing strategy
///
/// Python reference: `MRABrainProcessingStrategy`
/// - Pattern: `.+(TOF)(((?!Neck).)*)$` (contains TOF, does NOT contain Neck)
/// - Requires: MR Acquisition Type == 3D
/// - Requires: Image Type[0] == "ORIGINAL"
/// - Output: MRA_BRAIN
pub struct MraBrainProcessingStrategy;

impl MraBrainProcessingStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MraBrainProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for MraBrainProcessingStrategy {
    fn name(&self) -> &'static str {
        "MRA_BRAIN"
    }

    fn priority(&self) -> i32 {
        40 // Priority 6 in Python's processing_strategy_list
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check MR Acquisition Type == 3D
        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D,)
        if metadata.mr_acquisition_type.as_deref() != Some("3D") {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check pattern: contains TOF but NOT Neck
        // Python: `.+(TOF)(((?!Neck).)*)$`
        if !is_tof_without_neck(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Check Image Type[0] == "ORIGINAL"
        // Python: `if image_type_tag[0] == "ORIGINAL":`
        if !metadata.is_original() {
            return Ok(ProcessingResult::NotMatched);
        }

        Ok(ProcessingResult::matched(
            MRSeriesRenameEnum::MRA_BRAIN.to_string(),
        ))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&TOF_PATTERN)
    }
}

// ============================================================================
// MRANeckProcessingStrategy
// ============================================================================

/// MRA Neck processing strategy
///
/// Python reference: `MRANeckProcessingStrategy`
/// - Pattern: `.*(TOF).*((Neck+).*)$` (contains both TOF and Neck)
/// - Requires: MR Acquisition Type == 3D
/// - Requires: Image Type[0] == "ORIGINAL"
/// - Output: MRA_NECK
pub struct MraNeckProcessingStrategy;

impl MraNeckProcessingStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MraNeckProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for MraNeckProcessingStrategy {
    fn name(&self) -> &'static str {
        "MRA_NECK"
    }

    fn priority(&self) -> i32 {
        41 // Priority 7 in Python's processing_strategy_list
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check MR Acquisition Type == 3D
        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D,)
        if metadata.mr_acquisition_type.as_deref() != Some("3D") {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check pattern: contains both TOF and Neck
        // Python: `.*(TOF).*((Neck+).*)$`
        if !is_tof_with_neck(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Check Image Type[0] == "ORIGINAL"
        // Python: `if image_type_tag[0] == "ORIGINAL":`
        if !metadata.is_original() {
            return Ok(ProcessingResult::NotMatched);
        }

        Ok(ProcessingResult::matched(
            MRSeriesRenameEnum::MRA_NECK.to_string(),
        ))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&TOF_PATTERN)
    }
}

// ============================================================================
// MRAVRBrainProcessingStrategy
// ============================================================================

/// MRAVR Brain processing strategy (Volume Rendering)
///
/// Python reference: `MRAVRBrainProcessingStrategy`
/// - Pattern: `((?!TOF|Neck).)*(MRA)((?!Neck).)*$` (MRA without TOF or Neck)
/// - Requires: MR Acquisition Type == 3D
/// - No Image Type check required
/// - Output: MRAVR_BRAIN
pub struct MravrBrainProcessingStrategy;

impl MravrBrainProcessingStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MravrBrainProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for MravrBrainProcessingStrategy {
    fn name(&self) -> &'static str {
        "MRAVR_BRAIN"
    }

    fn priority(&self) -> i32 {
        42 // Priority 8 in Python's processing_strategy_list
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check MR Acquisition Type == 3D
        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D,)
        if metadata.mr_acquisition_type.as_deref() != Some("3D") {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check pattern: contains MRA but NOT TOF and NOT Neck
        // Python: `((?!TOF|Neck).)*(MRA)((?!Neck).)*$`
        if !is_mra_without_tof_and_neck(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Note: Python MRAVRBrainProcessingStrategy does NOT check Image Type
        // It returns immediately after pattern match

        Ok(ProcessingResult::matched(
            MRSeriesRenameEnum::MRAVR_BRAIN.to_string(),
        ))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&MRA_PATTERN)
    }
}

// ============================================================================
// MRAVRNeckProcessingStrategy
// ============================================================================

/// MRAVR Neck processing strategy (Volume Rendering)
///
/// Python reference: `MRAVRNeckProcessingStrategy`
/// - Pattern: `((?!TOF).)*(Neck.*MRA)|(MRA.*Neck).*$` (MRA with Neck, without TOF)
/// - Requires: MR Acquisition Type == 3D
/// - No Image Type check required
/// - Output: MRAVR_NECK
pub struct MravrNeckProcessingStrategy;

impl MravrNeckProcessingStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MravrNeckProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for MravrNeckProcessingStrategy {
    fn name(&self) -> &'static str {
        "MRAVR_NECK"
    }

    fn priority(&self) -> i32 {
        43 // Priority 9 in Python's processing_strategy_list
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check MR Acquisition Type == 3D
        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D,)
        if metadata.mr_acquisition_type.as_deref() != Some("3D") {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check pattern: contains MRA and Neck but NOT TOF
        // Python: `((?!TOF).)*(Neck.*MRA)|(MRA.*Neck).*$`
        if !is_mra_with_neck_without_tof(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Note: Python MRAVRNeckProcessingStrategy does NOT check Image Type
        // It returns immediately after pattern match

        Ok(ProcessingResult::matched(
            MRSeriesRenameEnum::MRAVR_NECK.to_string(),
        ))
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&MRA_PATTERN)
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================================================
    // Helper function tests
    // ========================================================================

    #[test]
    fn test_is_tof_without_neck() {
        // Should match: TOF without Neck
        assert!(is_tof_without_neck("3D TOF MRA BRAIN"));
        assert!(is_tof_without_neck("TOF Brain"));
        assert!(is_tof_without_neck("TOF WILLIS"));

        // Should NOT match: TOF with Neck
        assert!(!is_tof_without_neck("TOF Neck"));
        assert!(!is_tof_without_neck("3D TOF MRA Neck"));

        // Should NOT match: No TOF
        assert!(!is_tof_without_neck("MRA Brain"));
        assert!(!is_tof_without_neck("T1 BRAVO"));
    }

    #[test]
    fn test_is_tof_with_neck() {
        // Should match: TOF with Neck
        assert!(is_tof_with_neck("TOF Neck"));
        assert!(is_tof_with_neck("3D TOF MRA Neck"));
        assert!(is_tof_with_neck("TOF Neck Carotid"));

        // Should NOT match: TOF without Neck
        assert!(!is_tof_with_neck("TOF Brain"));
        assert!(!is_tof_with_neck("3D TOF MRA BRAIN"));

        // Should NOT match: Neck without TOF
        assert!(!is_tof_with_neck("MRA Neck"));
    }

    #[test]
    fn test_is_mra_without_tof_and_neck() {
        // Should match: MRA without TOF and Neck
        assert!(is_mra_without_tof_and_neck("MRA Brain"));
        assert!(is_mra_without_tof_and_neck("MRA VR Brain"));
        assert!(is_mra_without_tof_and_neck("3D MRA"));

        // Should NOT match: MRA with TOF
        assert!(!is_mra_without_tof_and_neck("TOF MRA Brain"));
        assert!(!is_mra_without_tof_and_neck("MRA TOF"));

        // Should NOT match: MRA with Neck
        assert!(!is_mra_without_tof_and_neck("MRA Neck"));
        assert!(!is_mra_without_tof_and_neck("Neck MRA"));

        // Should NOT match: No MRA
        assert!(!is_mra_without_tof_and_neck("TOF Brain"));
    }

    #[test]
    fn test_is_mra_with_neck_without_tof() {
        // Should match: MRA with Neck, without TOF
        assert!(is_mra_with_neck_without_tof("MRA Neck"));
        assert!(is_mra_with_neck_without_tof("Neck MRA"));
        assert!(is_mra_with_neck_without_tof("MRA VR Neck"));

        // Should NOT match: MRA with Neck and TOF
        assert!(!is_mra_with_neck_without_tof("TOF MRA Neck"));
        assert!(!is_mra_with_neck_without_tof("MRA TOF Neck"));

        // Should NOT match: MRA without Neck
        assert!(!is_mra_with_neck_without_tof("MRA Brain"));

        // Should NOT match: Neck without MRA
        assert!(!is_mra_with_neck_without_tof("TOF Neck"));
    }

    // ========================================================================
    // Strategy metadata tests
    // ========================================================================

    #[test]
    fn test_mra_brain_strategy_name() {
        let strategy = MraBrainProcessingStrategy::new();
        assert_eq!(strategy.name(), "MRA_BRAIN");
    }

    #[test]
    fn test_mra_neck_strategy_name() {
        let strategy = MraNeckProcessingStrategy::new();
        assert_eq!(strategy.name(), "MRA_NECK");
    }

    #[test]
    fn test_mravr_brain_strategy_name() {
        let strategy = MravrBrainProcessingStrategy::new();
        assert_eq!(strategy.name(), "MRAVR_BRAIN");
    }

    #[test]
    fn test_mravr_neck_strategy_name() {
        let strategy = MravrNeckProcessingStrategy::new();
        assert_eq!(strategy.name(), "MRAVR_NECK");
    }

    #[test]
    fn test_mra_strategies_support_mr_only() {
        let brain = MraBrainProcessingStrategy::new();
        let neck = MraNeckProcessingStrategy::new();
        let vr_brain = MravrBrainProcessingStrategy::new();
        let vr_neck = MravrNeckProcessingStrategy::new();

        for strategy in [
            &brain as &dyn ProcessingStrategy,
            &neck,
            &vr_brain,
            &vr_neck,
        ] {
            assert!(strategy.supports_modality("MR"));
            assert!(strategy.supports_modality("mr"));
            assert!(!strategy.supports_modality("CT"));
        }
    }

    // ========================================================================
    // MRABrain process tests
    // ========================================================================

    #[test]
    fn test_mra_brain_matches_tof_brain_original_3d() {
        let strategy = MraBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("3D TOF MRA BRAIN".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string(), "PRIMARY".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::Matched { .. }));
        if let ProcessingResult::Matched { series_name, .. } = result {
            assert_eq!(series_name, "MRA_BRAIN");
        }
    }

    #[test]
    fn test_mra_brain_rejects_tof_neck() {
        let strategy = MraBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("3D TOF MRA Neck".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    #[test]
    fn test_mra_brain_rejects_2d() {
        let strategy = MraBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("TOF Brain".to_string());
        metadata.mr_acquisition_type = Some("2D".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    #[test]
    fn test_mra_brain_rejects_derived() {
        let strategy = MraBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("TOF Brain".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.image_type = vec!["DERIVED".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    // ========================================================================
    // MRANeck process tests
    // ========================================================================

    #[test]
    fn test_mra_neck_matches_tof_neck_original_3d() {
        let strategy = MraNeckProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("3D TOF MRA Neck".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string(), "PRIMARY".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::Matched { .. }));
        if let ProcessingResult::Matched { series_name, .. } = result {
            assert_eq!(series_name, "MRA_NECK");
        }
    }

    #[test]
    fn test_mra_neck_rejects_tof_brain() {
        let strategy = MraNeckProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("TOF Brain".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    // ========================================================================
    // MRAVRBrain process tests
    // ========================================================================

    #[test]
    fn test_mravr_brain_matches_mra_without_tof_neck() {
        let strategy = MravrBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("MRA Brain VR".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        // Note: No image_type check for MRAVR strategies

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::Matched { .. }));
        if let ProcessingResult::Matched { series_name, .. } = result {
            assert_eq!(series_name, "MRAVR_BRAIN");
        }
    }

    #[test]
    fn test_mravr_brain_rejects_tof() {
        let strategy = MravrBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("TOF MRA Brain".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    #[test]
    fn test_mravr_brain_rejects_neck() {
        let strategy = MravrBrainProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("MRA Neck".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    // ========================================================================
    // MRAVRNeck process tests
    // ========================================================================

    #[test]
    fn test_mravr_neck_matches_mra_neck_without_tof() {
        let strategy = MravrNeckProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("MRA Neck VR".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());
        // Note: No image_type check for MRAVR strategies

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::Matched { .. }));
        if let ProcessingResult::Matched { series_name, .. } = result {
            assert_eq!(series_name, "MRAVR_NECK");
        }
    }

    #[test]
    fn test_mravr_neck_rejects_tof() {
        let strategy = MravrNeckProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("TOF MRA Neck".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    #[test]
    fn test_mravr_neck_rejects_no_neck() {
        let strategy = MravrNeckProcessingStrategy::new();
        let mut metadata = DicomMetadata::default();
        metadata.series_description = Some("MRA Brain".to_string());
        metadata.mr_acquisition_type = Some("3D".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(matches!(result, ProcessingResult::NotMatched));
    }

    // ========================================================================
    // Priority order tests (matching Python's processing_strategy_list order)
    // ========================================================================

    #[test]
    fn test_mra_strategy_priority_order() {
        let brain = MraBrainProcessingStrategy::new();
        let neck = MraNeckProcessingStrategy::new();
        let vr_brain = MravrBrainProcessingStrategy::new();
        let vr_neck = MravrNeckProcessingStrategy::new();

        // Python order: MRABrain(6) < MRANeck(7) < MRAVRBrain(8) < MRAVRNeck(9)
        assert!(brain.priority() < neck.priority());
        assert!(neck.priority() < vr_brain.priority());
        assert!(vr_brain.priority() < vr_neck.priority());
    }
}
