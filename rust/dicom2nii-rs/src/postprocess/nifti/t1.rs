//! T1 NIfTI post-processing strategy
//!
//! Handles T1-weighted series:
//! - Deletes files smaller than 800KB
//! - Renames letter suffixes to numeric (T1_BRAVOAXIa -> T1_BRAVOAXI_2)
//! - Preserves orientation in filename

use super::helpers::{del_small_files, orientation_suffix_rename, rename_files_with_suffix};
use crate::postprocess::traits::NiftiPostprocessStrategy;
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::path::Path;

/// File size threshold for T1: 800 KB
const FILE_SIZE_THRESHOLD: u64 = 800 * 1024;

lazy_static! {
    /// Pattern to match T1 NIfTI files
    /// Matches: T1_BRAVO.nii.gz, T1_BRAVOAXI.nii.gz, T1_BRAVOAXIa.nii.gz
    static ref PATTERN: Regex =
        Regex::new(r"^(T1.*)(\.nii\.gz)$").expect("Invalid T1 pattern");

    /// Pattern to extract orientation and suffix for renaming
    /// Groups: (1)T1_BRAVO (2)AXI/COR/SAG[r] (3)suffix (4).nii.gz
    static ref SUFFIX_PATTERN: Regex =
        Regex::new(r"^(T1.*)(AXIr?|CORr?|SAGr?)([a-z]?)(\.nii\.gz)$")
            .expect("Invalid T1 suffix pattern");
}

/// T1 post-processing strategy
pub struct T1PostprocessStrategy;

impl T1PostprocessStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for T1PostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl NiftiPostprocessStrategy for T1PostprocessStrategy {
    fn name(&self) -> &'static str {
        "T1"
    }

    fn pattern(&self) -> &Regex {
        &PATTERN
    }

    fn suffix_pattern(&self) -> &Regex {
        &SUFFIX_PATTERN
    }

    fn file_size_threshold(&self) -> u64 {
        FILE_SIZE_THRESHOLD
    }

    fn process(&self, study_path: &Path) -> Result<()> {
        self.del_file(study_path)?;
        self.rename_file(study_path)?;
        Ok(())
    }

    fn del_file(&self, study_path: &Path) -> Result<()> {
        del_small_files(study_path, &PATTERN, FILE_SIZE_THRESHOLD, None)
    }

    fn rename_file(&self, study_path: &Path) -> Result<()> {
        rename_files_with_suffix(
            study_path,
            &PATTERN,
            &SUFFIX_PATTERN,
            None,
            orientation_suffix_rename,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_t1_pattern() {
        assert!(PATTERN.is_match("T1_BRAVO.nii.gz"));
        assert!(PATTERN.is_match("T1_BRAVOAXI.nii.gz"));
        assert!(PATTERN.is_match("T1_BRAVOAXIa.nii.gz"));
        assert!(PATTERN.is_match("T1_FLAIR.nii.gz"));
        assert!(PATTERN.is_match("T1.nii.gz"));

        assert!(!PATTERN.is_match("T2_FLAIR.nii.gz"));
    }

    #[test]
    fn test_t1_suffix_pattern() {
        let caps = SUFFIX_PATTERN.captures("T1_BRAVOAXIa.nii.gz").unwrap();
        assert_eq!(caps.get(1).unwrap().as_str(), "T1_BRAVO");
        assert_eq!(caps.get(2).unwrap().as_str(), "AXI");
        assert_eq!(caps.get(3).unwrap().as_str(), "a");
        assert_eq!(caps.get(4).unwrap().as_str(), ".nii.gz");

        let caps = SUFFIX_PATTERN.captures("T1_BRAVOAXIr.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "AXIr");
        assert_eq!(caps.get(3).unwrap().as_str(), "");

        let caps = SUFFIX_PATTERN.captures("T1_BRAVOCOR.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "COR");

        let caps = SUFFIX_PATTERN.captures("T1_BRAVOSAG.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "SAG");
    }

    #[test]
    fn test_t1_strategy_name() {
        let strategy = T1PostprocessStrategy::new();
        assert_eq!(strategy.name(), "T1");
        assert_eq!(strategy.file_size_threshold(), 800 * 1024);
    }
}
