//! NIfTI post-processing module
//!
//! This module provides strategies for cleaning up and normalizing
//! NIfTI files after conversion from DICOM.
//!
//! # Strategies
//!
//! - `AdcPostprocessStrategy`: Copies spatial info from DWI0 to ADC
//! - `SwanPostprocessStrategy`: Removes small files, renames suffixes
//! - `T1PostprocessStrategy`: Removes small files, renames suffixes
//! - `T2PostprocessStrategy`: Removes small files, renames suffixes
//! - `DwiPostprocessStrategy`: Removes small files, renames suffixes
//!
//! # Manager
//!
//! `NiftiPostProcessManager` orchestrates all strategies in the correct order:
//! 1. Delete all JSON sidecar files
//! 2. Process DWI (must be before ADC for header reference)
//! 3. Process ADC (copies header from DWI0)
//! 4. Process SWAN, T1, T2

mod adc;
mod dwi;
mod swan;
mod t1;
mod t2;

pub use adc::AdcPostprocessStrategy;
pub use dwi::DwiPostprocessStrategy;
pub use swan::SwanPostprocessStrategy;
pub use t1::T1PostprocessStrategy;
pub use t2::T2PostprocessStrategy;

use super::traits::NiftiPostprocessStrategy;
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, info};

/// Manager for NIfTI post-processing operations
///
/// Orchestrates multiple post-processing strategies in the correct order.
pub struct NiftiPostProcessManager {
    strategies: Vec<Arc<dyn NiftiPostprocessStrategy>>,
}

impl NiftiPostProcessManager {
    /// Create a new manager with default strategies
    ///
    /// Strategy order matters:
    /// 1. DWI - processed first as ADC needs DWI0 for header reference
    /// 2. ADC - copies spatial info from DWI0
    /// 3. SWAN, T1, T2 - can be processed in any order
    pub fn new() -> Self {
        Self {
            strategies: vec![
                Arc::new(DwiPostprocessStrategy::new()),
                Arc::new(AdcPostprocessStrategy::new()),
                Arc::new(SwanPostprocessStrategy::new()),
                Arc::new(T1PostprocessStrategy::new()),
                Arc::new(T2PostprocessStrategy::new()),
            ],
        }
    }

    /// Run all post-processing on a study directory
    ///
    /// # Arguments
    /// * `study_path` - Path to the study's NIfTI output directory
    ///
    /// # Returns
    /// * `Ok(())` if all processing completed successfully
    /// * `Err` if any strategy fails
    pub fn post_process(&self, study_path: &Path) -> Result<()> {
        info!("Starting NIfTI post-processing for: {:?}", study_path);

        // Step 1: Delete all JSON sidecar files first
        self.del_json_files(study_path)?;

        // Step 2: Run each strategy in order
        for strategy in &self.strategies {
            debug!("Running NIfTI strategy: {}", strategy.name());
            strategy.process(study_path)?;
        }

        info!("NIfTI post-processing completed for: {:?}", study_path);
        Ok(())
    }

    /// Delete all JSON sidecar files in the study directory
    fn del_json_files(&self, study_path: &Path) -> Result<()> {
        debug!("Deleting JSON sidecar files in: {:?}", study_path);

        if !study_path.exists() {
            return Ok(());
        }

        for entry in std::fs::read_dir(study_path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "json" {
                        debug!("Deleting JSON file: {:?}", path);
                        std::fs::remove_file(&path)?;
                    }
                }
            }
        }
        Ok(())
    }
}

impl Default for NiftiPostProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Helper Functions for Strategies
// ============================================================================

pub mod helpers {
    //! Shared helper functions for NIfTI post-processing strategies

    use super::super::traits::suffix_char_to_int;
    use anyhow::Result;
    use regex::Regex;
    use std::path::{Path, PathBuf};
    use tracing::debug;

    /// Delete files matching a pattern that are below the size threshold
    ///
    /// Also removes associated .json sidecar files.
    ///
    /// # Arguments
    /// * `study_path` - Directory containing NIfTI files
    /// * `pattern` - Regex pattern to match filenames
    /// * `threshold` - Minimum file size in bytes
    /// * `exclusion_prefix` - Optional prefix that disqualifies a match (e.g., "e" for eSWAN)
    pub fn del_small_files(
        study_path: &Path,
        pattern: &Regex,
        threshold: u64,
        exclusion_prefix: Option<&str>,
    ) -> Result<()> {
        if !study_path.exists() {
            return Ok(());
        }

        for entry in std::fs::read_dir(study_path)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                // Check exclusion prefix (e.g., skip "eSWAN" when processing "SWAN")
                if let Some(prefix) = exclusion_prefix {
                    if name.starts_with(prefix) {
                        continue;
                    }
                }

                if pattern.is_match(name) {
                    let metadata = std::fs::metadata(&path)?;
                    if metadata.len() < threshold {
                        debug!(
                            "Deleting small file: {:?} (size: {} < threshold: {})",
                            path,
                            metadata.len(),
                            threshold
                        );

                        // Delete associated .json file first
                        let base_name = name.replace(".nii.gz", "");
                        let json_path = study_path.join(format!("{}.json", base_name));
                        if json_path.exists() {
                            std::fs::remove_file(&json_path)?;
                        }

                        // Delete the NIfTI file
                        std::fs::remove_file(&path)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Rename files with letter suffixes to numeric suffixes
    ///
    /// Handles both single-file case (remove suffix) and multi-file case (convert to number).
    ///
    /// # Arguments
    /// * `study_path` - Directory containing NIfTI files
    /// * `pattern` - Regex pattern to match filenames
    /// * `suffix_pattern` - Regex pattern to extract suffix groups
    /// * `exclusion_prefix` - Optional prefix that disqualifies a match
    /// * `rename_fn` - Function to generate new filename from captures
    pub fn rename_files_with_suffix<F>(
        study_path: &Path,
        pattern: &Regex,
        suffix_pattern: &Regex,
        exclusion_prefix: Option<&str>,
        rename_fn: F,
    ) -> Result<()>
    where
        F: Fn(&regex::Captures, bool) -> Option<String>,
    {
        if !study_path.exists() {
            return Ok(());
        }

        // Collect matching files
        let mut matching_files: Vec<PathBuf> = Vec::new();

        for entry in std::fs::read_dir(study_path)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                // Check exclusion prefix
                if let Some(prefix) = exclusion_prefix {
                    if name.starts_with(prefix) {
                        continue;
                    }
                }

                if pattern.is_match(name) {
                    matching_files.push(path);
                }
            }
        }

        let is_single = matching_files.len() == 1;

        // Rename each file
        for file_path in matching_files {
            if !file_path.exists() {
                continue;
            }

            let name = match file_path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };

            if let Some(captures) = suffix_pattern.captures(name) {
                if let Some(new_name) = rename_fn(&captures, is_single) {
                    let new_path = study_path.join(&new_name);

                    // Also rename associated files (.json, .bval, .bvec)
                    let old_base = name.replace(".nii.gz", "");
                    let new_base = new_name.replace(".nii.gz", "");

                    rename_associated_files(study_path, &old_base, &new_base)?;

                    debug!("Renaming: {:?} -> {:?}", file_path, new_path);
                    std::fs::rename(&file_path, &new_path)?;
                }
            }
        }

        Ok(())
    }

    /// Rename associated files (.json, .bval, .bvec) for a NIfTI file
    fn rename_associated_files(study_path: &Path, old_base: &str, new_base: &str) -> Result<()> {
        let extensions = ["json", "bval", "bvec"];

        for ext in extensions {
            let old_path = study_path.join(format!("{}.{}", old_base, ext));
            let new_path = study_path.join(format!("{}.{}", new_base, ext));

            if old_path.exists() && old_path != new_path {
                debug!("Renaming associated file: {:?} -> {:?}", old_path, new_path);
                std::fs::rename(&old_path, &new_path)?;
            }
        }

        Ok(())
    }

    /// Standard rename function for simple series (SWAN, DWI)
    ///
    /// Pattern groups: (prefix)(suffix)(extension)
    /// Example: `(SWAN)(ab)(.nii.gz)` -> `SWAN_3.nii.gz` (b=3)
    pub fn simple_suffix_rename(captures: &regex::Captures, is_single: bool) -> Option<String> {
        let prefix = captures.get(1)?.as_str();
        let suffix = captures.get(2)?.as_str();

        if suffix.is_empty() {
            // No suffix, keep as is
            return None;
        }

        if is_single {
            // Single file: just remove suffix
            Some(format!("{}.nii.gz", prefix))
        } else {
            // Multiple files: convert last char of suffix to number
            let last_char = suffix.chars().last()?;
            let suffix_int = suffix_char_to_int(last_char)?;
            Some(format!("{}_{}.nii.gz", prefix, suffix_int))
        }
    }

    /// Rename function for T1/T2 series with orientation
    ///
    /// Pattern groups: (prefix)(orientation)(suffix)(extension)
    /// Example: `(T1_BRAVO)(AXI)(a)(.nii.gz)` -> `T1_BRAVOAXI_2.nii.gz`
    pub fn orientation_suffix_rename(
        captures: &regex::Captures,
        is_single: bool,
    ) -> Option<String> {
        let prefix = captures.get(1)?.as_str();
        let orientation = captures.get(2)?.as_str();
        let suffix = captures.get(3)?.as_str();

        if suffix.is_empty() {
            // No suffix, keep as is
            return None;
        }

        if is_single {
            // Single file: just remove suffix
            Some(format!("{}{}.nii.gz", prefix, orientation))
        } else {
            // Multiple files: convert suffix char to number
            let suffix_char = suffix.chars().next()?;
            let suffix_int = suffix_char_to_int(suffix_char)?;
            Some(format!("{}{}_{}.nii.gz", prefix, orientation, suffix_int))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_nifti_manager_creation() {
        let manager = NiftiPostProcessManager::new();
        assert_eq!(manager.strategies.len(), 5);
    }

    #[test]
    fn test_del_json_files() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create test files
        std::fs::write(study_path.join("T1_BRAVO.nii.gz"), b"nifti data").unwrap();
        std::fs::write(study_path.join("T1_BRAVO.json"), b"{}").unwrap();
        std::fs::write(study_path.join("T2_FLAIR.nii.gz"), b"nifti data").unwrap();
        std::fs::write(study_path.join("T2_FLAIR.json"), b"{}").unwrap();

        let manager = NiftiPostProcessManager::new();
        manager.del_json_files(study_path).unwrap();

        // JSON files should be deleted
        assert!(!study_path.join("T1_BRAVO.json").exists());
        assert!(!study_path.join("T2_FLAIR.json").exists());

        // NIfTI files should remain
        assert!(study_path.join("T1_BRAVO.nii.gz").exists());
        assert!(study_path.join("T2_FLAIR.nii.gz").exists());
    }
}
