//! T2 NIfTI post-processing strategy
//!
//! Handles T2-weighted series:
//! - Deletes files smaller than 800KB
//! - Renames letter suffixes to numeric (T2_FLAIRAXIa -> T2_FLAIRAXI_2)
//! - Preserves orientation in filename

use super::helpers::{del_small_files, orientation_suffix_rename, rename_files_with_suffix};
use crate::postprocess::traits::NiftiPostprocessStrategy;
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::path::Path;

/// File size threshold for T2: 800 KB
const FILE_SIZE_THRESHOLD: u64 = 800 * 1024;

lazy_static! {
    /// Pattern to match T2 NIfTI files
    /// Matches: T2_FLAIR.nii.gz, T2_FLAIRAXI.nii.gz, T2_FLAIRAXIa.nii.gz
    static ref PATTERN: Regex =
        Regex::new(r"^(T2.*)(\.nii\.gz)$").expect("Invalid T2 pattern");

    /// Pattern to extract orientation and suffix for renaming
    /// Groups: (1)T2_FLAIR (2)AXI/COR/SAG[r] (3)suffix (4).nii.gz
    static ref SUFFIX_PATTERN: Regex =
        Regex::new(r"^(T2.*)(AXIr?|CORr?|SAGr?)([a-z]?)(\.nii\.gz)$")
            .expect("Invalid T2 suffix pattern");
}

/// T2 post-processing strategy
pub struct T2PostprocessStrategy;

impl T2PostprocessStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for T2PostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl NiftiPostprocessStrategy for T2PostprocessStrategy {
    fn name(&self) -> &'static str {
        "T2"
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
    fn test_t2_pattern() {
        assert!(PATTERN.is_match("T2_FLAIR.nii.gz"));
        assert!(PATTERN.is_match("T2_FLAIRAXI.nii.gz"));
        assert!(PATTERN.is_match("T2_FLAIRAXIa.nii.gz"));
        assert!(PATTERN.is_match("T2.nii.gz"));

        assert!(!PATTERN.is_match("T1_BRAVO.nii.gz"));
    }

    #[test]
    fn test_t2_suffix_pattern() {
        let caps = SUFFIX_PATTERN.captures("T2_FLAIRAXIa.nii.gz").unwrap();
        assert_eq!(caps.get(1).unwrap().as_str(), "T2_FLAIR");
        assert_eq!(caps.get(2).unwrap().as_str(), "AXI");
        assert_eq!(caps.get(3).unwrap().as_str(), "a");
        assert_eq!(caps.get(4).unwrap().as_str(), ".nii.gz");

        let caps = SUFFIX_PATTERN.captures("T2_FLAIRAXIr.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "AXIr");

        let caps = SUFFIX_PATTERN.captures("T2_FLAIRCOR.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "COR");
    }

    #[test]
    fn test_t2_strategy_name() {
        let strategy = T2PostprocessStrategy::new();
        assert_eq!(strategy.name(), "T2");
        assert_eq!(strategy.file_size_threshold(), 800 * 1024);
    }
}
