//! T2-weighted series processing strategy
//!
//! This module implements the strategy for identifying T2-weighted MRI series
//! including variants: T2, T2CE, T2FLAIR, T2CUBE, T2FLAIRCUBE, etc.
//!
//! Python reference: dicom_rename_mr.py:1276-1280
//! FLAIR detection: Check series_description for "FLAIR" pattern first,
//! then fall back to TR/TE threshold method.

use crate::config::{ContrastEnum, ImageOrientationEnum, MRAcquisitionType, T2SeriesRenameEnum};
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashMap;

lazy_static! {
    /// Pattern for T2 series description
    static ref T2_PATTERN: Regex = Regex::new(r"(?i).*(T2).*").unwrap();

    /// Pattern for FLAIR in series description (Python: re.compile("(FLAIR)", re.IGNORECASE))
    /// Python checks series_description for FLAIR before using TR/TE thresholds
    static ref FLAIR_PATTERN: Regex = Regex::new(r"(?i)(FLAIR)").unwrap();

    /// 2D T2 series mapping
    static ref T2_2D_MAP: HashMap<T2Key, T2SeriesRenameEnum> = {
        let mut m = HashMap::new();
        // Basic T2
        m.insert(T2Key::new(false, false, ImageOrientationEnum::AXI, ContrastEnum::NE), T2SeriesRenameEnum::T2_AXI);
        m.insert(T2Key::new(false, false, ImageOrientationEnum::SAG, ContrastEnum::NE), T2SeriesRenameEnum::T2_SAG);
        m.insert(T2Key::new(false, false, ImageOrientationEnum::COR, ContrastEnum::NE), T2SeriesRenameEnum::T2_COR);

        // T2 CE
        m.insert(T2Key::new(false, false, ImageOrientationEnum::AXI, ContrastEnum::CE), T2SeriesRenameEnum::T2CE_AXI);
        m.insert(T2Key::new(false, false, ImageOrientationEnum::SAG, ContrastEnum::CE), T2SeriesRenameEnum::T2CE_SAG);
        m.insert(T2Key::new(false, false, ImageOrientationEnum::COR, ContrastEnum::CE), T2SeriesRenameEnum::T2CE_COR);

        // T2 FLAIR
        m.insert(T2Key::new(true, false, ImageOrientationEnum::AXI, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIR_AXI);
        m.insert(T2Key::new(true, false, ImageOrientationEnum::SAG, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIR_SAG);
        m.insert(T2Key::new(true, false, ImageOrientationEnum::COR, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIR_COR);

        // T2 FLAIR CE
        m.insert(T2Key::new(true, false, ImageOrientationEnum::AXI, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCE_AXI);
        m.insert(T2Key::new(true, false, ImageOrientationEnum::SAG, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCE_SAG);
        m.insert(T2Key::new(true, false, ImageOrientationEnum::COR, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCE_COR);
        m
    };

    /// 3D T2 series mapping (original)
    static ref T2_3D_ORIGINAL_MAP: HashMap<T2Key, T2SeriesRenameEnum> = {
        let mut m = HashMap::new();
        // T2 CUBE
        m.insert(T2Key::new(false, true, ImageOrientationEnum::AXI, ContrastEnum::NE), T2SeriesRenameEnum::T2CUBE_AXI);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::SAG, ContrastEnum::NE), T2SeriesRenameEnum::T2CUBE_SAG);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::COR, ContrastEnum::NE), T2SeriesRenameEnum::T2CUBE_COR);

        // T2 CUBE CE
        m.insert(T2Key::new(false, true, ImageOrientationEnum::AXI, ContrastEnum::CE), T2SeriesRenameEnum::T2CUBECE_AXI);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::SAG, ContrastEnum::CE), T2SeriesRenameEnum::T2CUBECE_SAG);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::COR, ContrastEnum::CE), T2SeriesRenameEnum::T2CUBECE_COR);

        // T2 FLAIR CUBE
        m.insert(T2Key::new(true, true, ImageOrientationEnum::AXI, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIRCUBE_AXI);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::SAG, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIRCUBE_SAG);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::COR, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIRCUBE_COR);

        // T2 FLAIR CUBE CE
        m.insert(T2Key::new(true, true, ImageOrientationEnum::AXI, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCUBECE_AXI);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::SAG, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCUBECE_SAG);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::COR, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCUBECE_COR);
        m
    };

    /// 3D T2 series mapping (reformatted)
    static ref T2_3D_REFORMATTED_MAP: HashMap<T2Key, T2SeriesRenameEnum> = {
        let mut m = HashMap::new();
        // T2 CUBE reformatted
        m.insert(T2Key::new(false, true, ImageOrientationEnum::AXIr, ContrastEnum::NE), T2SeriesRenameEnum::T2CUBE_AXIr);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::SAGr, ContrastEnum::NE), T2SeriesRenameEnum::T2CUBE_SAGr);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::CORr, ContrastEnum::NE), T2SeriesRenameEnum::T2CUBE_CORr);

        // T2 CUBE CE reformatted
        m.insert(T2Key::new(false, true, ImageOrientationEnum::AXIr, ContrastEnum::CE), T2SeriesRenameEnum::T2CUBECE_AXIr);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::SAGr, ContrastEnum::CE), T2SeriesRenameEnum::T2CUBECE_SAGr);
        m.insert(T2Key::new(false, true, ImageOrientationEnum::CORr, ContrastEnum::CE), T2SeriesRenameEnum::T2CUBECE_CORr);

        // T2 FLAIR CUBE reformatted
        m.insert(T2Key::new(true, true, ImageOrientationEnum::AXIr, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIRCUBE_AXIr);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::SAGr, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIRCUBE_SAGr);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::CORr, ContrastEnum::NE), T2SeriesRenameEnum::T2FLAIRCUBE_CORr);

        // T2 FLAIR CUBE CE reformatted
        m.insert(T2Key::new(true, true, ImageOrientationEnum::AXIr, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCUBECE_AXIr);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::SAGr, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCUBECE_SAGr);
        m.insert(T2Key::new(true, true, ImageOrientationEnum::CORr, ContrastEnum::CE), T2SeriesRenameEnum::T2FLAIRCUBECE_CORr);
        m
    };
}

/// Key for T2 series lookup
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct T2Key {
    is_flair: bool,
    is_cube: bool,
    orientation: ImageOrientationEnum,
    contrast: ContrastEnum,
}

impl T2Key {
    fn new(
        is_flair: bool,
        is_cube: bool,
        orientation: ImageOrientationEnum,
        contrast: ContrastEnum,
    ) -> Self {
        Self {
            is_flair,
            is_cube,
            orientation,
            contrast,
        }
    }
}

/// T2-weighted series processing strategy
pub struct T2ProcessingStrategy {
    pattern: Regex,
}

impl T2ProcessingStrategy {
    /// Create a new T2 processing strategy
    pub fn new() -> Self {
        Self {
            pattern: T2_PATTERN.clone(),
        }
    }

    /// Check if series description contains FLAIR
    ///
    /// Python reference: dicom_rename_mr.py:1278
    /// `SeriesEnum.FLAIR: re.compile("(FLAIR)", re.IGNORECASE)`
    ///
    /// Python checks series_description for FLAIR pattern first,
    /// before using TR/TE threshold method (is_t2_flair).
    fn is_flair_from_description(series_desc: &str) -> bool {
        FLAIR_PATTERN.is_match(series_desc)
    }
}

impl Default for T2ProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for T2ProcessingStrategy {
    fn name(&self) -> &'static str {
        "T2"
    }

    fn priority(&self) -> i32 {
        50 // Medium priority, same as T1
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

        // Check T2 pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Get image orientation
        let orientation = metadata
            .get_orientation()
            .unwrap_or(ImageOrientationEnum::AXI);

        // Get contrast status
        let contrast = metadata.get_contrast();

        // Check sequence type
        // Python priority: check series_description for FLAIR first, then TR/TE threshold
        // dicom_rename_mr.py:1278 - SeriesEnum.FLAIR: re.compile("(FLAIR)", re.IGNORECASE)
        let is_flair = Self::is_flair_from_description(series_desc) || metadata.is_t2_flair();
        let is_cube = metadata.is_cube();

        // Get acquisition type
        let acq_type = metadata.get_acquisition_type();

        // Build lookup key
        let key = T2Key::new(is_flair, is_cube, orientation, contrast);

        // Look up in appropriate map
        let series = match acq_type {
            Some(MRAcquisitionType::Type2D) => T2_2D_MAP.get(&key),
            Some(MRAcquisitionType::Type3D) => {
                if orientation.is_reformatted() {
                    T2_3D_REFORMATTED_MAP.get(&key)
                } else {
                    T2_3D_ORIGINAL_MAP.get(&key)
                }
            }
            None => {
                // Try 3D first, then 2D
                T2_3D_ORIGINAL_MAP
                    .get(&key)
                    .or_else(|| T2_3D_REFORMATTED_MAP.get(&key))
                    .or_else(|| T2_2D_MAP.get(&key))
            }
        };

        match series {
            Some(s) => Ok(ProcessingResult::matched(s.to_string())),
            None => {
                // Fallback to basic T2 with orientation
                let fallback = match orientation {
                    ImageOrientationEnum::AXI | ImageOrientationEnum::AXIr => {
                        T2SeriesRenameEnum::T2_AXI
                    }
                    ImageOrientationEnum::SAG | ImageOrientationEnum::SAGr => {
                        T2SeriesRenameEnum::T2_SAG
                    }
                    ImageOrientationEnum::COR | ImageOrientationEnum::CORr => {
                        T2SeriesRenameEnum::T2_COR
                    }
                };
                Ok(ProcessingResult::matched(fallback.to_string()))
            }
        }
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&self.pattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_t2_key_hash() {
        let key1 = T2Key::new(false, false, ImageOrientationEnum::AXI, ContrastEnum::NE);
        let key2 = T2Key::new(false, false, ImageOrientationEnum::AXI, ContrastEnum::NE);
        assert_eq!(key1, key2);
    }

    #[test]
    fn test_t2_pattern() {
        assert!(T2_PATTERN.is_match("AX T2"));
        assert!(T2_PATTERN.is_match("T2 FLAIR"));
        assert!(T2_PATTERN.is_match("SAG T2 CUBE"));
        assert!(T2_PATTERN.is_match("t2_flair_ax"));
        assert!(!T2_PATTERN.is_match("T1 BRAVO"));
    }

    #[test]
    fn test_flair_pattern() {
        // Python: re.compile("(FLAIR)", re.IGNORECASE)
        assert!(FLAIR_PATTERN.is_match("T2 FLAIR"));
        assert!(FLAIR_PATTERN.is_match("FLAIR"));
        assert!(FLAIR_PATTERN.is_match("AX FLAIR"));
        assert!(FLAIR_PATTERN.is_match("flair")); // case insensitive
        assert!(!FLAIR_PATTERN.is_match("T2"));
        assert!(!FLAIR_PATTERN.is_match("T1 BRAVO"));
    }

    #[test]
    fn test_is_flair_from_description() {
        // Python checks series_description for FLAIR first
        assert!(T2ProcessingStrategy::is_flair_from_description(
            "T2 FLAIR AXI"
        ));
        assert!(T2ProcessingStrategy::is_flair_from_description("FLAIR"));
        assert!(T2ProcessingStrategy::is_flair_from_description(
            "AX T2 FLAIR"
        ));
        assert!(!T2ProcessingStrategy::is_flair_from_description("T2 CUBE"));
        assert!(!T2ProcessingStrategy::is_flair_from_description("T2 AXI"));
    }

    #[test]
    fn test_t2_2d_map_entries() {
        // Basic T2
        let key = T2Key::new(false, false, ImageOrientationEnum::AXI, ContrastEnum::NE);
        assert_eq!(T2_2D_MAP.get(&key), Some(&T2SeriesRenameEnum::T2_AXI));

        // T2 FLAIR
        let key = T2Key::new(true, false, ImageOrientationEnum::SAG, ContrastEnum::NE);
        assert_eq!(T2_2D_MAP.get(&key), Some(&T2SeriesRenameEnum::T2FLAIR_SAG));

        // T2 CE
        let key = T2Key::new(false, false, ImageOrientationEnum::COR, ContrastEnum::CE);
        assert_eq!(T2_2D_MAP.get(&key), Some(&T2SeriesRenameEnum::T2CE_COR));
    }

    #[test]
    fn test_t2_3d_map_entries() {
        // T2 CUBE
        let key = T2Key::new(false, true, ImageOrientationEnum::AXI, ContrastEnum::NE);
        assert_eq!(
            T2_3D_ORIGINAL_MAP.get(&key),
            Some(&T2SeriesRenameEnum::T2CUBE_AXI)
        );

        // T2 FLAIR CUBE CE
        let key = T2Key::new(true, true, ImageOrientationEnum::SAG, ContrastEnum::CE);
        assert_eq!(
            T2_3D_ORIGINAL_MAP.get(&key),
            Some(&T2SeriesRenameEnum::T2FLAIRCUBECE_SAG)
        );

        // T2 CUBE reformatted
        let key = T2Key::new(false, true, ImageOrientationEnum::AXIr, ContrastEnum::NE);
        assert_eq!(
            T2_3D_REFORMATTED_MAP.get(&key),
            Some(&T2SeriesRenameEnum::T2CUBE_AXIr)
        );
    }

    #[test]
    fn test_t2_processing_strategy_creation() {
        let strategy = T2ProcessingStrategy::new();
        assert_eq!(strategy.name(), "T2");
        assert_eq!(strategy.priority(), 50);
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }
}
