//! DWI NIfTI post-processing strategy
//!
//! Handles DWI (Diffusion Weighted Imaging) series:
//! - Deletes files smaller than 100KB
//! - Renames letter suffixes to numeric (DWI0a -> DWI0_2)
//! - Processes both DWI0 and DWI1000 series

use super::helpers::{del_small_files, rename_files_with_suffix, simple_suffix_rename};
use crate::postprocess::traits::NiftiPostprocessStrategy;
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::path::Path;

/// File size threshold for DWI: 100 KB
const FILE_SIZE_THRESHOLD: u64 = 100 * 1024;

lazy_static! {
    /// Pattern to match DWI NIfTI files
    /// Matches: DWI0.nii.gz, DWI0a.nii.gz, DWI1000.nii.gz, DWI1000a.nii.gz
    static ref PATTERN: Regex =
        Regex::new(r"^(DWI0|DWI1000)(\.nii\.gz)$").expect("Invalid DWI pattern");

    /// Pattern to extract suffix for renaming
    /// Groups: (1)DWI0/DWI1000 (2)suffix (3).nii.gz
    static ref SUFFIX_PATTERN: Regex =
        Regex::new(r"^(DWI0|DWI1000)([a-z]{0,2}?)(\.nii\.gz)$").expect("Invalid DWI suffix pattern");

    /// Extended pattern to match DWI files with suffixes (for deletion check)
    static ref PATTERN_WITH_SUFFIX: Regex =
        Regex::new(r"^(DWI0|DWI1000)[a-z]{0,2}?(\.nii\.gz)$").expect("Invalid DWI extended pattern");
}

/// DWI post-processing strategy
pub struct DwiPostprocessStrategy;

impl DwiPostprocessStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DwiPostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl NiftiPostprocessStrategy for DwiPostprocessStrategy {
    fn name(&self) -> &'static str {
        "DWI"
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
        // Use pattern with suffix to match files like DWI0a.nii.gz
        del_small_files(study_path, &PATTERN_WITH_SUFFIX, FILE_SIZE_THRESHOLD, None)
    }

    fn rename_file(&self, study_path: &Path) -> Result<()> {
        rename_files_with_suffix(
            study_path,
            &PATTERN_WITH_SUFFIX,
            &SUFFIX_PATTERN,
            None,
            simple_suffix_rename,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dwi_pattern() {
        assert!(PATTERN.is_match("DWI0.nii.gz"));
        assert!(PATTERN.is_match("DWI1000.nii.gz"));

        assert!(!PATTERN.is_match("DWI0a.nii.gz")); // Has suffix
        assert!(!PATTERN.is_match("ADC.nii.gz"));
    }

    #[test]
    fn test_dwi_pattern_with_suffix() {
        assert!(PATTERN_WITH_SUFFIX.is_match("DWI0.nii.gz"));
        assert!(PATTERN_WITH_SUFFIX.is_match("DWI0a.nii.gz"));
        assert!(PATTERN_WITH_SUFFIX.is_match("DWI0ab.nii.gz"));
        assert!(PATTERN_WITH_SUFFIX.is_match("DWI1000.nii.gz"));
        assert!(PATTERN_WITH_SUFFIX.is_match("DWI1000a.nii.gz"));
    }

    #[test]
    fn test_dwi_suffix_pattern() {
        let caps = SUFFIX_PATTERN.captures("DWI0a.nii.gz").unwrap();
        assert_eq!(caps.get(1).unwrap().as_str(), "DWI0");
        assert_eq!(caps.get(2).unwrap().as_str(), "a");
        assert_eq!(caps.get(3).unwrap().as_str(), ".nii.gz");

        let caps = SUFFIX_PATTERN.captures("DWI1000ab.nii.gz").unwrap();
        assert_eq!(caps.get(1).unwrap().as_str(), "DWI1000");
        assert_eq!(caps.get(2).unwrap().as_str(), "ab");
    }

    #[test]
    fn test_dwi_strategy_name() {
        let strategy = DwiPostprocessStrategy::new();
        assert_eq!(strategy.name(), "DWI");
        assert_eq!(strategy.file_size_threshold(), 100 * 1024);
    }
}
