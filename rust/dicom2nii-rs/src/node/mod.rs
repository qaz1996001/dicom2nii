//! Node.js bindings for dicom2nii using NAPI-RS
//!
//! This module provides Node.js bindings for the core DICOM to NIfTI
//! conversion functionality. It exposes metadata structures and the
//! conversion manager to JavaScript/TypeScript applications.
//!
//! # Feature Gate
//!
//! This module is only compiled when the `node` feature is enabled:
//! ```toml
//! [features]
//! node = ["napi", "napi-derive"]
//! ```
//!
//! # Usage from JavaScript/TypeScript
//!
//! ```javascript
//! const {
//!     JsDicomMetadata,
//!     JsConvertManager,
//!     JsStudyConversionResult,
//!     getVersion,
//!     convertDirectory,
//! } = require('dicom2nii');
//!
//! // Read DICOM metadata
//! const metadata = JsDicomMetadata.fromFile('/path/to/dicom/file.dcm');
//! console.log(`Patient ID: ${metadata.patientId}`);
//!
//! // Convert directory
//! const manager = new JsConvertManager();
//! const result = await manager.processDirectory('/input/dir', '/output/dir');
//! console.log(`Converted ${result.successful} series`);
//!
//! // Convenience function
//! const result2 = await convertDirectory('/input', '/output');
//! ```

use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::path::Path;

use crate::dicom::DicomReader;
use crate::manager::{ConvertManager, StudyConversionResult};
use crate::strategies::ProcessingResult;

// ============================================================================
// Constants
// ============================================================================

/// Library version exposed to JavaScript
const VERSION: &str = env!("CARGO_PKG_VERSION");

// ============================================================================
// Module-level Functions
// ============================================================================

/// Get the library version
///
/// @returns The version string (e.g., "0.1.0")
#[napi]
pub fn get_version() -> String {
    VERSION.to_string()
}

/// Convenience function to convert a DICOM directory to NIfTI format
///
/// This is a shorthand for creating a JsConvertManager and calling processDirectory.
///
/// @param inputDir - Path to the input directory containing DICOM files
/// @param outputDir - Path to the output directory for NIfTI files
/// @returns Promise resolving to conversion results
#[napi]
pub async fn convert_directory(
    input_dir: String,
    output_dir: String,
) -> Result<JsStudyConversionResult> {
    // Run the blocking conversion in a separate thread
    let result = tokio::task::spawn_blocking(move || {
        let manager = ConvertManager::new();
        manager.process_directory(&input_dir, &output_dir)
    })
    .await
    .map_err(|e| Error::new(Status::GenericFailure, format!("Task join error: {}", e)))?
    .map_err(|e| Error::new(Status::GenericFailure, format!("Conversion failed: {}", e)))?;

    Ok(JsStudyConversionResult::from(result))
}

// ============================================================================
// DICOM Metadata
// ============================================================================

/// DICOM metadata container
///
/// Provides access to commonly used DICOM metadata fields extracted from
/// a DICOM file.
#[napi(js_name = "DicomMetadata")]
pub struct JsDicomMetadata {
    // Patient Information
    /// Patient identifier
    #[napi(readonly)]
    pub patient_id: Option<String>,
    /// Patient birth date
    #[napi(readonly)]
    pub patient_birth_date: Option<String>,
    /// Patient sex (M/F/O)
    #[napi(readonly)]
    pub patient_sex: Option<String>,
    /// Patient age at study time
    #[napi(readonly)]
    pub patient_age: Option<String>,

    // Study Information
    /// Date of the study
    #[napi(readonly)]
    pub study_date: Option<String>,
    /// Time of the study
    #[napi(readonly)]
    pub study_time: Option<String>,
    /// Accession number
    #[napi(readonly)]
    pub accession_number: Option<String>,
    /// Imaging modality (CT/MR)
    #[napi(readonly)]
    pub modality: Option<String>,
    /// Description of the study
    #[napi(readonly)]
    pub study_description: Option<String>,

    // Series Information
    /// Date of the series
    #[napi(readonly)]
    pub series_date: Option<String>,
    /// Time of the series
    #[napi(readonly)]
    pub series_time: Option<String>,
    /// Description of the series
    #[napi(readonly)]
    pub series_description: Option<String>,
    /// Series number
    #[napi(readonly)]
    pub series_number: Option<i32>,

    // MR-specific Parameters
    /// MR acquisition type (2D/3D)
    #[napi(readonly)]
    pub mr_acquisition_type: Option<String>,
    /// TR in milliseconds
    #[napi(readonly)]
    pub repetition_time: Option<f64>,
    /// TE in milliseconds
    #[napi(readonly)]
    pub echo_time: Option<f64>,
    /// TI in milliseconds
    #[napi(readonly)]
    pub inversion_time: Option<f64>,
    /// Contrast agent used
    #[napi(readonly)]
    pub contrast_agent: Option<String>,
    /// Name of the pulse sequence
    #[napi(readonly)]
    pub pulse_sequence_name: Option<String>,

    // Diffusion Parameters
    /// Diffusion b-value
    #[napi(readonly)]
    pub b_value: Option<i32>,

    // Vendor-specific
    /// Scanner model
    #[napi(readonly)]
    pub manufacturer_model: Option<String>,
}

#[napi]
impl JsDicomMetadata {
    /// Read DICOM metadata from a file
    ///
    /// @param path - Path to the DICOM file
    /// @returns DicomMetadata object with extracted fields
    /// @throws Error if the file cannot be read or is not a valid DICOM file
    #[napi(factory)]
    pub fn from_file(path: String) -> Result<Self> {
        let path = Path::new(&path);
        let metadata = DicomReader::read_metadata(path).map_err(|e| {
            Error::new(
                Status::GenericFailure,
                format!("Failed to read DICOM file: {}", e),
            )
        })?;

        Ok(Self::from(metadata))
    }

    /// Get the parsed modality as a string
    ///
    /// @returns The modality ("CT" or "MR") or null if not valid
    #[napi]
    pub fn get_modality_string(&self) -> Option<String> {
        self.modality.as_ref().and_then(|m| match m.as_str() {
            "CT" => Some("CT".to_string()),
            "MR" | "MRI" => Some("MR".to_string()),
            _ => None,
        })
    }

    /// Get the contrast status
    ///
    /// @returns "CE" if contrast was used, "NE" otherwise
    #[napi]
    pub fn get_contrast(&self) -> String {
        // Check contrast agent tag
        if self.contrast_agent.is_some() {
            return "CE".to_string();
        }

        // Check series description for +C or C+
        if let Some(ref desc) = self.series_description {
            let upper = desc.to_uppercase();
            if upper.contains("+C") || upper.contains("C+") {
                return "CE".to_string();
            }
        }

        "NE".to_string()
    }

    /// Generate a study folder name from metadata
    ///
    /// @returns Folder name in format "PatientID_StudyDate_Modality_AccessionNumber"
    #[napi]
    pub fn generate_study_folder(&self) -> String {
        let patient_id = self.patient_id.as_deref().unwrap_or("UNKNOWN");
        let study_date = self.study_date.as_deref().unwrap_or("19700101");
        let modality = self.modality.as_deref().unwrap_or("XX");
        let accession = self.accession_number.as_deref().unwrap_or("0");

        format!(
            "{}_{}_{}_{}",
            sanitize_filename(patient_id),
            sanitize_filename(study_date),
            sanitize_filename(modality),
            sanitize_filename(accession)
        )
    }
}

impl From<crate::dicom::DicomMetadata> for JsDicomMetadata {
    fn from(metadata: crate::dicom::DicomMetadata) -> Self {
        Self {
            patient_id: metadata.patient_id,
            patient_birth_date: metadata.patient_birth_date,
            patient_sex: metadata.patient_sex,
            patient_age: metadata.patient_age,
            study_date: metadata.study_date,
            study_time: metadata.study_time,
            accession_number: metadata.accession_number,
            modality: metadata.modality,
            study_description: metadata.study_description,
            series_date: metadata.series_date,
            series_time: metadata.series_time,
            series_description: metadata.series_description,
            series_number: metadata.series_number,
            mr_acquisition_type: metadata.mr_acquisition_type,
            repetition_time: metadata.repetition_time,
            echo_time: metadata.echo_time,
            inversion_time: metadata.inversion_time,
            contrast_agent: metadata.contrast_agent,
            pulse_sequence_name: metadata.pulse_sequence_name,
            b_value: metadata.b_value,
            manufacturer_model: metadata.manufacturer_model,
        }
    }
}

// ============================================================================
// Study Conversion Result
// ============================================================================

/// Result of processing a complete study
///
/// Contains information about the conversion results for all series
/// in a study.
#[napi(js_name = "StudyConversionResult")]
pub struct JsStudyConversionResult {
    /// Name of the output study folder
    #[napi(readonly)]
    pub study_folder: String,
    /// Patient identifier
    #[napi(readonly)]
    pub patient_id: Option<String>,
    /// Date of the study
    #[napi(readonly)]
    pub study_date: Option<String>,
    /// Total number of DICOM files processed
    #[napi(readonly)]
    pub total_files: u32,
    /// Total number of series identified
    #[napi(readonly)]
    pub total_series: u32,
    /// Number of successfully converted series
    #[napi(readonly)]
    pub successful: u32,
    /// Number of failed conversions
    #[napi(readonly)]
    pub failed: u32,
}

#[napi]
impl JsStudyConversionResult {
    /// Check if all conversions were successful
    ///
    /// @returns True if all series converted successfully
    #[napi]
    pub fn is_complete(&self) -> bool {
        self.failed == 0 && self.successful > 0
    }

    /// Get the success rate as a percentage
    ///
    /// @returns Success rate (0.0 to 100.0)
    #[napi]
    pub fn success_rate(&self) -> f64 {
        if self.total_series == 0 {
            return 0.0;
        }
        (self.successful as f64 / self.total_series as f64) * 100.0
    }
}

impl From<StudyConversionResult> for JsStudyConversionResult {
    fn from(result: StudyConversionResult) -> Self {
        Self {
            study_folder: result.study_folder,
            patient_id: result.patient_id,
            study_date: result.study_date,
            total_files: result.total_files as u32,
            total_series: result.total_series as u32,
            successful: result.successful as u32,
            failed: result.failed as u32,
        }
    }
}

// ============================================================================
// Convert Manager
// ============================================================================

/// DICOM to NIfTI conversion manager
///
/// Orchestrates the conversion pipeline: DICOM reading, series recognition,
/// and NIfTI conversion.
///
/// @example
/// ```javascript
/// const manager = new JsConvertManager();
/// const result = await manager.processDirectory('/input', '/output');
/// console.log(`Converted ${result.successful} series`);
/// ```
#[napi(js_name = "ConvertManager")]
pub struct JsConvertManager {
    inner: ConvertManager,
}

#[napi]
impl JsConvertManager {
    /// Create a new conversion manager
    ///
    /// @returns A new manager instance with default strategies
    #[napi(constructor)]
    pub fn new() -> Self {
        Self {
            inner: ConvertManager::new(),
        }
    }

    /// Process a directory of DICOM files
    ///
    /// Scans the input directory for DICOM files, groups them by series,
    /// identifies each series type, and converts them to NIfTI format.
    ///
    /// @param inputDir - Path to the input directory containing DICOM files
    /// @param outputDir - Path to the output directory for NIfTI files
    /// @returns Promise resolving to conversion results
    /// @throws Error if directories cannot be accessed or conversion fails
    #[napi]
    pub async fn process_directory(
        &self,
        input_dir: String,
        output_dir: String,
    ) -> Result<JsStudyConversionResult> {
        // Clone the inner manager for the blocking task
        // Note: ConvertManager doesn't implement Clone, so we create a new one
        let result = tokio::task::spawn_blocking(move || {
            let manager = ConvertManager::new();
            manager.process_directory(&input_dir, &output_dir)
        })
        .await
        .map_err(|e| Error::new(Status::GenericFailure, format!("Task join error: {}", e)))?
        .map_err(|e| Error::new(Status::GenericFailure, format!("Conversion failed: {}", e)))?;

        Ok(JsStudyConversionResult::from(result))
    }

    /// Identify the series type of a single DICOM file
    ///
    /// @param path - Path to the DICOM file
    /// @returns Promise resolving to the identified series name, or "unknown" if not recognized
    /// @throws Error if the file cannot be read
    #[napi]
    pub async fn identify_series(&self, path: String) -> Result<String> {
        let result = tokio::task::spawn_blocking(move || {
            let manager = ConvertManager::new();
            manager.identify_series(&path)
        })
        .await
        .map_err(|e| Error::new(Status::GenericFailure, format!("Task join error: {}", e)))?
        .map_err(|e| {
            Error::new(
                Status::GenericFailure,
                format!("Failed to identify series: {}", e),
            )
        })?;

        Ok(match result {
            ProcessingResult::Matched { series_name, .. } => series_name,
            ProcessingResult::Skip { reason } => format!("skipped: {}", reason),
            ProcessingResult::NotMatched => "unknown".to_string(),
        })
    }

    /// Get the number of registered strategies
    ///
    /// @returns Number of strategies in the registry
    #[napi]
    pub fn strategy_count(&self) -> u32 {
        self.inner.strategy_registry().strategies().len() as u32
    }
}

impl Default for JsConvertManager {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Sanitize a string for use as a filename
fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_version() {
        let version = get_version();
        assert!(!version.is_empty());
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test123"), "test123");
        assert_eq!(sanitize_filename("test/file"), "test_file");
        assert_eq!(sanitize_filename("test:file*name"), "test_file_name");
    }

    #[test]
    fn test_study_conversion_result_success_rate() {
        let result = JsStudyConversionResult {
            study_folder: "test".to_string(),
            patient_id: None,
            study_date: None,
            total_files: 100,
            total_series: 10,
            successful: 8,
            failed: 2,
        };

        assert_eq!(result.success_rate(), 80.0);
        assert!(!result.is_complete());
    }

    #[test]
    fn test_study_conversion_result_complete() {
        let result = JsStudyConversionResult {
            study_folder: "test".to_string(),
            patient_id: None,
            study_date: None,
            total_files: 100,
            total_series: 10,
            successful: 10,
            failed: 0,
        };

        assert_eq!(result.success_rate(), 100.0);
        assert!(result.is_complete());
    }

    #[test]
    fn test_js_convert_manager_creation() {
        let manager = JsConvertManager::new();
        assert!(manager.strategy_count() > 0);
    }

    #[test]
    fn test_js_dicom_metadata_contrast() {
        let metadata = JsDicomMetadata {
            patient_id: None,
            patient_birth_date: None,
            patient_sex: None,
            patient_age: None,
            study_date: None,
            study_time: None,
            accession_number: None,
            modality: Some("MR".to_string()),
            study_description: None,
            series_date: None,
            series_time: None,
            series_description: Some("T1 +C FLAIR".to_string()),
            series_number: None,
            mr_acquisition_type: None,
            repetition_time: None,
            echo_time: None,
            inversion_time: None,
            contrast_agent: None,
            pulse_sequence_name: None,
            b_value: None,
            manufacturer_model: None,
        };

        assert_eq!(metadata.get_contrast(), "CE");
    }

    #[test]
    fn test_js_dicom_metadata_no_contrast() {
        let metadata = JsDicomMetadata {
            patient_id: None,
            patient_birth_date: None,
            patient_sex: None,
            patient_age: None,
            study_date: None,
            study_time: None,
            accession_number: None,
            modality: Some("MR".to_string()),
            study_description: None,
            series_date: None,
            series_time: None,
            series_description: Some("T1 FLAIR".to_string()),
            series_number: None,
            mr_acquisition_type: None,
            repetition_time: None,
            echo_time: None,
            inversion_time: None,
            contrast_agent: None,
            pulse_sequence_name: None,
            b_value: None,
            manufacturer_model: None,
        };

        assert_eq!(metadata.get_contrast(), "NE");
    }

    #[test]
    fn test_js_dicom_metadata_generate_study_folder() {
        let metadata = JsDicomMetadata {
            patient_id: Some("PAT001".to_string()),
            patient_birth_date: None,
            patient_sex: None,
            patient_age: None,
            study_date: Some("20240115".to_string()),
            study_time: None,
            accession_number: Some("ACC123".to_string()),
            modality: Some("MR".to_string()),
            study_description: None,
            series_date: None,
            series_time: None,
            series_description: None,
            series_number: None,
            mr_acquisition_type: None,
            repetition_time: None,
            echo_time: None,
            inversion_time: None,
            contrast_agent: None,
            pulse_sequence_name: None,
            b_value: None,
            manufacturer_model: None,
        };

        assert_eq!(
            metadata.generate_study_folder(),
            "PAT001_20240115_MR_ACC123"
        );
    }
}
