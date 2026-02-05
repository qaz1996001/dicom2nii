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
use crate::manager::{ConvertManager, SeriesConversionResult, StudyConversionResult};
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
    /// DTI diffusion directions count
    #[napi(readonly)]
    pub dti_diffusion_directions: Option<u32>,

    // Image Information
    /// Image Type (0008,0008) - e.g., ["ORIGINAL", "PRIMARY", "M"]
    #[napi(readonly)]
    pub image_type: Vec<String>,
    /// Instance Creation Time (0008,0013)
    #[napi(readonly)]
    pub instance_creation_time: Option<String>,
    /// Image Orientation Patient (0020,0037) - direction cosines
    #[napi(readonly)]
    pub image_orientation: Option<Vec<f64>>,
    /// Image Position Patient (0020,0032) - x,y,z coordinates
    #[napi(readonly)]
    pub image_position: Option<Vec<f64>>,

    // Vendor-specific
    /// Scanner model
    #[napi(readonly)]
    pub manufacturer_model: Option<String>,
    /// SWAN Phase Tag (0043,102F) - GE private tag
    #[napi(readonly)]
    pub swan_phase_tag: Option<i32>,
    /// ASL Technique (0043,10A4) - GE private tag
    #[napi(readonly)]
    pub asl_technique: Option<String>,
    /// Conversion Type (0008,0064) - used for ASL COLOR detection
    #[napi(readonly)]
    pub conversion_type: Option<String>,
    /// Functional Processing Name (0051,1002) - used for CBF/rCBF/rCBV/MTT
    #[napi(readonly)]
    pub functional_processing_name: Option<String>,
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

    /// Determine image orientation from direction cosines
    ///
    /// @returns "AXI", "SAG", "COR" (or with "r" suffix for reformatted), or null
    #[napi]
    pub fn get_orientation(&self) -> Option<String> {
        let orientation = self.image_orientation.as_ref()?;
        if orientation.len() < 6 {
            return None;
        }

        let is_reformatted = self.is_reformatted();

        // Calculate absolute values and determine primary axes
        let abs_vals: Vec<f64> = orientation.iter().map(|v| v.abs()).collect();

        // Sort indices by absolute value (descending)
        let mut indices: Vec<usize> = (0..6).collect();
        indices.sort_by(|&a, &b| {
            abs_vals[b]
                .partial_cmp(&abs_vals[a])
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let (i1, i2) = (indices[0], indices[1]);

        // Determine orientation based on dominant axes
        let base = match (i1, i2) {
            (0, 4) | (4, 0) | (0, 1) | (1, 0) => "AXI",
            (1, 5) | (5, 1) | (1, 2) | (2, 1) => "SAG",
            (0, 5) | (5, 0) | (2, 3) | (3, 2) => "COR",
            _ => "AXI", // Default to axial
        };

        Some(if is_reformatted {
            format!("{}r", base)
        } else {
            base.to_string()
        })
    }

    /// Check if this is an original/primary image
    ///
    /// @returns true if first element of image_type is "ORIGINAL"
    #[napi]
    pub fn is_original(&self) -> bool {
        self.image_type
            .first()
            .map(|t| t.to_uppercase() == "ORIGINAL")
            .unwrap_or(false)
    }

    /// Check if this is a derived image
    ///
    /// @returns true if first element of image_type is "DERIVED"
    #[napi]
    pub fn is_derived(&self) -> bool {
        self.image_type
            .first()
            .map(|t| t.to_uppercase() == "DERIVED")
            .unwrap_or(false)
    }

    /// Check if this is a reformatted image
    ///
    /// @returns true if image_type contains "REFORMATTED"
    #[napi]
    pub fn is_reformatted(&self) -> bool {
        self.image_type
            .iter()
            .any(|t| t.to_uppercase() == "REFORMATTED")
    }

    /// Check if T1 FLAIR based on TR/TE thresholds
    ///
    /// @returns true if TR < 3000 and TE < 30
    #[napi]
    pub fn is_t1_flair(&self) -> bool {
        match (self.repetition_time, self.echo_time) {
            (Some(tr), Some(te)) => tr < 3000.0 && te < 30.0,
            _ => false,
        }
    }

    /// Check if T2 FLAIR based on TE and inversion time
    ///
    /// Python reference: TE >= 80 and inversion_time exists
    /// @returns true if TE >= 80 and inversion_time is present
    #[napi]
    pub fn is_t2_flair(&self) -> bool {
        self.echo_time
            .map(|te| te >= 80.0 && self.inversion_time.is_some())
            .unwrap_or(false)
    }

    /// Check if BRAVO/FSPGR sequence (GE T1-weighted 3D)
    ///
    /// Checks pulse_sequence_name for "BRAVO", "FSPGR", or "EFGRE3D"
    /// @returns true if pulse_sequence_name indicates BRAVO sequence
    #[napi]
    pub fn is_bravo(&self) -> bool {
        self.pulse_sequence_name
            .as_ref()
            .map(|s| {
                let upper = s.to_uppercase();
                upper.contains("BRAVO") || upper.contains("FSPGR") || upper.contains("EFGRE3D")
            })
            .unwrap_or(false)
    }

    /// Check if CUBE sequence
    ///
    /// Checks pulse_sequence_name for "CUBE"
    /// @returns true if pulse_sequence_name indicates CUBE sequence
    #[napi]
    pub fn is_cube(&self) -> bool {
        self.pulse_sequence_name
            .as_ref()
            .map(|s| s.to_uppercase().contains("CUBE"))
            .unwrap_or(false)
    }
}

impl From<crate::dicom::DicomMetadata> for JsDicomMetadata {
    fn from(metadata: crate::dicom::DicomMetadata) -> Self {
        Self {
            // Patient Information
            patient_id: metadata.patient_id,
            patient_birth_date: metadata.patient_birth_date,
            patient_sex: metadata.patient_sex,
            patient_age: metadata.patient_age,
            // Study Information
            study_date: metadata.study_date,
            study_time: metadata.study_time,
            accession_number: metadata.accession_number,
            modality: metadata.modality,
            study_description: metadata.study_description,
            // Series Information
            series_date: metadata.series_date,
            series_time: metadata.series_time,
            series_description: metadata.series_description,
            series_number: metadata.series_number,
            // MR-specific Parameters
            mr_acquisition_type: metadata.mr_acquisition_type,
            repetition_time: metadata.repetition_time,
            echo_time: metadata.echo_time,
            inversion_time: metadata.inversion_time,
            contrast_agent: metadata.contrast_agent,
            pulse_sequence_name: metadata.pulse_sequence_name,
            // Diffusion Parameters
            b_value: metadata.b_value,
            dti_diffusion_directions: metadata.dti_diffusion_directions,
            // Image Information
            image_type: metadata.image_type,
            instance_creation_time: metadata.instance_creation_time,
            image_orientation: metadata.image_orientation.map(|a| a.to_vec()),
            image_position: metadata.image_position.map(|a| a.to_vec()),
            // Vendor-specific
            manufacturer_model: metadata.manufacturer_model,
            swan_phase_tag: metadata.swan_phase_tag,
            asl_technique: metadata.asl_technique,
            conversion_type: metadata.conversion_type,
            functional_processing_name: metadata.functional_processing_name,
        }
    }
}

// ============================================================================
// Series Conversion Result
// ============================================================================

/// Result of converting a single DICOM series
///
/// Contains information about the conversion result for a single series.
#[derive(Clone)]
#[napi(js_name = "SeriesConversionResult")]
pub struct JsSeriesConversionResult {
    /// Series UID
    #[napi(readonly)]
    pub series_uid: String,
    /// Identified series name (e.g., "T1BRAVO_AXI")
    #[napi(readonly)]
    pub series_name: String,
    /// Number of files in the series
    #[napi(readonly)]
    pub file_count: u32,
    /// Output NIfTI path (if successful)
    #[napi(readonly)]
    pub output_path: Option<String>,
    /// Whether conversion was successful
    #[napi(readonly)]
    pub success: bool,
    /// Error message if failed
    #[napi(readonly)]
    pub error: Option<String>,
}

impl From<SeriesConversionResult> for JsSeriesConversionResult {
    fn from(result: SeriesConversionResult) -> Self {
        Self {
            series_uid: result.series_uid,
            series_name: result.series_name,
            file_count: result.file_count as u32,
            output_path: result.output_path.map(|p| p.to_string_lossy().to_string()),
            success: result.success,
            error: result.error,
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
    /// Detailed results for each series
    #[napi(readonly)]
    pub series_results: Vec<JsSeriesConversionResult>,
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
            series_results: result
                .series_results
                .into_iter()
                .map(JsSeriesConversionResult::from)
                .collect(),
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
            series_results: vec![],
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
            series_results: vec![],
        };

        assert_eq!(result.success_rate(), 100.0);
        assert!(result.is_complete());
    }

    #[test]
    fn test_js_convert_manager_creation() {
        let manager = JsConvertManager::new();
        assert!(manager.strategy_count() > 0);
    }

    /// Helper to create a default JsDicomMetadata for testing
    fn create_test_metadata() -> JsDicomMetadata {
        JsDicomMetadata {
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
            series_description: None,
            series_number: None,
            mr_acquisition_type: None,
            repetition_time: None,
            echo_time: None,
            inversion_time: None,
            contrast_agent: None,
            pulse_sequence_name: None,
            b_value: None,
            dti_diffusion_directions: None,
            image_type: vec![],
            instance_creation_time: None,
            image_orientation: None,
            image_position: None,
            manufacturer_model: None,
            swan_phase_tag: None,
            asl_technique: None,
            conversion_type: None,
            functional_processing_name: None,
        }
    }

    #[test]
    fn test_js_dicom_metadata_contrast() {
        let mut metadata = create_test_metadata();
        metadata.series_description = Some("T1 +C FLAIR".to_string());

        assert_eq!(metadata.get_contrast(), "CE");
    }

    #[test]
    fn test_js_dicom_metadata_no_contrast() {
        let mut metadata = create_test_metadata();
        metadata.series_description = Some("T1 FLAIR".to_string());

        assert_eq!(metadata.get_contrast(), "NE");
    }

    #[test]
    fn test_js_dicom_metadata_generate_study_folder() {
        let mut metadata = create_test_metadata();
        metadata.patient_id = Some("PAT001".to_string());
        metadata.study_date = Some("20240115".to_string());
        metadata.accession_number = Some("ACC123".to_string());

        assert_eq!(
            metadata.generate_study_folder(),
            "PAT001_20240115_MR_ACC123"
        );
    }

    #[test]
    fn test_js_dicom_metadata_is_original() {
        let mut metadata = create_test_metadata();
        metadata.image_type = vec!["ORIGINAL".to_string(), "PRIMARY".to_string()];

        assert!(metadata.is_original());
        assert!(!metadata.is_derived());
    }

    #[test]
    fn test_js_dicom_metadata_is_derived() {
        let mut metadata = create_test_metadata();
        metadata.image_type = vec!["DERIVED".to_string(), "SECONDARY".to_string()];

        assert!(metadata.is_derived());
        assert!(!metadata.is_original());
    }

    #[test]
    fn test_js_dicom_metadata_is_reformatted() {
        let mut metadata = create_test_metadata();
        metadata.image_type = vec![
            "ORIGINAL".to_string(),
            "PRIMARY".to_string(),
            "REFORMATTED".to_string(),
        ];

        assert!(metadata.is_reformatted());
    }

    #[test]
    fn test_js_dicom_metadata_orientation() {
        let mut metadata = create_test_metadata();
        // Axial orientation direction cosines
        metadata.image_orientation = Some(vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);

        assert_eq!(metadata.get_orientation(), Some("AXI".to_string()));
    }

    #[test]
    fn test_js_dicom_metadata_orientation_reformatted() {
        let mut metadata = create_test_metadata();
        metadata.image_orientation = Some(vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        metadata.image_type = vec!["ORIGINAL".to_string(), "REFORMATTED".to_string()];

        assert_eq!(metadata.get_orientation(), Some("AXIr".to_string()));
    }

    #[test]
    fn test_js_dicom_metadata_is_t1_flair() {
        let mut metadata = create_test_metadata();
        metadata.repetition_time = Some(2500.0);
        metadata.echo_time = Some(20.0);

        assert!(metadata.is_t1_flair());
    }

    #[test]
    fn test_js_dicom_metadata_is_t2_flair() {
        let mut metadata = create_test_metadata();
        metadata.echo_time = Some(100.0);
        metadata.inversion_time = Some(2000.0);

        assert!(metadata.is_t2_flair());
    }

    #[test]
    fn test_js_dicom_metadata_is_bravo() {
        let mut metadata = create_test_metadata();
        metadata.pulse_sequence_name = Some("BRAVO".to_string());

        assert!(metadata.is_bravo());

        metadata.pulse_sequence_name = Some("FSPGR".to_string());
        assert!(metadata.is_bravo());

        metadata.pulse_sequence_name = Some("EFGRE3D".to_string());
        assert!(metadata.is_bravo());
    }

    #[test]
    fn test_js_dicom_metadata_is_cube() {
        let mut metadata = create_test_metadata();
        metadata.pulse_sequence_name = Some("CUBE T2".to_string());

        assert!(metadata.is_cube());
    }

    #[test]
    fn test_js_series_conversion_result() {
        let result = JsSeriesConversionResult {
            series_uid: "1.2.3.4".to_string(),
            series_name: "T1BRAVO_AXI".to_string(),
            file_count: 180,
            output_path: Some("/output/T1BRAVO_AXI.nii.gz".to_string()),
            success: true,
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.series_name, "T1BRAVO_AXI");
    }
}
