//! Post-processing strategy traits
//!
//! This module defines the core traits for implementing post-processing
//! strategies for NIfTI and DICOM files.

use anyhow::Result;
use regex::Regex;
use std::path::Path;

/// Character offset for suffix conversion: 'a'(97) - 95 = 2, 'b'(98) - 95 = 3
pub const CHAR_OFFSET: u8 = 95;

// ============================================================================
// NIfTI Postprocess Strategy Trait
// ============================================================================

/// Trait for NIfTI file post-processing strategies
///
/// Implementations handle specific series types (ADC, SWAN, T1, T2, DWI)
/// with operations like:
/// - Deleting files below size thresholds
/// - Renaming files with letter suffixes to numeric suffixes
/// - Correcting NIfTI headers (e.g., ADC spatial info from DWI)
pub trait NiftiPostprocessStrategy: Send + Sync {
    /// Get the strategy name for logging
    fn name(&self) -> &'static str;

    /// Get the regex pattern for matching NIfTI files
    fn pattern(&self) -> &Regex;

    /// Get the regex pattern for extracting suffix during rename
    fn suffix_pattern(&self) -> &Regex;

    /// Get the minimum file size threshold in bytes
    ///
    /// Files below this size will be deleted during post-processing.
    fn file_size_threshold(&self) -> u64;

    /// Main processing entry point
    ///
    /// Typically calls `del_file()` followed by `rename_file()`.
    fn process(&self, study_path: &Path) -> Result<()>;

    /// Delete files below the size threshold
    ///
    /// Also removes associated .json sidecar files.
    fn del_file(&self, study_path: &Path) -> Result<()>;

    /// Rename files with letter suffixes to numeric suffixes
    ///
    /// Converts: `T1_BRAVOAXIa.nii.gz` -> `T1_BRAVOAXI_2.nii.gz`
    fn rename_file(&self, study_path: &Path) -> Result<()>;
}

// ============================================================================
// DICOM Postprocess Strategy Trait
// ============================================================================

/// Trait for DICOM file post-processing strategies
///
/// Implementations handle DICOM-specific operations like:
/// - Normalizing Age/Time tag formats
/// - Copying spatial headers between series (ADC from DWI1000)
pub trait DicomPostprocessStrategy: Send + Sync {
    /// Get the strategy name for logging
    fn name(&self) -> &'static str;

    /// Process DICOM files in the study path
    fn process(&self, study_path: &Path) -> Result<()>;
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Convert a letter suffix character to its numeric equivalent
///
/// Based on Python's CHAR_OFFSET = 95:
/// - 'a' (97) -> 2
/// - 'b' (98) -> 3
/// - 'z' (122) -> 27
///
/// # Arguments
/// * `c` - A lowercase ASCII letter
///
/// # Returns
/// * `Some(u32)` - The numeric value if input is a lowercase letter
/// * `None` - If input is not a lowercase ASCII letter
///
/// # Example
/// ```ignore
/// assert_eq!(suffix_char_to_int('a'), Some(2));
/// assert_eq!(suffix_char_to_int('b'), Some(3));
/// ```
pub fn suffix_char_to_int(c: char) -> Option<u32> {
    if c.is_ascii_lowercase() {
        Some((c as u8 - CHAR_OFFSET) as u32)
    } else {
        None
    }
}

/// Validate and normalize patient age format
///
/// DICOM tag (0010,1010) Patient Age should be in format "057Y".
///
/// # Arguments
/// * `input` - The age string to validate
///
/// # Returns
/// * `(bool, String)` - (was_modified, normalized_value)
///
/// # Examples
/// ```ignore
/// assert_eq!(validate_age("057Y"), (false, "057Y".to_string()));
/// assert_eq!(validate_age("57Y"), (true, "057Y".to_string()));
/// assert_eq!(validate_age("57"), (true, "057Y".to_string()));
/// ```
pub fn validate_age(input: &str) -> (bool, String) {
    // Pattern for valid age: exactly 3 digits followed by 'Y'
    let valid_pattern = Regex::new(r"^(\d{3})Y$").expect("Invalid regex");

    if valid_pattern.is_match(input) {
        (false, input.to_string())
    } else if input.chars().all(|c| c.is_ascii_digit()) {
        // Pure numeric: "57" -> "057Y"
        let num: u32 = input.parse().unwrap_or(0);
        (true, format!("{:03}Y", num))
    } else {
        // Contains 'Y': "57Y" -> "057Y"
        let num_str: String = input.chars().take_while(|c| c.is_ascii_digit()).collect();
        let num: u32 = num_str.parse().unwrap_or(0);
        (true, format!("{:03}Y", num))
    }
}

/// Validate and normalize DICOM time format
///
/// DICOM time tags (0008,0030-0033) should be in format "HHMMSS" (6 digits).
///
/// # Arguments
/// * `input` - The time string to validate
///
/// # Returns
/// * `(bool, String)` - (was_modified, normalized_value)
///
/// # Examples
/// ```ignore
/// assert_eq!(validate_time("141107"), (false, "141107".to_string()));
/// assert_eq!(validate_time("141107.123"), (true, "141107".to_string()));
/// ```
pub fn validate_time(input: &str) -> (bool, String) {
    // Pattern for valid time: exactly 6 digits
    let valid_pattern = Regex::new(r"^(\d{6})$").expect("Invalid regex");

    if valid_pattern.is_match(input) {
        (false, input.to_string())
    } else {
        // Extract integer part (before decimal point)
        let int_part = input.split('.').next().unwrap_or("0");
        let num: u32 = int_part.parse().unwrap_or(0);
        (true, format!("{:06}", num))
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_suffix_char_to_int() {
        assert_eq!(suffix_char_to_int('a'), Some(2));
        assert_eq!(suffix_char_to_int('b'), Some(3));
        assert_eq!(suffix_char_to_int('c'), Some(4));
        assert_eq!(suffix_char_to_int('z'), Some(27));
        assert_eq!(suffix_char_to_int('A'), None);
        assert_eq!(suffix_char_to_int('1'), None);
        assert_eq!(suffix_char_to_int(' '), None);
    }

    #[test]
    fn test_validate_age_valid() {
        // Already valid format
        let (modified, result) = validate_age("057Y");
        assert!(!modified);
        assert_eq!(result, "057Y");

        let (modified, result) = validate_age("001Y");
        assert!(!modified);
        assert_eq!(result, "001Y");
    }

    #[test]
    fn test_validate_age_needs_padding() {
        // Needs padding
        let (modified, result) = validate_age("57Y");
        assert!(modified);
        assert_eq!(result, "057Y");

        let (modified, result) = validate_age("5Y");
        assert!(modified);
        assert_eq!(result, "005Y");
    }

    #[test]
    fn test_validate_age_no_suffix() {
        // No 'Y' suffix
        let (modified, result) = validate_age("57");
        assert!(modified);
        assert_eq!(result, "057Y");

        let (modified, result) = validate_age("5");
        assert!(modified);
        assert_eq!(result, "005Y");
    }

    #[test]
    fn test_validate_time_valid() {
        // Already valid format
        let (modified, result) = validate_time("141107");
        assert!(!modified);
        assert_eq!(result, "141107");

        let (modified, result) = validate_time("000000");
        assert!(!modified);
        assert_eq!(result, "000000");
    }

    #[test]
    fn test_validate_time_with_fraction() {
        // Has fractional seconds
        let (modified, result) = validate_time("141107.123");
        assert!(modified);
        assert_eq!(result, "141107");

        let (modified, result) = validate_time("141107.999999");
        assert!(modified);
        assert_eq!(result, "141107");
    }

    #[test]
    fn test_validate_time_needs_padding() {
        // Needs zero padding
        let (modified, result) = validate_time("1411");
        assert!(modified);
        assert_eq!(result, "001411");
    }
}
