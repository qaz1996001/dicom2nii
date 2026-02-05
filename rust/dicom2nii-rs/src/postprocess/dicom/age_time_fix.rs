//! MR DICOM Age/Time post-processing strategy
//!
//! Normalizes DICOM metadata formats:
//! - Patient Age (0010,1010): "57Y" -> "057Y"
//! - Study/Series/Acquisition/Content Time: "141107.123" -> "141107"

use crate::postprocess::dicom::is_excluded_series;
use crate::postprocess::traits::{validate_age, validate_time, DicomPostprocessStrategy};
use anyhow::Result;
use dicom::core::DataElement;
use dicom::dictionary_std::tags;
use dicom::object::{open_file, FileDicomObject, InMemDicomObject};
use std::path::Path;
use tracing::{debug, warn};

/// MR DICOM post-processing strategy for Age/Time normalization
pub struct MrDicomPostprocessStrategy;

impl MrDicomPostprocessStrategy {
    pub fn new() -> Self {
        Self
    }

    /// Revise patient age tag to 3-digit format with 'Y' suffix
    fn revise_age(&self, dicom: &mut FileDicomObject<InMemDicomObject>) -> bool {
        // (0010,1010) Patient Age - should be "057Y" format
        if let Ok(elem) = dicom.element(tags::PATIENT_AGE) {
            if let Ok(age_str) = elem.to_str() {
                let (modified, new_value) = validate_age(&age_str);
                if modified {
                    let new_elem = DataElement::new(
                        tags::PATIENT_AGE,
                        dicom::core::VR::AS,
                        dicom::core::value::PrimitiveValue::from(new_value.as_str()),
                    );
                    dicom.put(new_elem);
                    return true;
                }
            }
        }
        false
    }

    /// Revise time tags to 6-digit format without fractional seconds
    fn revise_time(&self, dicom: &mut FileDicomObject<InMemDicomObject>) -> bool {
        let time_tags = [
            tags::STUDY_TIME,       // (0008,0030)
            tags::SERIES_TIME,      // (0008,0031)
            tags::ACQUISITION_TIME, // (0008,0032)
            tags::CONTENT_TIME,     // (0008,0033)
        ];

        let mut any_modified = false;

        for tag in time_tags {
            if let Ok(elem) = dicom.element(tag) {
                if let Ok(time_str) = elem.to_str() {
                    // Split on '.' to get integer part
                    let int_part = time_str.split('.').next().unwrap_or(&time_str);
                    let (modified, new_value) = validate_time(int_part);
                    if modified {
                        let new_elem = DataElement::new(
                            tag,
                            dicom::core::VR::TM,
                            dicom::core::value::PrimitiveValue::from(new_value.as_str()),
                        );
                        dicom.put(new_elem);
                        any_modified = true;
                    }
                }
            }
        }

        any_modified
    }

    /// Get list of series folders to process (excluding certain series)
    fn get_series_folder_list(&self, study_path: &Path) -> Result<Vec<std::path::PathBuf>> {
        let mut folders = Vec::new();

        for entry in std::fs::read_dir(study_path)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    // Skip .meta directory and excluded series
                    if name != ".meta" && !is_excluded_series(name) {
                        folders.push(path);
                    }
                }
            }
        }

        Ok(folders)
    }
}

impl Default for MrDicomPostprocessStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl DicomPostprocessStrategy for MrDicomPostprocessStrategy {
    fn name(&self) -> &'static str {
        "MRDicomAgeTimeFix"
    }

    fn process(&self, study_path: &Path) -> Result<()> {
        let series_folders = self.get_series_folder_list(study_path)?;

        for series_folder in series_folders {
            debug!("Processing series folder: {:?}", series_folder);

            // Process each DICOM file in the series folder
            for entry in std::fs::read_dir(&series_folder)? {
                let entry = entry?;
                let path = entry.path();

                if !path.is_file() {
                    continue;
                }

                // Check if it's a DICOM file (typically .dcm extension)
                let is_dicom = path.extension().map(|e| e == "dcm").unwrap_or(false)
                    || path.extension().is_none(); // DICOM files often have no extension

                if !is_dicom {
                    continue;
                }

                match open_file(&path) {
                    Ok(mut dicom) => {
                        let age_modified = self.revise_age(&mut dicom);
                        let time_modified = self.revise_time(&mut dicom);

                        if age_modified || time_modified {
                            debug!("Saving modified DICOM: {:?}", path);
                            dicom.write_to_file(&path)?;
                        }
                    }
                    Err(e) => {
                        warn!("Failed to read DICOM file {:?}: {}", path, e);
                        continue;
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_name() {
        let strategy = MrDicomPostprocessStrategy::new();
        assert_eq!(strategy.name(), "MRDicomAgeTimeFix");
    }
}
