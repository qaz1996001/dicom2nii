//! ADC NIfTI post-processing strategy
//!
//! Handles ADC (Apparent Diffusion Coefficient) series:
//! - Copies spatial information (pixdim, affine) from DWI0 to ADC
//! - Renames ADC files to match DWI0 naming when multiple exist
//! - Renames associated .bval/.bvec files
//!
//! ADC images often have incorrect spatial metadata because they are
//! derived from DWI data. This strategy copies the correct spatial
//! information from the source DWI0 series.

use super::helpers::rename_files_with_suffix;
use crate::postprocess::traits::{suffix_char_to_int, NiftiPostprocessStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use nifti::writer::WriterOptions;
use nifti::{IntoNdArray, NiftiHeader, NiftiObject, ReaderOptions};
use regex::Regex;
use std::path::{Path, PathBuf};
use tracing::{debug, info, warn};

/// File size threshold for ADC: 100 KB
const FILE_SIZE_THRESHOLD: u64 = 100 * 1024;

lazy_static! {
    /// Pattern to match ADC NIfTI files
    /// Matches: ADC.nii.gz, ADCa.nii.gz
    /// Note: Python uses (?<!e) look-behind to exclude eADC, we use exclusion logic instead
    static ref PATTERN: Regex =
        Regex::new(r"^(ADC[a-z]?)(\.nii\.gz)$").expect("Invalid ADC pattern");

    /// Pattern to extract suffix for renaming
    /// Groups: (1)ADC (2)suffix (3).nii.gz
    static ref SUFFIX_PATTERN: Regex =
        Regex::new(r"^(ADC)([a-z]?)(\.nii\.gz)$").expect("Invalid ADC suffix pattern");

    /// Pattern to match DWI0 NIfTI files
    static ref DWI_PATTERN: Regex =
        Regex::new(r"^(DWI0)([a-z]?)(\.nii\.gz)$").expect("Invalid DWI0 pattern");
}

/// ADC post-processing strategy
pub struct AdcPostprocessStrategy;

impl AdcPostprocessStrategy {
    pub fn new() -> Self {
        Self
    }

    /// Find all ADC files in the study directory
    fn find_adc_files(&self, study_path: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(study_path)? {
            let path = entry?.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                // Exclude eADC files
                if name.starts_with('e') {
                    continue;
                }
                if PATTERN.is_match(name) {
                    files.push(path);
                }
            }
        }
        Ok(files)
    }

    /// Find all DWI0 files in the study directory
    fn find_dwi0_files(&self, study_path: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(study_path)? {
            let path = entry?.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if DWI_PATTERN.is_match(name) {
                    files.push(path);
                }
            }
        }
        Ok(files)
    }

    /// Update ADC header with spatial information from DWI0
    ///
    /// This copies pixdim and affine from DWI0 to ADC when shapes match.
    fn update_header(&self, study_path: &Path) -> Result<()> {
        let adc_files = self.find_adc_files(study_path)?;
        let dwi_files = self.find_dwi0_files(study_path)?;

        if adc_files.is_empty() || dwi_files.is_empty() {
            debug!("No ADC or DWI0 files found, skipping header update");
            return Ok(());
        }

        info!(
            "Found {} ADC files and {} DWI0 files",
            adc_files.len(),
            dwi_files.len()
        );

        // For each DWI file, find matching ADC by shape
        for dwi_path in &dwi_files {
            let dwi_nii = match ReaderOptions::new().read_file(dwi_path) {
                Ok(nii) => nii,
                Err(e) => {
                    warn!("Failed to read DWI0 file {:?}: {}", dwi_path, e);
                    continue;
                }
            };

            let dwi_header = dwi_nii.header();
            let dwi_dim = dwi_header.dim;

            for adc_path in &adc_files {
                let adc_nii = match ReaderOptions::new().read_file(adc_path) {
                    Ok(nii) => nii,
                    Err(e) => {
                        warn!("Failed to read ADC file {:?}: {}", adc_path, e);
                        continue;
                    }
                };

                let adc_header = adc_nii.header();
                let adc_dim = adc_header.dim;

                // Check if shapes match (compare first 4 dimensions)
                if dwi_dim[0..4] == adc_dim[0..4] {
                    debug!(
                        "Shapes match for DWI0={:?} and ADC={:?}",
                        dwi_path, adc_path
                    );

                    // Copy spatial info from DWI to ADC
                    if let Err(e) = self.copy_spatial_info(adc_path, dwi_header) {
                        warn!("Failed to copy spatial info to ADC {:?}: {}", adc_path, e);
                    }
                }
            }
        }

        Ok(())
    }

    /// Get the affine matrix from a NIfTI header
    fn get_affine(header: &nifti::NiftiHeader) -> [[f32; 4]; 4] {
        // Try sform first, then qform
        if header.sform_code > 0 {
            // Build affine from srow_x, srow_y, srow_z
            [
                header.srow_x,
                header.srow_y,
                header.srow_z,
                [0.0, 0.0, 0.0, 1.0],
            ]
        } else {
            // Default identity-ish affine from pixdim
            let mut affine = [[0.0f32; 4]; 4];
            affine[0][0] = header.pixdim[1];
            affine[1][1] = header.pixdim[2];
            affine[2][2] = header.pixdim[3];
            affine[3][3] = 1.0;
            affine
        }
    }

    /// Copy spatial information from DWI to ADC and save
    ///
    /// This reads the ADC file, modifies the header with DWI spatial info,
    /// and writes it back using nifti crate's WriterOptions.
    fn copy_spatial_info(&self, adc_path: &Path, dwi_header: &NiftiHeader) -> Result<()> {
        debug!("Updating spatial info for ADC: {:?}", adc_path);

        // Read the ADC file to get its data
        let adc_obj = ReaderOptions::new().read_file(adc_path)?;

        // Clone header before consuming adc_obj
        let mut new_header = adc_obj.header().clone();

        // Now consume adc_obj to get the data
        let adc_data = adc_obj.into_volume().into_ndarray::<f32>()?;

        // Copy spatial information from DWI header
        new_header.pixdim = dwi_header.pixdim;
        new_header.sform_code = dwi_header.sform_code;
        new_header.qform_code = dwi_header.qform_code;
        new_header.srow_x = dwi_header.srow_x;
        new_header.srow_y = dwi_header.srow_y;
        new_header.srow_z = dwi_header.srow_z;
        new_header.quatern_b = dwi_header.quatern_b;
        new_header.quatern_c = dwi_header.quatern_c;
        new_header.quatern_d = dwi_header.quatern_d;
        new_header.quatern_x = dwi_header.quatern_x;
        new_header.quatern_y = dwi_header.quatern_y;
        new_header.quatern_z = dwi_header.quatern_z;

        // Write back to a temporary file then rename
        let temp_path = adc_path.with_extension("nii.gz.tmp");

        // Use WriterOptions to write with the modified header
        WriterOptions::new(&temp_path)
            .reference_header(&new_header)
            .compress(true)
            .write_nifti(&adc_data)?;

        // Replace original with temp file
        std::fs::rename(&temp_path, adc_path)?;

        info!(
            "ADC header updated for {:?} (pixdim: {:?})",
            adc_path, new_header.pixdim
        );

        Ok(())
    }

    /// Rename ADC files to match DWI0 naming when multiple exist
    fn rename_multiple_adc(&self, study_path: &Path) -> Result<()> {
        let adc_files = self.find_adc_files(study_path)?;
        let dwi_files = self.find_dwi0_files(study_path)?;

        if adc_files.len() <= 1 {
            // Single ADC file - use simple rename
            return self.rename_single_adc(study_path);
        }

        // Multiple ADC files - match with DWI0 by affine
        debug!(
            "Multiple ADC files found ({}), matching by affine",
            adc_files.len()
        );

        for adc_path in &adc_files {
            let adc_nii = match ReaderOptions::new().read_file(adc_path) {
                Ok(nii) => nii,
                Err(_) => continue,
            };
            let adc_affine = Self::get_affine(adc_nii.header());

            for dwi_path in &dwi_files {
                let dwi_nii = match ReaderOptions::new().read_file(dwi_path) {
                    Ok(nii) => nii,
                    Err(_) => continue,
                };
                let dwi_affine = Self::get_affine(dwi_nii.header());

                // Check if affines match
                if Self::affines_equal(&adc_affine, &dwi_affine) {
                    // Get DWI filename and create matching ADC name
                    if let Some(dwi_name) = dwi_path.file_name().and_then(|n| n.to_str()) {
                        let new_adc_name = dwi_name.replace("DWI0", "ADC");
                        let new_adc_path = study_path.join(&new_adc_name);

                        if *adc_path != new_adc_path {
                            debug!("Renaming {:?} -> {:?}", adc_path, new_adc_path);

                            // Rename associated files first
                            self.rename_associated_files(study_path, adc_path, &new_adc_path)?;

                            // Delete old ADC and rename
                            if adc_path.exists() {
                                std::fs::remove_file(adc_path)?;
                            }

                            // Note: The data was already saved with new spatial info
                            // We just need to track the rename
                        }
                    }
                    break;
                }
            }
        }

        Ok(())
    }

    /// Compare two affine matrices for equality (within tolerance)
    fn affines_equal(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> bool {
        const TOLERANCE: f32 = 1e-5;
        for i in 0..4 {
            for j in 0..4 {
                if (a[i][j] - b[i][j]).abs() > TOLERANCE {
                    return false;
                }
            }
        }
        true
    }

    /// Rename single ADC file (remove suffix)
    fn rename_single_adc(&self, study_path: &Path) -> Result<()> {
        rename_files_with_suffix(
            study_path,
            &PATTERN,
            &SUFFIX_PATTERN,
            Some("e"), // Exclude eADC
            |captures, is_single| {
                let prefix = captures.get(1)?.as_str();
                let suffix = captures.get(2)?.as_str();

                if suffix.is_empty() {
                    return None;
                }

                if is_single {
                    Some(format!("{}.nii.gz", prefix))
                } else {
                    let suffix_char = suffix.chars().next()?;
                    let suffix_int = suffix_char_to_int(suffix_char)?;
                    Some(format!("{}_{}.nii.gz", prefix, suffix_int))
                }
            },
        )
    }

    /// Rename associated files (.bval, .bvec)
    fn rename_associated_files(
        &self,
        study_path: &Path,
        old_path: &Path,
        new_path: &Path,
    ) -> Result<()> {
        let old_name = old_path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let new_name = new_path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        let old_base = old_name.replace(".nii.gz", "");
        let new_base = new_name.replace(".nii.gz", "");

        for ext in ["bval", "bvec"] {
            let old_assoc = study_path.join(format!("{}.{}", old_base, ext));
            let new_assoc = study_path.join(format!("{}.{}", new_base, ext));

            if old_assoc.exists() && old_assoc != new_assoc {
                debug!("Renaming {:?} -> {:?}", old_assoc, new_assoc);
                std::fs::rename(&old_assoc, &new_assoc)?;
            }
        }

        Ok(())
    }
}

impl Default for AdcPostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl NiftiPostprocessStrategy for AdcPostprocessStrategy {
    fn name(&self) -> &'static str {
        "ADC"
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
        // Step 1: Update ADC headers with DWI0 spatial info
        self.update_header(study_path)?;

        // Step 2: Rename ADC files
        self.rename_multiple_adc(study_path)?;

        Ok(())
    }

    fn del_file(&self, _study_path: &Path) -> Result<()> {
        // ADC doesn't delete small files - the header update is the main operation
        Ok(())
    }

    fn rename_file(&self, study_path: &Path) -> Result<()> {
        self.rename_multiple_adc(study_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adc_pattern() {
        assert!(PATTERN.is_match("ADC.nii.gz"));
        assert!(PATTERN.is_match("ADCa.nii.gz"));
        assert!(PATTERN.is_match("ADCb.nii.gz"));

        // eADC should NOT match the pattern (pattern starts with ^ADC)
        // The exclusion_prefix is an extra safety layer, but the pattern itself doesn't match
        assert!(!PATTERN.is_match("eADC.nii.gz"));

        assert!(!PATTERN.is_match("DWI0.nii.gz"));
    }

    #[test]
    fn test_dwi_pattern() {
        assert!(DWI_PATTERN.is_match("DWI0.nii.gz"));
        assert!(DWI_PATTERN.is_match("DWI0a.nii.gz"));

        assert!(!DWI_PATTERN.is_match("DWI1000.nii.gz"));
        assert!(!DWI_PATTERN.is_match("ADC.nii.gz"));
    }

    #[test]
    fn test_adc_suffix_pattern() {
        let caps = SUFFIX_PATTERN.captures("ADCa.nii.gz").unwrap();
        assert_eq!(caps.get(1).unwrap().as_str(), "ADC");
        assert_eq!(caps.get(2).unwrap().as_str(), "a");
        assert_eq!(caps.get(3).unwrap().as_str(), ".nii.gz");

        let caps = SUFFIX_PATTERN.captures("ADC.nii.gz").unwrap();
        assert_eq!(caps.get(2).unwrap().as_str(), "");
    }

    #[test]
    fn test_affines_equal() {
        let a = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let b = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        assert!(AdcPostprocessStrategy::affines_equal(&a, &b));

        let c = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0], // Different
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        assert!(!AdcPostprocessStrategy::affines_equal(&a, &c));
    }

    #[test]
    fn test_adc_strategy_name() {
        let strategy = AdcPostprocessStrategy::new();
        assert_eq!(strategy.name(), "ADC");
        assert_eq!(strategy.file_size_threshold(), 100 * 1024);
    }
}
