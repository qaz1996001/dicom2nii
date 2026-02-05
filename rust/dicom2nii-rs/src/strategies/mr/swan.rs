//! SWAN (Susceptibility Weighted Angiography) series processing strategy
//!
//! This module implements the strategy for identifying SWAN/SWI MRI series
//! including standard SWAN, mIP, PHASE, and enhanced (eSWAN) variants.
//!
//! Python logic reference (dicom_rename_mr.py:273-549):
//! - SWAN: Uses set matching with {SWAN}, {SWAN, mIP}, {SWAN, SWANPHASE}
//! - eSWAN: Uses set matching with {eSWAN, ORIGINAL}, {eSWAN, mIP}

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashSet;

lazy_static! {
    /// Pattern for SWAN series description (excludes eSWAN)
    /// Python: re.compile(".*(?<!e)(SWAN).*", re.IGNORECASE)
    /// Note: Rust regex doesn't support lookbehind, so we check separately
    static ref SWAN_PATTERN: Regex = Regex::new(r"(?i).*(SWAN).*").unwrap();

    /// Pattern for eSWAN (enhanced SWAN) - must be checked separately
    static ref ESWAN_PATTERN: Regex = Regex::new(r"(?i).*eSWAN.*").unwrap();
}

/// Series group types for set matching
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(clippy::upper_case_acronyms)]
enum SeriesGroup {
    Swan,
    ESwan,
    Mip,
    SwanPhase,
    Original,
}

/// SWAN series processing strategy
///
/// Python logic (dicom_rename_mr.py:273-409):
/// 1. Match series_description with `.*(?<!e)(SWAN).*` (exclude eSWAN)
/// 2. Build series_group_set from:
///    - get_swan(): pulse_sequence_name (0x19,0x109C) == "SWAN"
///    - get_mIP(): image_type[-1] == "MIN IP" && instance_creation_time exists
///    - get_mag(): private tag (0x43,0x102F) == 1 → SWANPHASE
/// 3. Set matching:
///    - {SWAN} → SWAN
///    - {SWAN, mIP} → SWANmIP
///    - {SWAN, SWANPHASE} → SWANPHASE
pub struct SwanProcessingStrategy;

impl SwanProcessingStrategy {
    /// Create a new SWAN processing strategy
    pub fn new() -> Self {
        Self
    }

    /// Check if pulse_sequence_name matches "SWAN"
    /// Python: get_swan() in SWANProcessingStrategy
    fn is_swan_sequence(metadata: &DicomMetadata) -> bool {
        metadata
            .pulse_sequence_name
            .as_ref()
            .map(|s| s.to_uppercase() == "SWAN")
            .unwrap_or(false)
    }

    /// Check if image_type[-1] == "MIN IP" and instance_creation_time exists
    /// Python: get_mIP() in SWANProcessingStrategy
    fn is_mip(metadata: &DicomMetadata) -> bool {
        if metadata.instance_creation_time.is_none() {
            return false;
        }
        metadata
            .image_type
            .last()
            .map(|s| s == "MIN IP")
            .unwrap_or(false)
    }

    /// Check if private tag (0x43, 0x102F) == 1 for SWANPHASE
    /// Python: get_mag() in SWANProcessingStrategy (misleading name, checks for PHASE)
    fn is_swan_phase(metadata: &DicomMetadata) -> bool {
        metadata.swan_phase_tag == Some(1)
    }

    /// Build the series group set and match to enum
    fn classify_swan(metadata: &DicomMetadata) -> Option<MRSeriesRenameEnum> {
        let mut groups = HashSet::new();

        // get_swan
        if Self::is_swan_sequence(metadata) {
            groups.insert(SeriesGroup::Swan);
        }

        // get_mIP
        if Self::is_mip(metadata) {
            groups.insert(SeriesGroup::Mip);
        }

        // get_mag (PHASE detection)
        if Self::is_swan_phase(metadata) {
            groups.insert(SeriesGroup::SwanPhase);
        }

        // Set matching per Python logic
        // {SWAN} → MRSeriesRenameEnum::SWAN
        // {SWAN, mIP} → MRSeriesRenameEnum::SWANmIP
        // {SWAN, SWANPHASE} → MRSeriesRenameEnum::SWANPHASE
        let swan_only: HashSet<_> = [SeriesGroup::Swan].into_iter().collect();
        let swan_mip: HashSet<_> = [SeriesGroup::Swan, SeriesGroup::Mip].into_iter().collect();
        let swan_phase: HashSet<_> = [SeriesGroup::Swan, SeriesGroup::SwanPhase]
            .into_iter()
            .collect();

        if groups == swan_only {
            Some(MRSeriesRenameEnum::SWAN)
        } else if groups == swan_mip {
            Some(MRSeriesRenameEnum::SWANmIP)
        } else if groups == swan_phase {
            Some(MRSeriesRenameEnum::SWANPHASE)
        } else {
            None
        }
    }
}

impl Default for SwanProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for SwanProcessingStrategy {
    fn name(&self) -> &'static str {
        "SWAN"
    }

    fn priority(&self) -> i32 {
        35 // Between DWI (30) and T1/T2 (50)
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check MR Acquisition Type == 3D (Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D,))
        if metadata.mr_acquisition_type.as_deref() != Some("3D") {
            return Ok(ProcessingResult::NotMatched);
        }

        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Must match SWAN pattern but NOT be eSWAN
        // Python: `.*(?<!e)(SWAN).*` - lookbehind not supported in Rust regex
        if !SWAN_PATTERN.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Exclude eSWAN (handled by ESWANProcessingStrategy)
        if ESWAN_PATTERN.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify using set matching
        match Self::classify_swan(metadata) {
            Some(series) => Ok(ProcessingResult::matched(series.to_string())),
            None => Ok(ProcessingResult::NotMatched),
        }
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&SWAN_PATTERN)
    }
}

/// eSWAN series processing strategy
///
/// Python logic (dicom_rename_mr.py:412-549):
/// 1. Match series_description with `.*(SWAN).*` (includes eSWAN)
/// 2. Build series_group_set from:
///    - get_eswan(): pulse_sequence_name (0x19,0x109C) == "eSWAN"
///    - get_mIP(): image_type[-1] == "MIN IP" or "REFORMATTED" && instance_creation_time exists
///    - get_original(): image_type[0] == "ORIGINAL"
/// 3. Set matching:
///    - {eSWAN, ORIGINAL} → eSWAN
///    - {eSWAN, mIP} → eSWANmIP
pub struct ESwanProcessingStrategy;

impl ESwanProcessingStrategy {
    /// Create a new eSWAN processing strategy
    pub fn new() -> Self {
        Self
    }

    /// Check if pulse_sequence_name matches "eSWAN"
    /// Python: get_eswan() in ESWANProcessingStrategy
    fn is_eswan_sequence(metadata: &DicomMetadata) -> bool {
        metadata
            .pulse_sequence_name
            .as_ref()
            .map(|s| s.to_uppercase() == "ESWAN")
            .unwrap_or(false)
    }

    /// Check if image_type[-1] == "MIN IP" or "REFORMATTED" and instance_creation_time exists
    /// Python: get_mIP() in ESWANProcessingStrategy (slightly different from SWAN version)
    fn is_mip(metadata: &DicomMetadata) -> bool {
        if metadata.instance_creation_time.is_none() {
            return false;
        }
        metadata
            .image_type
            .last()
            .map(|s| s == "MIN IP" || s == "REFORMATTED")
            .unwrap_or(false)
    }

    /// Check if image_type[0] == "ORIGINAL"
    /// Python: get_original() in ESWANProcessingStrategy
    fn is_original(metadata: &DicomMetadata) -> bool {
        metadata
            .image_type
            .first()
            .map(|s| s == "ORIGINAL")
            .unwrap_or(false)
    }

    /// Build the series group set and match to enum
    fn classify_eswan(metadata: &DicomMetadata) -> Option<MRSeriesRenameEnum> {
        let mut groups = HashSet::new();

        // get_eswan
        if Self::is_eswan_sequence(metadata) {
            groups.insert(SeriesGroup::ESwan);
        }

        // get_mIP (eSWAN version)
        if Self::is_mip(metadata) {
            groups.insert(SeriesGroup::Mip);
        }

        // get_original
        if Self::is_original(metadata) {
            groups.insert(SeriesGroup::Original);
        }

        // Set matching per Python logic
        // {eSWAN, ORIGINAL} → MRSeriesRenameEnum::eSWAN
        // {eSWAN, mIP} → MRSeriesRenameEnum::eSWANmIP
        let eswan_original: HashSet<_> = [SeriesGroup::ESwan, SeriesGroup::Original]
            .into_iter()
            .collect();
        let eswan_mip: HashSet<_> = [SeriesGroup::ESwan, SeriesGroup::Mip].into_iter().collect();

        if groups == eswan_original {
            Some(MRSeriesRenameEnum::ESWAN)
        } else if groups == eswan_mip {
            Some(MRSeriesRenameEnum::ESWANmIP)
        } else {
            None
        }
    }
}

impl Default for ESwanProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for ESwanProcessingStrategy {
    fn name(&self) -> &'static str {
        "eSWAN"
    }

    fn priority(&self) -> i32 {
        34 // Slightly higher priority than SWAN to check first
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Check MR Acquisition Type == 3D (Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_3D,))
        if metadata.mr_acquisition_type.as_deref() != Some("3D") {
            return Ok(ProcessingResult::NotMatched);
        }

        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Must match SWAN pattern (eSWAN contains SWAN)
        if !SWAN_PATTERN.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Classify using set matching
        match Self::classify_eswan(metadata) {
            Some(series) => Ok(ProcessingResult::matched(series.to_string())),
            None => Ok(ProcessingResult::NotMatched),
        }
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&ESWAN_PATTERN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_metadata() -> DicomMetadata {
        DicomMetadata::default()
    }

    #[test]
    fn test_swan_pattern() {
        assert!(SWAN_PATTERN.is_match("SWAN"));
        assert!(SWAN_PATTERN.is_match("AX SWAN"));
        assert!(SWAN_PATTERN.is_match("eSWAN")); // Pattern matches, but eSWAN is excluded in process()
        assert!(!SWAN_PATTERN.is_match("T1 BRAVO"));
    }

    #[test]
    fn test_eswan_pattern() {
        assert!(ESWAN_PATTERN.is_match("eSWAN"));
        assert!(ESWAN_PATTERN.is_match("eSWAN mIP"));
        assert!(ESWAN_PATTERN.is_match("3D eSWAN"));
        assert!(!ESWAN_PATTERN.is_match("SWAN"));
    }

    #[test]
    fn test_swan_classification() {
        let strategy = SwanProcessingStrategy::new();

        // SWAN only: pulse_sequence_name = "SWAN", no mIP, no PHASE
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.series_description = Some("AX SWAN".to_string());
        metadata.pulse_sequence_name = Some("SWAN".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("SWAN"));
    }

    #[test]
    fn test_swan_rejects_2d_acquisition() {
        let strategy = SwanProcessingStrategy::new();

        // SWAN with 2D acquisition type should NOT match
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("2D".to_string());
        metadata.series_description = Some("AX SWAN".to_string());
        metadata.pulse_sequence_name = Some("SWAN".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_swan_mip_classification() {
        let strategy = SwanProcessingStrategy::new();

        // SWANmIP: pulse_sequence_name = "SWAN" + image_type[-1] = "MIN IP"
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.series_description = Some("AX SWAN mIP".to_string());
        metadata.pulse_sequence_name = Some("SWAN".to_string());
        metadata.instance_creation_time = Some("120000".to_string());
        metadata.image_type = vec![
            "ORIGINAL".to_string(),
            "PRIMARY".to_string(),
            "MIN IP".to_string(),
        ];

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("SWANmIP"));
    }

    #[test]
    fn test_swan_phase_classification() {
        let strategy = SwanProcessingStrategy::new();

        // SWANPHASE: pulse_sequence_name = "SWAN" + swan_phase_tag = 1
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.series_description = Some("AX SWAN PHASE".to_string());
        metadata.pulse_sequence_name = Some("SWAN".to_string());
        metadata.swan_phase_tag = Some(1);

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("SWANPHASE"));
    }

    #[test]
    fn test_eswan_excludes_from_swan_strategy() {
        let strategy = SwanProcessingStrategy::new();

        // eSWAN should not be processed by SWAN strategy
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.series_description = Some("eSWAN".to_string());
        metadata.pulse_sequence_name = Some("eSWAN".to_string());

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_eswan_classification() {
        let strategy = ESwanProcessingStrategy::new();

        // eSWAN: pulse_sequence_name = "eSWAN" + image_type[0] = "ORIGINAL"
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.series_description = Some("eSWAN".to_string());
        metadata.pulse_sequence_name = Some("eSWAN".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string(), "PRIMARY".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("eSWAN"));
    }

    #[test]
    fn test_eswan_rejects_2d_acquisition() {
        let strategy = ESwanProcessingStrategy::new();

        // eSWAN with 2D acquisition type should NOT match
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("2D".to_string());
        metadata.series_description = Some("eSWAN".to_string());
        metadata.pulse_sequence_name = Some("eSWAN".to_string());
        metadata.image_type = vec!["ORIGINAL".to_string(), "PRIMARY".to_string()];

        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_eswan_mip_classification() {
        let strategy = ESwanProcessingStrategy::new();

        // eSWANmIP: pulse_sequence_name = "eSWAN" + image_type[-1] = "MIN IP" or "REFORMATTED"
        let mut metadata = create_metadata();
        metadata.mr_acquisition_type = Some("3D".to_string());
        metadata.series_description = Some("eSWAN mIP".to_string());
        metadata.pulse_sequence_name = Some("eSWAN".to_string());
        metadata.instance_creation_time = Some("120000".to_string());
        metadata.image_type = vec![
            "DERIVED".to_string(),
            "SECONDARY".to_string(),
            "MIN IP".to_string(),
        ];

        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("eSWANmIP"));
    }

    #[test]
    fn test_swan_strategy_priority() {
        let strategy = SwanProcessingStrategy::new();
        assert_eq!(strategy.priority(), 35);
    }

    #[test]
    fn test_eswan_strategy_priority() {
        let strategy = ESwanProcessingStrategy::new();
        assert_eq!(strategy.priority(), 34);
    }

    #[test]
    fn test_swan_supports_modality() {
        let strategy = SwanProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }
}
