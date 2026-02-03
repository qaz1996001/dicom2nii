//! SWAN (Susceptibility Weighted Angiography) series processing strategy
//!
//! This module implements the strategy for identifying SWAN/SWI MRI series
//! including standard SWAN, mIP, PHASE, and enhanced (eSWAN) variants.

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for SWAN/SWI series description (case insensitive)
    /// Matches: SWAN, SWI, eSWAN
    static ref SWAN_PATTERN: Regex = Regex::new(r"(?i).*(SWAN|SWI|eSWAN).*").unwrap();

    /// Pattern for eSWAN (enhanced SWAN) - must be checked first
    static ref ESWAN_PATTERN: Regex = Regex::new(r"(?i).*eSWAN.*").unwrap();

    /// Pattern for mIP (Minimum Intensity Projection)
    static ref MIP_PATTERN: Regex = Regex::new(r"(?i).*(mIP|MIP).*").unwrap();

    /// Pattern for PHASE images
    static ref PHASE_PATTERN: Regex = Regex::new(r"(?i).*PHASE.*").unwrap();

    /// Pattern for magnitude images
    static ref MAG_PATTERN: Regex = Regex::new(r"(?i).*(MAG|MAGNITUDE).*").unwrap();
}

/// SWAN series processing strategy
pub struct SwanProcessingStrategy {
    pattern: Regex,
}

impl SwanProcessingStrategy {
    /// Create a new SWAN processing strategy
    pub fn new() -> Self {
        Self {
            pattern: SWAN_PATTERN.clone(),
        }
    }

    /// Determine the SWAN series name based on description
    fn get_swan_series_name(&self, series_desc: &str) -> MRSeriesRenameEnum {
        let is_eswan = ESWAN_PATTERN.is_match(series_desc);
        let is_mip = MIP_PATTERN.is_match(series_desc);
        let is_phase = PHASE_PATTERN.is_match(series_desc);
        let is_mag = MAG_PATTERN.is_match(series_desc);

        if is_eswan {
            // eSWAN variants
            if is_mip {
                MRSeriesRenameEnum::ESWANmIP
            } else if is_mag {
                MRSeriesRenameEnum::ESWANmag
            } else {
                MRSeriesRenameEnum::ESWAN
            }
        } else {
            // Standard SWAN variants
            if is_mip {
                MRSeriesRenameEnum::SWANmIP
            } else if is_phase {
                MRSeriesRenameEnum::SWANPHASE
            } else {
                MRSeriesRenameEnum::SWAN
            }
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
        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check if this matches SWAN pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get the series name based on description analysis
        let series = self.get_swan_series_name(series_desc);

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
    fn test_swan_pattern() {
        assert!(SWAN_PATTERN.is_match("SWAN"));
        assert!(SWAN_PATTERN.is_match("AX SWAN"));
        assert!(SWAN_PATTERN.is_match("SWI"));
        assert!(SWAN_PATTERN.is_match("3D SWI"));
        assert!(SWAN_PATTERN.is_match("eSWAN"));
        assert!(SWAN_PATTERN.is_match("eSWAN_mIP"));
        assert!(!SWAN_PATTERN.is_match("T1 BRAVO"));
        assert!(!SWAN_PATTERN.is_match("DWI"));
    }

    #[test]
    fn test_eswan_pattern() {
        assert!(ESWAN_PATTERN.is_match("eSWAN"));
        assert!(ESWAN_PATTERN.is_match("eSWAN mIP"));
        assert!(ESWAN_PATTERN.is_match("3D eSWAN"));
        assert!(!ESWAN_PATTERN.is_match("SWAN"));
        assert!(!ESWAN_PATTERN.is_match("SWI"));
    }

    #[test]
    fn test_mip_pattern() {
        assert!(MIP_PATTERN.is_match("mIP"));
        assert!(MIP_PATTERN.is_match("MIP"));
        assert!(MIP_PATTERN.is_match("SWAN mIP"));
        assert!(MIP_PATTERN.is_match("eSWAN_mIP"));
        assert!(!MIP_PATTERN.is_match("SWAN"));
    }

    #[test]
    fn test_phase_pattern() {
        assert!(PHASE_PATTERN.is_match("PHASE"));
        assert!(PHASE_PATTERN.is_match("SWAN PHASE"));
        assert!(PHASE_PATTERN.is_match("SWI_PHASE"));
        assert!(!PHASE_PATTERN.is_match("SWAN"));
    }

    #[test]
    fn test_mag_pattern() {
        assert!(MAG_PATTERN.is_match("MAG"));
        assert!(MAG_PATTERN.is_match("MAGNITUDE"));
        assert!(MAG_PATTERN.is_match("eSWAN MAG"));
        assert!(!MAG_PATTERN.is_match("SWAN"));
    }

    #[test]
    fn test_swan_series_classification() {
        let strategy = SwanProcessingStrategy::new();

        // Standard SWAN
        assert_eq!(
            strategy.get_swan_series_name("AX SWAN"),
            MRSeriesRenameEnum::SWAN
        );
        assert_eq!(
            strategy.get_swan_series_name("3D SWI"),
            MRSeriesRenameEnum::SWAN
        );

        // SWAN mIP
        assert_eq!(
            strategy.get_swan_series_name("SWAN mIP"),
            MRSeriesRenameEnum::SWANmIP
        );
        assert_eq!(
            strategy.get_swan_series_name("SWI MIP"),
            MRSeriesRenameEnum::SWANmIP
        );

        // SWAN PHASE
        assert_eq!(
            strategy.get_swan_series_name("SWAN PHASE"),
            MRSeriesRenameEnum::SWANPHASE
        );
        assert_eq!(
            strategy.get_swan_series_name("SWI_PHASE"),
            MRSeriesRenameEnum::SWANPHASE
        );

        // eSWAN
        assert_eq!(
            strategy.get_swan_series_name("eSWAN"),
            MRSeriesRenameEnum::ESWAN
        );
        assert_eq!(
            strategy.get_swan_series_name("3D eSWAN"),
            MRSeriesRenameEnum::ESWAN
        );

        // eSWAN mIP
        assert_eq!(
            strategy.get_swan_series_name("eSWAN mIP"),
            MRSeriesRenameEnum::ESWANmIP
        );
        assert_eq!(
            strategy.get_swan_series_name("eSWAN_mIP"),
            MRSeriesRenameEnum::ESWANmIP
        );

        // eSWAN magnitude
        assert_eq!(
            strategy.get_swan_series_name("eSWAN MAG"),
            MRSeriesRenameEnum::ESWANmag
        );
        assert_eq!(
            strategy.get_swan_series_name("eSWAN MAGNITUDE"),
            MRSeriesRenameEnum::ESWANmag
        );
    }

    #[test]
    fn test_swan_strategy_priority() {
        let strategy = SwanProcessingStrategy::new();
        assert_eq!(strategy.priority(), 35);
    }

    #[test]
    fn test_swan_supports_modality() {
        let strategy = SwanProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }
}
