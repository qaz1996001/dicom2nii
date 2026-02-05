//! Integration tests for postprocess module
//!
//! These tests verify the full postprocess pipeline with realistic file operations.

use std::path::Path;
use tempfile::tempdir;

// Import the library
use dicom2nii::postprocess::{DicomPostProcessManager, NiftiPostProcessManager};

// ============================================================================
// NIfTI Postprocess Integration Tests
// ============================================================================

mod nifti_tests {
    use super::*;

    /// Test that NIfTI manager processes all strategies in order
    #[test]
    fn test_nifti_manager_full_pipeline() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create test files: NIfTI + JSON sidecars
        create_test_nifti_files(study_path);

        // Run the postprocess manager
        let manager = NiftiPostProcessManager::new();
        let result = manager.post_process(study_path);

        assert!(result.is_ok(), "Postprocess should succeed: {:?}", result);

        // Verify JSON files are deleted
        assert!(
            !study_path.join("T1_BRAVO.json").exists(),
            "JSON sidecar should be deleted"
        );
        assert!(
            !study_path.join("SWAN.json").exists(),
            "JSON sidecar should be deleted"
        );
    }

    /// Test that empty directory doesn't cause errors
    #[test]
    fn test_nifti_manager_empty_directory() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        let manager = NiftiPostProcessManager::new();
        let result = manager.post_process(study_path);

        assert!(result.is_ok(), "Empty directory should not cause errors");
    }

    /// Test that non-existent directory returns an error
    #[test]
    fn test_nifti_manager_nonexistent_directory() {
        let manager = NiftiPostProcessManager::new();
        let result = manager.post_process(Path::new("/nonexistent/path"));

        // Non-existent directories should return an error
        // (this is the expected behavior - graceful error handling)
        assert!(
            result.is_err(),
            "Non-existent directory should return error"
        );
    }

    /// Test SWAN postprocess strategy (del small files + rename)
    #[test]
    fn test_swan_strategy_integration() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create multiple SWAN files with suffixes
        // File size > 800KB threshold
        let large_content = vec![0u8; 900 * 1024]; // 900KB
        std::fs::write(study_path.join("SWANa.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("SWANb.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("SWAN.json"), b"{}").unwrap();

        // eSWAN should not be processed
        std::fs::write(study_path.join("eSWAN.nii.gz"), &large_content).unwrap();

        let manager = NiftiPostProcessManager::new();
        manager.post_process(study_path).unwrap();

        // eSWAN should remain untouched
        assert!(
            study_path.join("eSWAN.nii.gz").exists(),
            "eSWAN should not be processed"
        );

        // JSON should be deleted
        assert!(
            !study_path.join("SWAN.json").exists(),
            "JSON should be deleted"
        );
    }

    /// Test DWI postprocess strategy (del small files + rename)
    #[test]
    fn test_dwi_strategy_integration() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create DWI files
        let large_content = vec![0u8; 200 * 1024]; // 200KB (> 100KB threshold)
        std::fs::write(study_path.join("DWI0a.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("DWI1000.nii.gz"), &large_content).unwrap();

        // Create associated bval/bvec files
        std::fs::write(study_path.join("DWI0a.bval"), b"0").unwrap();
        std::fs::write(study_path.join("DWI0a.bvec"), b"0 0 0").unwrap();

        let manager = NiftiPostProcessManager::new();
        manager.post_process(study_path).unwrap();

        // DWI1000 should remain (no suffix to rename)
        assert!(
            study_path.join("DWI1000.nii.gz").exists(),
            "DWI1000 should remain"
        );
    }

    /// Test T1 postprocess strategy with orientation suffixes
    #[test]
    fn test_t1_strategy_integration() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create T1 files with orientation and suffix
        let large_content = vec![0u8; 900 * 1024]; // 900KB (> 800KB threshold)
        std::fs::write(study_path.join("T1_BRAVOAXI.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("T1_BRAVOAXI.json"), b"{}").unwrap();

        let manager = NiftiPostProcessManager::new();
        manager.post_process(study_path).unwrap();

        // JSON should be deleted
        assert!(
            !study_path.join("T1_BRAVOAXI.json").exists(),
            "JSON should be deleted"
        );

        // NIfTI should remain (no suffix to rename)
        assert!(
            study_path.join("T1_BRAVOAXI.nii.gz").exists(),
            "T1 should remain"
        );
    }

    /// Test small file deletion
    #[test]
    fn test_small_file_deletion() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create small SWAN file (< 800KB threshold)
        let small_content = vec![0u8; 100 * 1024]; // 100KB
        std::fs::write(study_path.join("SWAN.nii.gz"), &small_content).unwrap();
        std::fs::write(study_path.join("SWAN.json"), b"{}").unwrap();

        let manager = NiftiPostProcessManager::new();
        manager.post_process(study_path).unwrap();

        // Small SWAN file should be deleted
        assert!(
            !study_path.join("SWAN.nii.gz").exists(),
            "Small SWAN file should be deleted"
        );
    }

    // Helper function to create test NIfTI files
    fn create_test_nifti_files(study_path: &Path) {
        // Create files larger than threshold
        let large_content = vec![0u8; 900 * 1024]; // 900KB

        // T1 files
        std::fs::write(study_path.join("T1_BRAVO.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("T1_BRAVO.json"), b"{}").unwrap();

        // SWAN files
        std::fs::write(study_path.join("SWAN.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("SWAN.json"), b"{}").unwrap();
        std::fs::write(study_path.join("eSWAN.nii.gz"), &large_content).unwrap();

        // DWI files
        std::fs::write(study_path.join("DWI0.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("DWI1000.nii.gz"), &large_content).unwrap();
    }
}

// ============================================================================
// DICOM Postprocess Integration Tests
// ============================================================================

mod dicom_tests {
    use super::*;

    /// Test that DICOM manager initializes correctly
    #[test]
    fn test_dicom_manager_creation() {
        let manager = DicomPostProcessManager::new();
        // Manager should have 2 strategies: MR age/time fix and ADC header
        assert!(manager.strategies().len() >= 2);
    }

    /// Test that empty directory doesn't cause errors
    #[test]
    fn test_dicom_manager_empty_directory() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        let manager = DicomPostProcessManager::new();
        let result = manager.post_process(study_path);

        assert!(
            result.is_ok(),
            "Empty directory should not cause errors: {:?}",
            result
        );
    }

    /// Test that non-existent directory returns an error
    #[test]
    fn test_dicom_manager_nonexistent_directory() {
        let manager = DicomPostProcessManager::new();
        let result = manager.post_process(Path::new("/nonexistent/path"));

        // Non-existent directories should return an error
        // (this is the expected behavior - graceful error handling)
        assert!(
            result.is_err(),
            "Non-existent directory should return error"
        );
    }
}

// ============================================================================
// Helper Module Tests
// ============================================================================

mod helpers_tests {
    use dicom2nii::postprocess::nifti::helpers::{
        del_small_files, orientation_suffix_rename, rename_files_with_suffix, simple_suffix_rename,
    };
    use regex::Regex;
    use tempfile::tempdir;

    /// Test del_small_files function
    #[test]
    fn test_del_small_files_integration() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        let pattern = Regex::new(r"^SWAN.*\.nii\.gz$").unwrap();

        // Create small file (under 800KB threshold)
        let small_content = vec![0u8; 100 * 1024]; // 100KB
        std::fs::write(study_path.join("SWAN.nii.gz"), &small_content).unwrap();

        // Create large file (over threshold)
        let large_content = vec![0u8; 900 * 1024]; // 900KB
        std::fs::write(study_path.join("SWAN_2.nii.gz"), &large_content).unwrap();

        let threshold = 800 * 1024; // 800KB
        del_small_files(study_path, &pattern, threshold, None).unwrap();

        // Small file should be deleted
        assert!(!study_path.join("SWAN.nii.gz").exists());

        // Large file should remain
        assert!(study_path.join("SWAN_2.nii.gz").exists());
    }

    /// Test exclusion prefix in del_small_files
    #[test]
    fn test_del_small_files_with_exclusion() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        let pattern = Regex::new(r"^.*SWAN.*\.nii\.gz$").unwrap();

        // Create small files
        let small_content = vec![0u8; 100 * 1024]; // 100KB
        std::fs::write(study_path.join("SWAN.nii.gz"), &small_content).unwrap();
        std::fs::write(study_path.join("eSWAN.nii.gz"), &small_content).unwrap();

        let threshold = 800 * 1024; // 800KB
        del_small_files(study_path, &pattern, threshold, Some("e")).unwrap();

        // SWAN should be deleted
        assert!(!study_path.join("SWAN.nii.gz").exists());

        // eSWAN should remain (excluded by prefix)
        assert!(study_path.join("eSWAN.nii.gz").exists());
    }

    /// Test simple_suffix_rename for single file
    #[test]
    fn test_simple_suffix_rename_single() {
        let pattern = Regex::new(r"^(SWAN)([a-z]?)(\.nii\.gz)$").unwrap();
        let captures = pattern.captures("SWANa.nii.gz").unwrap();

        let result = simple_suffix_rename(&captures, true);
        assert_eq!(result, Some("SWAN.nii.gz".to_string()));
    }

    /// Test simple_suffix_rename for multiple files
    #[test]
    fn test_simple_suffix_rename_multiple() {
        let pattern = Regex::new(r"^(SWAN)([a-z]?)(\.nii\.gz)$").unwrap();
        let captures = pattern.captures("SWANa.nii.gz").unwrap();

        let result = simple_suffix_rename(&captures, false);
        // 'a' -> 2 (using CHAR_OFFSET = 95, 'a' = 97, 97 - 95 = 2)
        assert_eq!(result, Some("SWAN_2.nii.gz".to_string()));
    }

    /// Test orientation_suffix_rename for single file
    #[test]
    fn test_orientation_suffix_rename_single() {
        let pattern = Regex::new(r"^(T1_BRAVO)(AXI|SAG|COR)([a-z]?)(\.nii\.gz)$").unwrap();
        let captures = pattern.captures("T1_BRAVOAXIa.nii.gz").unwrap();

        let result = orientation_suffix_rename(&captures, true);
        assert_eq!(result, Some("T1_BRAVOAXI.nii.gz".to_string()));
    }

    /// Test orientation_suffix_rename for multiple files
    #[test]
    fn test_orientation_suffix_rename_multiple() {
        let pattern = Regex::new(r"^(T1_BRAVO)(AXI|SAG|COR)([a-z]?)(\.nii\.gz)$").unwrap();
        let captures = pattern.captures("T1_BRAVOAXIb.nii.gz").unwrap();

        let result = orientation_suffix_rename(&captures, false);
        // 'b' -> 3 (using CHAR_OFFSET = 95, 'b' = 98, 98 - 95 = 3)
        assert_eq!(result, Some("T1_BRAVOAXI_3.nii.gz".to_string()));
    }

    /// Test rename_files_with_suffix integration
    #[test]
    fn test_rename_files_with_suffix_integration() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        let pattern = Regex::new(r"^SWAN[a-z]?\.nii\.gz$").unwrap();
        let suffix_pattern = Regex::new(r"^(SWAN)([a-z]?)(\.nii\.gz)$").unwrap();

        // Create single file with suffix
        std::fs::write(study_path.join("SWANa.nii.gz"), b"content").unwrap();

        rename_files_with_suffix(
            study_path,
            &pattern,
            &suffix_pattern,
            None,
            simple_suffix_rename,
        )
        .unwrap();

        // File should be renamed (single file case removes suffix)
        assert!(study_path.join("SWAN.nii.gz").exists());
        assert!(!study_path.join("SWANa.nii.gz").exists());
    }
}

// ============================================================================
// Trait Tests
// ============================================================================

mod traits_tests {
    use dicom2nii::postprocess::traits::{suffix_char_to_int, validate_age, validate_time};

    /// Test suffix_char_to_int conversion
    #[test]
    fn test_suffix_char_to_int_conversions() {
        assert_eq!(suffix_char_to_int('a'), Some(2)); // 97 - 95 = 2
        assert_eq!(suffix_char_to_int('b'), Some(3)); // 98 - 95 = 3
        assert_eq!(suffix_char_to_int('z'), Some(27)); // 122 - 95 = 27
    }

    /// Test validate_age for valid formats (already correctly formatted)
    #[test]
    fn test_validate_age_already_valid() {
        let (modified, result) = validate_age("045Y");
        assert!(!modified);
        assert_eq!(result, "045Y");
    }

    /// Test validate_age for formats needing normalization
    #[test]
    fn test_validate_age_needs_normalization() {
        // Missing leading zeros
        let (modified, result) = validate_age("45Y");
        assert!(modified);
        assert_eq!(result, "045Y");

        // No 'Y' suffix
        let (modified, result) = validate_age("45");
        assert!(modified);
        assert_eq!(result, "045Y");

        // Single digit
        let (modified, result) = validate_age("5Y");
        assert!(modified);
        assert_eq!(result, "005Y");
    }

    /// Test validate_time for valid formats (already correctly formatted)
    #[test]
    fn test_validate_time_already_valid() {
        let (modified, result) = validate_time("120000");
        assert!(!modified);
        assert_eq!(result, "120000");

        let (modified, result) = validate_time("000000");
        assert!(!modified);
        assert_eq!(result, "000000");
    }

    /// Test validate_time for formats with fractional seconds
    #[test]
    fn test_validate_time_with_fraction() {
        let (modified, result) = validate_time("120000.123");
        assert!(modified);
        assert_eq!(result, "120000");

        let (modified, result) = validate_time("235959.999999");
        assert!(modified);
        assert_eq!(result, "235959");
    }

    /// Test validate_time for formats needing padding
    #[test]
    fn test_validate_time_needs_padding() {
        let (modified, result) = validate_time("1200");
        assert!(modified);
        assert_eq!(result, "001200");
    }
}

// ============================================================================
// Cross-Strategy Tests
// ============================================================================

mod cross_strategy_tests {
    use super::*;

    /// Test that strategies don't interfere with each other
    #[test]
    fn test_strategy_isolation() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create files for multiple strategies
        let large_content = vec![0u8; 900 * 1024]; // 900KB

        // SWAN file
        std::fs::write(study_path.join("SWAN.nii.gz"), &large_content).unwrap();

        // DWI file
        std::fs::write(study_path.join("DWI0.nii.gz"), &large_content).unwrap();

        // T1 file
        std::fs::write(study_path.join("T1_BRAVOAXI.nii.gz"), &large_content).unwrap();

        let manager = NiftiPostProcessManager::new();
        manager.post_process(study_path).unwrap();

        // All files should still exist (no renames needed, sizes above threshold)
        assert!(study_path.join("SWAN.nii.gz").exists());
        assert!(study_path.join("DWI0.nii.gz").exists());
        assert!(study_path.join("T1_BRAVOAXI.nii.gz").exists());
    }

    /// Test processing order (DWI before ADC)
    #[test]
    fn test_processing_order() {
        let temp = tempdir().unwrap();
        let study_path = temp.path();

        // Create DWI and ADC files
        let large_content = vec![0u8; 200 * 1024]; // 200KB (> 100KB threshold)

        std::fs::write(study_path.join("DWI0.nii.gz"), &large_content).unwrap();
        std::fs::write(study_path.join("ADC.nii.gz"), &large_content).unwrap();

        let manager = NiftiPostProcessManager::new();
        let result = manager.post_process(study_path);

        // Processing should complete without errors
        assert!(result.is_ok());
    }
}
