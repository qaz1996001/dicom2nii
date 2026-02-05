//! ADC DICOM header post-processing strategy
//!
//! Copies spatial headers from DWI1000 series to ADC series.
//!
//! ADC images are derived from DWI data and may have incorrect or missing
//! spatial information. This strategy copies the following tags from DWI1000:
//! - (0028,0030) Pixel Spacing
//! - (0018,0050) Slice Thickness
//! - (0018,0088) Spacing Between Slices
//! - (0020,1041) Slice Location
//! - (0020,0032) Image Position Patient
//! - (0020,0037) Image Orientation Patient

use crate::postprocess::traits::DicomPostprocessStrategy;
use anyhow::{Context, Result};
use dicom::core::Tag;
use dicom::dictionary_std::tags;
use dicom::object::{open_file, FileDicomObject, InMemDicomObject};
use std::path::{Path, PathBuf};
use tracing::{debug, info, warn};

/// ADC series folder name
const ADC_SERIES_NAME: &str = "ADC";
/// DWI1000 series folder name
const DWI1000_SERIES_NAME: &str = "DWI1000";

/// Tags to copy from DWI1000 to ADC
const SPATIAL_TAGS: &[Tag] = &[
    tags::PIXEL_SPACING,             // (0028,0030)
    tags::SLICE_THICKNESS,           // (0018,0050)
    tags::SPACING_BETWEEN_SLICES,    // (0018,0088)
    tags::SLICE_LOCATION,            // (0020,1041)
    tags::IMAGE_POSITION_PATIENT,    // (0020,0032)
    tags::IMAGE_ORIENTATION_PATIENT, // (0020,0037)
];

/// GE private tag for Image Location (used as fallback for sorting)
const GE_IMAGE_LOCATION: Tag = Tag(0x0027, 0x1041);

/// ADC DICOM post-processing strategy
pub struct AdcDicomPostprocessStrategy;

impl AdcDicomPostprocessStrategy {
    pub fn new() -> Self {
        Self
    }

    /// Check if ADC DICOM already has Image Position Patient
    fn has_image_position_patient(dicom: &FileDicomObject<InMemDicomObject>) -> bool {
        if let Ok(elem) = dicom.element(tags::IMAGE_POSITION_PATIENT) {
            // Also check image type for "ADC" in third position
            if let Ok(image_type) = dicom.element(tags::IMAGE_TYPE) {
                if let Ok(values) = image_type.to_str() {
                    let parts: Vec<&str> = values.split('\\').collect();
                    if parts.len() >= 3 && parts[2] == "ADC" {
                        return true;
                    }
                }
            }
            return elem.to_str().is_ok();
        }
        false
    }

    /// Get instance number for sorting DICOM files
    fn get_instance_number(dicom: &FileDicomObject<InMemDicomObject>) -> Option<i32> {
        dicom
            .element(tags::INSTANCE_NUMBER)
            .ok()
            .and_then(|e| e.to_int::<i32>().ok())
    }

    /// Get GE Image Location for sorting (fallback)
    fn get_ge_image_location(dicom: &FileDicomObject<InMemDicomObject>) -> Option<f64> {
        dicom
            .element(GE_IMAGE_LOCATION)
            .ok()
            .and_then(|e| e.to_float64().ok())
    }

    /// Read and sort DICOM files from a series folder
    fn read_sorted_dicoms(
        &self,
        series_folder: &Path,
    ) -> Result<Vec<(FileDicomObject<InMemDicomObject>, PathBuf)>> {
        let mut dicoms: Vec<(FileDicomObject<InMemDicomObject>, PathBuf)> = Vec::new();

        for entry in std::fs::read_dir(series_folder)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            // Check for .dcm extension or no extension (common for DICOM)
            let is_dicom = path.extension().map(|e| e == "dcm").unwrap_or(true);
            if !is_dicom {
                continue;
            }

            match open_file(&path) {
                Ok(dicom) => dicoms.push((dicom, path)),
                Err(e) => {
                    debug!("Skipping non-DICOM file {:?}: {}", path, e);
                    continue;
                }
            }
        }

        // Sort by Instance Number, falling back to GE Image Location
        dicoms.sort_by(|a, b| {
            let num_a = Self::get_instance_number(&a.0)
                .or_else(|| Self::get_ge_image_location(&a.0).map(|f| f as i32));
            let num_b = Self::get_instance_number(&b.0)
                .or_else(|| Self::get_ge_image_location(&b.0).map(|f| f as i32));

            num_a.cmp(&num_b)
        });

        Ok(dicoms)
    }

    /// Copy spatial tags from source to destination DICOM
    fn copy_spatial_tags(
        &self,
        src: &FileDicomObject<InMemDicomObject>,
        dst: &mut FileDicomObject<InMemDicomObject>,
    ) -> bool {
        let mut any_copied = false;

        for &tag in SPATIAL_TAGS {
            if let Ok(elem) = src.element(tag) {
                dst.put(elem.clone());
                any_copied = true;
            }
        }

        any_copied
    }
}

impl Default for AdcDicomPostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl DicomPostprocessStrategy for AdcDicomPostprocessStrategy {
    fn name(&self) -> &'static str {
        "ADCDicomHeaderFix"
    }

    fn process(&self, study_path: &Path) -> Result<()> {
        let adc_folder = study_path.join(ADC_SERIES_NAME);
        let dwi_folder = study_path.join(DWI1000_SERIES_NAME);

        // Check if both folders exist
        if !adc_folder.exists() || !dwi_folder.exists() {
            debug!(
                "ADC or DWI1000 folder not found in {:?}, skipping",
                study_path
            );
            return Ok(());
        }

        info!("Processing ADC DICOM headers in {:?}", study_path);

        // Read and sort DICOM files
        let adc_dicoms = self
            .read_sorted_dicoms(&adc_folder)
            .with_context(|| format!("Failed to read ADC DICOMs from {:?}", adc_folder))?;

        let dwi_dicoms = self
            .read_sorted_dicoms(&dwi_folder)
            .with_context(|| format!("Failed to read DWI1000 DICOMs from {:?}", dwi_folder))?;

        if adc_dicoms.is_empty() || dwi_dicoms.is_empty() {
            debug!("No DICOM files found in ADC or DWI1000 folders");
            return Ok(());
        }

        // Check slice count relationships
        let adc_count = adc_dicoms.len();
        let dwi_count = dwi_dicoms.len();

        debug!("ADC slices: {}, DWI1000 slices: {}", adc_count, dwi_count);

        // Determine which ADC slices need processing
        let mut adc_to_process: Vec<(FileDicomObject<InMemDicomObject>, PathBuf)> = Vec::new();

        if adc_count == dwi_count {
            // 1:1 ratio - process all ADC that don't already have position
            for (dicom, path) in adc_dicoms {
                if !Self::has_image_position_patient(&dicom) {
                    adc_to_process.push((dicom, path));
                } else {
                    // Already has position, stop processing
                    debug!(
                        "ADC {:?} already has Image Position Patient, stopping",
                        path
                    );
                    break;
                }
            }
        } else if adc_count == dwi_count * 2 {
            // 2:1 ratio - filter out ADC slices that already have position
            for (dicom, path) in adc_dicoms {
                if !Self::has_image_position_patient(&dicom) {
                    adc_to_process.push((dicom, path));
                }
            }
        } else {
            warn!(
                "Unexpected ADC/DWI slice count ratio: {}/{}",
                adc_count, dwi_count
            );
            return Ok(());
        }

        // Copy spatial tags from DWI to ADC
        let process_count = adc_to_process.len().min(dwi_dicoms.len());

        for (i, (dwi_dicom, _dwi_path)) in dwi_dicoms.iter().enumerate().take(process_count) {
            let (mut adc_dicom, adc_path) = adc_to_process[i].clone();

            if self.copy_spatial_tags(dwi_dicom, &mut adc_dicom) {
                debug!("Updating ADC spatial headers: {:?}", adc_path);
                adc_dicom
                    .write_to_file(&adc_path)
                    .with_context(|| format!("Failed to write ADC DICOM: {:?}", adc_path))?;
            }
        }

        info!(
            "Updated {} ADC DICOM headers in {:?}",
            process_count, study_path
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_name() {
        let strategy = AdcDicomPostprocessStrategy::new();
        assert_eq!(strategy.name(), "ADCDicomHeaderFix");
    }

    #[test]
    fn test_spatial_tags_defined() {
        // Ensure all spatial tags are valid
        assert_eq!(SPATIAL_TAGS.len(), 6);
        assert_eq!(SPATIAL_TAGS[0], tags::PIXEL_SPACING);
        assert_eq!(SPATIAL_TAGS[1], tags::SLICE_THICKNESS);
    }
}
