//! T1-weighted series processing strategy
//!
//! This module implements the strategy for identifying T1-weighted MRI series
//! including variants: T1, T1CE, T1FLAIR, T1CUBE, T1BRAVO, etc.

use crate::config::{ContrastEnum, ImageOrientationEnum, MRAcquisitionType, T1SeriesRenameEnum};
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashMap;

lazy_static! {
    /// Pattern for T1 3D series description - matches T1, AX, COR, SAG (very broad)
    /// This matches the Python logic: re.compile(".*(T1|AX|COR|SAG).*", re.IGNORECASE)
    static ref T1_3D_PATTERN: Regex = Regex::new(r"(?i).*(T1|AX|COR|SAG).*").unwrap();

    /// Pattern for T1 2D series description - only matches T1
    /// This matches the Python logic: re.compile(".*(T1).*", re.IGNORECASE)
    static ref T1_2D_PATTERN: Regex = Regex::new(r"(?i).*(T1).*").unwrap();

    /// 2D T1 series mapping
    static ref T1_2D_MAP: HashMap<T1Key, T1SeriesRenameEnum> = {
        let mut m = HashMap::new();
        // Basic T1
        m.insert(T1Key::new(false, false, false, ImageOrientationEnum::AXI, ContrastEnum::NE), T1SeriesRenameEnum::T1_AXI);
        m.insert(T1Key::new(false, false, false, ImageOrientationEnum::SAG, ContrastEnum::NE), T1SeriesRenameEnum::T1_SAG);
        m.insert(T1Key::new(false, false, false, ImageOrientationEnum::COR, ContrastEnum::NE), T1SeriesRenameEnum::T1_COR);

        // T1 CE
        m.insert(T1Key::new(false, false, false, ImageOrientationEnum::AXI, ContrastEnum::CE), T1SeriesRenameEnum::T1CE_AXI);
        m.insert(T1Key::new(false, false, false, ImageOrientationEnum::SAG, ContrastEnum::CE), T1SeriesRenameEnum::T1CE_SAG);
        m.insert(T1Key::new(false, false, false, ImageOrientationEnum::COR, ContrastEnum::CE), T1SeriesRenameEnum::T1CE_COR);

        // T1 FLAIR
        m.insert(T1Key::new(true, false, false, ImageOrientationEnum::AXI, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIR_AXI);
        m.insert(T1Key::new(true, false, false, ImageOrientationEnum::SAG, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIR_SAG);
        m.insert(T1Key::new(true, false, false, ImageOrientationEnum::COR, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIR_COR);

        // T1 FLAIR CE
        m.insert(T1Key::new(true, false, false, ImageOrientationEnum::AXI, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCE_AXI);
        m.insert(T1Key::new(true, false, false, ImageOrientationEnum::SAG, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCE_SAG);
        m.insert(T1Key::new(true, false, false, ImageOrientationEnum::COR, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCE_COR);
        m
    };

    /// 3D T1 series mapping (original)
    static ref T1_3D_ORIGINAL_MAP: HashMap<T1Key, T1SeriesRenameEnum> = {
        let mut m = HashMap::new();
        // T1 CUBE
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::AXI, ContrastEnum::NE), T1SeriesRenameEnum::T1CUBE_AXI);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::SAG, ContrastEnum::NE), T1SeriesRenameEnum::T1CUBE_SAG);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::COR, ContrastEnum::NE), T1SeriesRenameEnum::T1CUBE_COR);

        // T1 CUBE CE
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::AXI, ContrastEnum::CE), T1SeriesRenameEnum::T1CUBECE_AXI);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::SAG, ContrastEnum::CE), T1SeriesRenameEnum::T1CUBECE_SAG);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::COR, ContrastEnum::CE), T1SeriesRenameEnum::T1CUBECE_COR);

        // T1 FLAIR CUBE
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::AXI, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIRCUBE_AXI);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::SAG, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIRCUBE_SAG);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::COR, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIRCUBE_COR);

        // T1 FLAIR CUBE CE
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::AXI, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCUBECE_AXI);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::SAG, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCUBECE_SAG);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::COR, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCUBECE_COR);

        // T1 BRAVO
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::AXI, ContrastEnum::NE), T1SeriesRenameEnum::T1BRAVO_AXI);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::SAG, ContrastEnum::NE), T1SeriesRenameEnum::T1BRAVO_SAG);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::COR, ContrastEnum::NE), T1SeriesRenameEnum::T1BRAVO_COR);

        // T1 BRAVO CE
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::AXI, ContrastEnum::CE), T1SeriesRenameEnum::T1BRAVOCE_AXI);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::SAG, ContrastEnum::CE), T1SeriesRenameEnum::T1BRAVOCE_SAG);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::COR, ContrastEnum::CE), T1SeriesRenameEnum::T1BRAVOCE_COR);
        m
    };

    /// 3D T1 series mapping (reformatted)
    static ref T1_3D_REFORMATTED_MAP: HashMap<T1Key, T1SeriesRenameEnum> = {
        let mut m = HashMap::new();
        // T1 CUBE reformatted
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::AXIr, ContrastEnum::NE), T1SeriesRenameEnum::T1CUBE_AXIr);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::SAGr, ContrastEnum::NE), T1SeriesRenameEnum::T1CUBE_SAGr);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::CORr, ContrastEnum::NE), T1SeriesRenameEnum::T1CUBE_CORr);

        // T1 CUBE CE reformatted
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::AXIr, ContrastEnum::CE), T1SeriesRenameEnum::T1CUBECE_AXIr);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::SAGr, ContrastEnum::CE), T1SeriesRenameEnum::T1CUBECE_SAGr);
        m.insert(T1Key::new(false, true, false, ImageOrientationEnum::CORr, ContrastEnum::CE), T1SeriesRenameEnum::T1CUBECE_CORr);

        // T1 FLAIR CUBE reformatted
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::AXIr, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIRCUBE_AXIr);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::SAGr, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIRCUBE_SAGr);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::CORr, ContrastEnum::NE), T1SeriesRenameEnum::T1FLAIRCUBE_CORr);

        // T1 FLAIR CUBE CE reformatted
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::AXIr, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCUBECE_AXIr);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::SAGr, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCUBECE_SAGr);
        m.insert(T1Key::new(true, true, false, ImageOrientationEnum::CORr, ContrastEnum::CE), T1SeriesRenameEnum::T1FLAIRCUBECE_CORr);

        // T1 BRAVO reformatted
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::AXIr, ContrastEnum::NE), T1SeriesRenameEnum::T1BRAVO_AXIr);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::SAGr, ContrastEnum::NE), T1SeriesRenameEnum::T1BRAVO_SAGr);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::CORr, ContrastEnum::NE), T1SeriesRenameEnum::T1BRAVO_CORr);

        // T1 BRAVO CE reformatted
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::AXIr, ContrastEnum::CE), T1SeriesRenameEnum::T1BRAVOCE_AXIr);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::SAGr, ContrastEnum::CE), T1SeriesRenameEnum::T1BRAVOCE_SAGr);
        m.insert(T1Key::new(false, false, true, ImageOrientationEnum::CORr, ContrastEnum::CE), T1SeriesRenameEnum::T1BRAVOCE_CORr);
        m
    };
}

/// Key for T1 series lookup
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct T1Key {
    is_flair: bool,
    is_cube: bool,
    is_bravo: bool,
    orientation: ImageOrientationEnum,
    contrast: ContrastEnum,
}

impl T1Key {
    fn new(
        is_flair: bool,
        is_cube: bool,
        is_bravo: bool,
        orientation: ImageOrientationEnum,
        contrast: ContrastEnum,
    ) -> Self {
        Self {
            is_flair,
            is_cube,
            is_bravo,
            orientation,
            contrast,
        }
    }
}

/// T1-weighted series processing strategy
pub struct T1ProcessingStrategy {
    pattern_3d: Regex,
    pattern_2d: Regex,
}

impl T1ProcessingStrategy {
    /// Create a new T1 processing strategy
    pub fn new() -> Self {
        Self {
            pattern_3d: T1_3D_PATTERN.clone(),
            pattern_2d: T1_2D_PATTERN.clone(),
        }
    }
}

impl Default for T1ProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for T1ProcessingStrategy {
    fn name(&self) -> &'static str {
        "T1"
    }

    fn priority(&self) -> i32 {
        50 // Medium priority
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        use tracing::debug;

        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Get acquisition type first (determines which pattern to use)
        let acq_type = metadata.get_acquisition_type();

        // Check pattern based on acquisition type (matches Python logic)
        // 3D: ".*(T1|AX|COR|SAG).*" (very broad)
        // 2D: ".*(T1).*" (only T1)
        let pattern_matches = match acq_type {
            Some(MRAcquisitionType::Type3D) => self.pattern_3d.is_match(series_desc),
            Some(MRAcquisitionType::Type2D) => self.pattern_2d.is_match(series_desc),
            None => {
                // If unknown, try 3D pattern first (broader)
                self.pattern_3d.is_match(series_desc)
            }
        };

        if !pattern_matches {
            debug!(
                "T1: pattern not matched for '{}' (acq_type={:?})",
                series_desc, acq_type
            );
            return Ok(ProcessingResult::NotMatched);
        }

        // Get image orientation (with reformatted detection via ImageType)
        let orientation = metadata
            .get_orientation()
            .unwrap_or(ImageOrientationEnum::AXI);

        // Get contrast status
        let contrast = metadata.get_contrast();

        // Check sequence type from pulse_sequence_name (private GE tag 0x19,0x109C)
        // This matches Python logic in get_flair(), get_cube(), get_bravo()
        let is_flair = metadata.is_t1_flair();
        let is_cube = metadata.is_cube();
        let is_bravo = metadata.is_bravo();

        debug!(
            "T1: series_desc='{}', orientation={:?}, contrast={:?}, is_flair={}, is_cube={}, is_bravo={}, acq_type={:?}",
            series_desc, orientation, contrast, is_flair, is_cube, is_bravo, acq_type
        );

        // Build lookup key
        let key = T1Key::new(is_flair, is_cube, is_bravo, orientation, contrast);

        // Look up in appropriate map based on acquisition type
        let series = match acq_type {
            Some(MRAcquisitionType::Type2D) => T1_2D_MAP.get(&key),
            Some(MRAcquisitionType::Type3D) => {
                if orientation.is_reformatted() {
                    T1_3D_REFORMATTED_MAP.get(&key)
                } else {
                    T1_3D_ORIGINAL_MAP.get(&key)
                }
            }
            None => {
                // Try 3D first, then 2D (matches Python fallback behavior)
                T1_3D_ORIGINAL_MAP
                    .get(&key)
                    .or_else(|| T1_3D_REFORMATTED_MAP.get(&key))
                    .or_else(|| T1_2D_MAP.get(&key))
            }
        };

        match series {
            Some(s) => {
                debug!("T1: matched -> {}", s);
                Ok(ProcessingResult::matched(s.to_string()))
            }
            None => {
                debug!(
                    "T1: no exact match for key {:?}, returning NotMatched",
                    key
                );
                // Unlike before, return NotMatched if no exact match found
                // This is more conservative and matches Python behavior
                Ok(ProcessingResult::NotMatched)
            }
        }
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&self.pattern_3d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_t1_key_hash() {
        let key1 = T1Key::new(
            false,
            false,
            false,
            ImageOrientationEnum::AXI,
            ContrastEnum::NE,
        );
        let key2 = T1Key::new(
            false,
            false,
            false,
            ImageOrientationEnum::AXI,
            ContrastEnum::NE,
        );
        assert_eq!(key1, key2);
    }

    #[test]
    fn test_t1_3d_pattern() {
        // 3D pattern is very broad: matches T1, AX, COR, SAG
        assert!(T1_3D_PATTERN.is_match("AX T1"));
        assert!(T1_3D_PATTERN.is_match("T1 BRAVO"));
        assert!(T1_3D_PATTERN.is_match("SAG T1 FLAIR"));
        assert!(T1_3D_PATTERN.is_match("Ax FSPGR 3D")); // Matches "Ax"
        assert!(T1_3D_PATTERN.is_match("COR FLAIR")); // Matches "COR"
        assert!(!T1_3D_PATTERN.is_match("DWI")); // No T1/AX/COR/SAG
        assert!(!T1_3D_PATTERN.is_match("SWAN")); // No T1/AX/COR/SAG
    }

    #[test]
    fn test_t1_2d_pattern() {
        // 2D pattern is strict: only matches T1
        assert!(T1_2D_PATTERN.is_match("AX T1"));
        assert!(T1_2D_PATTERN.is_match("T1 FLAIR"));
        assert!(!T1_2D_PATTERN.is_match("Ax FSPGR 3D")); // No T1
        assert!(!T1_2D_PATTERN.is_match("COR FLAIR")); // No T1
        assert!(!T1_2D_PATTERN.is_match("DWI"));
    }
}
