//! SWAN NIfTI post-processing strategy
//!
//! Handles SWAN (Susceptibility Weighted ANgiography) series:
//! - Deletes files smaller than 800KB
//! - Renames letter suffixes to numeric (SWANa -> SWAN_2)
//! - Excludes eSWAN files (different series type)

use super::helpers::{del_small_files, rename_files_with_suffix, simple_suffix_rename};
use crate::postprocess::traits::NiftiPostprocessStrategy;
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::path::Path;

/// File size threshold for SWAN: 800 KB
const FILE_SIZE_THRESHOLD: u64 = 800 * 1024;

lazy_static! {
    /// Pattern to match SWAN NIfTI files (case insensitive)
    /// Matches: SWAN.nii.gz, SWANa.nii.gz, SWANab.nii.gz
    /// Excludes: eSWAN (handled by exclusion_prefix)
    static ref PATTERN: Regex =
        Regex::new(r"(?i)^(SWAN[a-z]{0,2}?)(\.nii\.gz)$").expect("Invalid SWAN pattern");

    /// Pattern to extract suffix for renaming
    /// Groups: (1)SWAN (2)suffix (3).nii.gz
    static ref SUFFIX_PATTERN: Regex =
        Regex::new(r"(?i)^(SWAN)([a-z]{0,2}?)(\.nii\.gz)$").expect("Invalid SWAN suffix pattern");
}

/// SWAN post-processing strategy
pub struct SwanPostprocessStrategy;

impl SwanPostprocessStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SwanPostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl NiftiPostprocessStrategy for SwanPostprocessStrategy {
    fn name(&self) -> &'static str {
        "SWAN"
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
        // Exclude files starting with 'e' (eSWAN)
        del_small_files(study_path, &PATTERN, FILE_SIZE_THRESHOLD, Some("e"))
    }

    fn rename_file(&self, study_path: &Path) -> Result<()> {
        rename_files_with_suffix(
            study_path,
            &PATTERN,
            &SUFFIX_PATTERN,
            Some("e"), // Exclude eSWAN
            simple_suffix_rename,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swan_pattern() {
        assert!(PATTERN.is_match("SWAN.nii.gz"));
        assert!(PATTERN.is_match("SWANa.nii.gz"));
        assert!(PATTERN.is_match("SWANab.nii.gz"));
        assert!(PATTERN.is_match("swan.nii.gz")); // Case insensitive

        // eSWAN should NOT match the pattern (pattern starts with ^SWAN)
        // The exclusion_prefix is an extra safety layer, but the pattern itself doesn't match
        assert!(!PATTERN.is_match("eSWAN.nii.gz"));
        assert!(!PATTERN.is_match("DWI0.nii.gz"));
    }

    #[test]
    fn test_swan_suffix_pattern() {
        let caps = SUFFIX_PATTERN.captures("SWANa.nii.gz").unwrap();
        assert_eq!(caps.get(1).unwrap().as_str(), "SWAN");
        assert_eq!(caps.get(2).unwrap().as_str(), "a");
        assert_eq!(caps.get(3).unwrap().as_str(), ".nii.gz");

        let caps = SUFFIX_PATTERN.captures("SWANab.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "ab");
    }

    #[test]
    fn test_swan_strategy_name() {
        let strategy = SwanPostprocessStrategy::new();
        assert_eq!(strategy.name(), "SWAN");
        assert_eq!(strategy.file_size_threshold(), 800 * 1024);
    }
}
