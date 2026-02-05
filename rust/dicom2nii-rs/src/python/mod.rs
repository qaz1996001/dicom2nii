//! Python bindings for dicom2nii using PyO3
//!
//! This module provides Python bindings for the core DICOM to NIfTI
//! conversion functionality. It exposes enums, metadata structures,
//! and the conversion manager to Python.
//!
//! # Feature Gate
//!
//! This module is only compiled when the `python` feature is enabled:
//! ```toml
//! [features]
//! python = ["pyo3"]
//! ```
//!
//! # Usage from Python
//!
//! ```python
//! from dicom2nii._native import (
//!     PyModalityEnum,
//!     PyContrastEnum,
//!     PyImageOrientationEnum,
//!     PyDicomMetadata,
//!     PyConvertManager,
//!     PyStudyConversionResult,
//! )
//!
//! # Read DICOM metadata
//! metadata = PyDicomMetadata.from_file("/path/to/dicom/file.dcm")
//! print(f"Patient ID: {metadata.patient_id}")
//!
//! # Convert directory
//! manager = PyConvertManager()
//! result = manager.process_directory("/input/dir", "/output/dir")
//! print(f"Converted {result.successful} series")
//! ```

use pyo3::prelude::*;
use std::path::Path;

use crate::config::{ContrastEnum, ImageOrientationEnum, ModalityEnum};
use crate::dicom::DicomReader;
use crate::manager::{ConvertManager, StudyConversionResult};

// ============================================================================
// Constants
// ============================================================================

/// Library version exposed to Python
const VERSION: &str = env!("CARGO_PKG_VERSION");

// ============================================================================
// Enum Wrappers
// ============================================================================

/// Medical imaging modality enumeration
///
/// Represents the type of imaging modality used to acquire the DICOM data.
///
/// Variants:
///     CT: Computed Tomography
///     MR: Magnetic Resonance Imaging
#[pyclass(name = "ModalityEnum", module = "dicom2nii._native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyModalityEnum {
    CT,
    MR,
}

#[pymethods]
impl PyModalityEnum {
    /// Create a new ModalityEnum from a string
    ///
    /// Args:
    ///     value: String representation ("CT" or "MR")
    ///
    /// Returns:
    ///     ModalityEnum variant
    ///
    /// Raises:
    ///     ValueError: If the string doesn't match any variant
    #[staticmethod]
    fn from_str(value: &str) -> PyResult<Self> {
        match value.to_uppercase().as_str() {
            "CT" => Ok(PyModalityEnum::CT),
            "MR" | "MRI" => Ok(PyModalityEnum::MR),
            _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
                "Unknown modality: {}",
                value
            ))),
        }
    }

    fn __str__(&self) -> &'static str {
        match self {
            PyModalityEnum::CT => "CT",
            PyModalityEnum::MR => "MR",
        }
    }

    fn __repr__(&self) -> String {
        format!("ModalityEnum.{}", self.__str__())
    }

    fn __eq__(&self, other: &Self) -> bool {
        self == other
    }

    fn __hash__(&self) -> u64 {
        match self {
            PyModalityEnum::CT => 0,
            PyModalityEnum::MR => 1,
        }
    }
}

impl From<ModalityEnum> for PyModalityEnum {
    fn from(modality: ModalityEnum) -> Self {
        match modality {
            ModalityEnum::CT => PyModalityEnum::CT,
            ModalityEnum::MR => PyModalityEnum::MR,
        }
    }
}

impl From<PyModalityEnum> for ModalityEnum {
    fn from(modality: PyModalityEnum) -> Self {
        match modality {
            PyModalityEnum::CT => ModalityEnum::CT,
            PyModalityEnum::MR => ModalityEnum::MR,
        }
    }
}

/// Contrast agent status enumeration
///
/// Indicates whether contrast agent was used during the imaging study.
///
/// Variants:
///     CE: Contrast Enhanced
///     NE: Non-Enhanced (no contrast)
#[pyclass(name = "ContrastEnum", module = "dicom2nii._native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyContrastEnum {
    CE,
    NE,
}

#[pymethods]
impl PyContrastEnum {
    /// Create a new ContrastEnum from a string
    ///
    /// Args:
    ///     value: String representation ("CE" or "NE")
    ///
    /// Returns:
    ///     ContrastEnum variant
    ///
    /// Raises:
    ///     ValueError: If the string doesn't match any variant
    #[staticmethod]
    fn from_str(value: &str) -> PyResult<Self> {
        match value.to_uppercase().as_str() {
            "CE" => Ok(PyContrastEnum::CE),
            "NE" => Ok(PyContrastEnum::NE),
            _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
                "Unknown contrast type: {}",
                value
            ))),
        }
    }

    fn __str__(&self) -> &'static str {
        match self {
            PyContrastEnum::CE => "CE",
            PyContrastEnum::NE => "NE",
        }
    }

    fn __repr__(&self) -> String {
        format!("ContrastEnum.{}", self.__str__())
    }

    fn __eq__(&self, other: &Self) -> bool {
        self == other
    }

    fn __hash__(&self) -> u64 {
        match self {
            PyContrastEnum::CE => 0,
            PyContrastEnum::NE => 1,
        }
    }
}

impl From<ContrastEnum> for PyContrastEnum {
    fn from(contrast: ContrastEnum) -> Self {
        match contrast {
            ContrastEnum::CE => PyContrastEnum::CE,
            ContrastEnum::NE => PyContrastEnum::NE,
        }
    }
}

impl From<PyContrastEnum> for ContrastEnum {
    fn from(contrast: PyContrastEnum) -> Self {
        match contrast {
            PyContrastEnum::CE => ContrastEnum::CE,
            PyContrastEnum::NE => ContrastEnum::NE,
        }
    }
}

/// Image orientation/plane enumeration
///
/// Represents the imaging plane orientation, with optional reformatted suffix.
///
/// Variants:
///     AXI: Axial (transverse) - ORIGINAL/PRIMARY
///     SAG: Sagittal - ORIGINAL/PRIMARY
///     COR: Coronal - ORIGINAL/PRIMARY
///     AXIr: Axial reformatted - DERIVED/SECONDARY/REFORMATTED
///     SAGr: Sagittal reformatted - DERIVED/SECONDARY/REFORMATTED
///     CORr: Coronal reformatted - DERIVED/SECONDARY/REFORMATTED
#[pyclass(name = "ImageOrientationEnum", module = "dicom2nii._native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyImageOrientationEnum {
    AXI,
    SAG,
    COR,
    AXIr,
    SAGr,
    CORr,
}

#[pymethods]
impl PyImageOrientationEnum {
    /// Create a new ImageOrientationEnum from a string
    ///
    /// Args:
    ///     value: String representation (e.g., "AXI", "SAGr")
    ///
    /// Returns:
    ///     ImageOrientationEnum variant
    ///
    /// Raises:
    ///     ValueError: If the string doesn't match any variant
    #[staticmethod]
    fn from_str(value: &str) -> PyResult<Self> {
        match value {
            "AXI" => Ok(PyImageOrientationEnum::AXI),
            "SAG" => Ok(PyImageOrientationEnum::SAG),
            "COR" => Ok(PyImageOrientationEnum::COR),
            "AXIr" => Ok(PyImageOrientationEnum::AXIr),
            "SAGr" => Ok(PyImageOrientationEnum::SAGr),
            "CORr" => Ok(PyImageOrientationEnum::CORr),
            _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
                "Unknown orientation: {}",
                value
            ))),
        }
    }

    /// Check if this orientation is a reformatted (derived) image
    ///
    /// Returns:
    ///     bool: True if reformatted, False otherwise
    fn is_reformatted(&self) -> bool {
        matches!(
            self,
            PyImageOrientationEnum::AXIr
                | PyImageOrientationEnum::SAGr
                | PyImageOrientationEnum::CORr
        )
    }

    /// Get the base orientation (without reformatted suffix)
    ///
    /// Returns:
    ///     ImageOrientationEnum: The base orientation
    fn base_orientation(&self) -> PyImageOrientationEnum {
        match self {
            PyImageOrientationEnum::AXIr => PyImageOrientationEnum::AXI,
            PyImageOrientationEnum::SAGr => PyImageOrientationEnum::SAG,
            PyImageOrientationEnum::CORr => PyImageOrientationEnum::COR,
            other => *other,
        }
    }

    fn __str__(&self) -> &'static str {
        match self {
            PyImageOrientationEnum::AXI => "AXI",
            PyImageOrientationEnum::SAG => "SAG",
            PyImageOrientationEnum::COR => "COR",
            PyImageOrientationEnum::AXIr => "AXIr",
            PyImageOrientationEnum::SAGr => "SAGr",
            PyImageOrientationEnum::CORr => "CORr",
        }
    }

    fn __repr__(&self) -> String {
        format!("ImageOrientationEnum.{}", self.__str__())
    }

    fn __eq__(&self, other: &Self) -> bool {
        self == other
    }

    fn __hash__(&self) -> u64 {
        match self {
            PyImageOrientationEnum::AXI => 0,
            PyImageOrientationEnum::SAG => 1,
            PyImageOrientationEnum::COR => 2,
            PyImageOrientationEnum::AXIr => 3,
            PyImageOrientationEnum::SAGr => 4,
            PyImageOrientationEnum::CORr => 5,
        }
    }
}

impl From<ImageOrientationEnum> for PyImageOrientationEnum {
    fn from(orientation: ImageOrientationEnum) -> Self {
        match orientation {
            ImageOrientationEnum::AXI => PyImageOrientationEnum::AXI,
            ImageOrientationEnum::SAG => PyImageOrientationEnum::SAG,
            ImageOrientationEnum::COR => PyImageOrientationEnum::COR,
            ImageOrientationEnum::AXIr => PyImageOrientationEnum::AXIr,
            ImageOrientationEnum::SAGr => PyImageOrientationEnum::SAGr,
            ImageOrientationEnum::CORr => PyImageOrientationEnum::CORr,
        }
    }
}

impl From<PyImageOrientationEnum> for ImageOrientationEnum {
    fn from(orientation: PyImageOrientationEnum) -> Self {
        match orientation {
            PyImageOrientationEnum::AXI => ImageOrientationEnum::AXI,
            PyImageOrientationEnum::SAG => ImageOrientationEnum::SAG,
            PyImageOrientationEnum::COR => ImageOrientationEnum::COR,
            PyImageOrientationEnum::AXIr => ImageOrientationEnum::AXIr,
            PyImageOrientationEnum::SAGr => ImageOrientationEnum::SAGr,
            PyImageOrientationEnum::CORr => ImageOrientationEnum::CORr,
        }
    }
}

// ============================================================================
// DICOM Metadata Wrapper
// ============================================================================

/// DICOM metadata container
///
/// Provides access to commonly used DICOM metadata fields extracted from
/// a DICOM file.
///
/// Attributes:
///     patient_id: Patient identifier
///     patient_birth_date: Patient birth date
///     patient_sex: Patient sex (M/F/O)
///     patient_age: Patient age at study time
///     study_date: Date of the study
///     study_time: Time of the study
///     accession_number: Accession number
///     modality: Imaging modality (CT/MR)
///     study_description: Description of the study
///     series_date: Date of the series
///     series_time: Time of the series
///     series_description: Description of the series
///     series_number: Series number
///     mr_acquisition_type: MR acquisition type (2D/3D)
///     repetition_time: TR in milliseconds
///     echo_time: TE in milliseconds
///     inversion_time: TI in milliseconds
///     contrast_agent: Contrast agent used
///     pulse_sequence_name: Name of the pulse sequence
///     b_value: Diffusion b-value
///     manufacturer_model: Scanner model
#[pyclass(name = "DicomMetadata", module = "dicom2nii._native")]
#[derive(Debug, Clone)]
pub struct PyDicomMetadata {
    // Patient Information
    #[pyo3(get)]
    pub patient_id: Option<String>,
    #[pyo3(get)]
    pub patient_birth_date: Option<String>,
    #[pyo3(get)]
    pub patient_sex: Option<String>,
    #[pyo3(get)]
    pub patient_age: Option<String>,

    // Study Information
    #[pyo3(get)]
    pub study_date: Option<String>,
    #[pyo3(get)]
    pub study_time: Option<String>,
    #[pyo3(get)]
    pub accession_number: Option<String>,
    #[pyo3(get)]
    pub modality: Option<String>,
    #[pyo3(get)]
    pub study_description: Option<String>,

    // Series Information
    #[pyo3(get)]
    pub series_date: Option<String>,
    #[pyo3(get)]
    pub series_time: Option<String>,
    #[pyo3(get)]
    pub series_description: Option<String>,
    #[pyo3(get)]
    pub series_number: Option<i32>,

    // MR-specific Parameters
    #[pyo3(get)]
    pub mr_acquisition_type: Option<String>,
    #[pyo3(get)]
    pub repetition_time: Option<f64>,
    #[pyo3(get)]
    pub echo_time: Option<f64>,
    #[pyo3(get)]
    pub inversion_time: Option<f64>,
    #[pyo3(get)]
    pub contrast_agent: Option<String>,
    #[pyo3(get)]
    pub pulse_sequence_name: Option<String>,

    // Diffusion Parameters
    #[pyo3(get)]
    pub b_value: Option<i32>,
    #[pyo3(get)]
    pub dti_diffusion_directions: Option<u32>,

    // Image Classification
    #[pyo3(get)]
    pub image_type: Vec<String>,

    // Vendor-specific
    #[pyo3(get)]
    pub manufacturer_model: Option<String>,
}

#[pymethods]
impl PyDicomMetadata {
    /// Read DICOM metadata from a file
    ///
    /// Args:
    ///     path: Path to the DICOM file
    ///
    /// Returns:
    ///     DicomMetadata: Extracted metadata
    ///
    /// Raises:
    ///     IOError: If the file cannot be read
    ///     ValueError: If the file is not a valid DICOM file
    #[staticmethod]
    fn from_file(path: &str) -> PyResult<Self> {
        let path = Path::new(path);
        let metadata = DicomReader::read_metadata(path).map_err(|e| {
            pyo3::exceptions::PyIOError::new_err(format!("Failed to read DICOM file: {}", e))
        })?;

        Ok(Self::from(metadata))
    }

    /// Get the parsed modality enum
    ///
    /// Returns:
    ///     ModalityEnum or None: The modality if valid
    fn modality_enum(&self) -> Option<PyModalityEnum> {
        self.modality.as_ref().and_then(|m| match m.as_str() {
            "CT" => Some(PyModalityEnum::CT),
            "MR" | "MRI" => Some(PyModalityEnum::MR),
            _ => None,
        })
    }

    /// Get the contrast status
    ///
    /// Returns:
    ///     ContrastEnum: CE if contrast was used, NE otherwise
    fn get_contrast(&self) -> PyContrastEnum {
        // Check contrast agent tag
        if self.contrast_agent.is_some() {
            return PyContrastEnum::CE;
        }

        // Check series description for +C or C+
        if let Some(ref desc) = self.series_description {
            let upper = desc.to_uppercase();
            if upper.contains("+C") || upper.contains("C+") {
                return PyContrastEnum::CE;
            }
        }

        PyContrastEnum::NE
    }

    /// Generate a study folder name from metadata
    ///
    /// Returns:
    ///     str: Folder name in format "PatientID_StudyDate_Modality_AccessionNumber"
    fn generate_study_folder(&self) -> String {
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

    fn __repr__(&self) -> String {
        format!(
            "DicomMetadata(patient_id={:?}, study_date={:?}, series_description={:?}, modality={:?})",
            self.patient_id, self.study_date, self.series_description, self.modality
        )
    }

    fn __str__(&self) -> String {
        self.__repr__()
    }
}

impl From<crate::dicom::DicomMetadata> for PyDicomMetadata {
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
            dti_diffusion_directions: metadata.dti_diffusion_directions,
            image_type: metadata.image_type,
            manufacturer_model: metadata.manufacturer_model,
        }
    }
}

// ============================================================================
// Study Conversion Result Wrapper
// ============================================================================

/// Result of processing a complete study
///
/// Contains information about the conversion results for all series
/// in a study.
///
/// Attributes:
///     study_folder: Name of the output study folder
///     patient_id: Patient identifier
///     study_date: Date of the study
///     total_files: Total number of DICOM files processed
///     total_series: Total number of series identified
///     successful: Number of successfully converted series
///     failed: Number of failed conversions
#[pyclass(name = "StudyConversionResult", module = "dicom2nii._native")]
#[derive(Debug, Clone)]
pub struct PyStudyConversionResult {
    #[pyo3(get)]
    pub study_folder: String,
    #[pyo3(get)]
    pub patient_id: Option<String>,
    #[pyo3(get)]
    pub study_date: Option<String>,
    #[pyo3(get)]
    pub total_files: usize,
    #[pyo3(get)]
    pub total_series: usize,
    #[pyo3(get)]
    pub successful: usize,
    #[pyo3(get)]
    pub failed: usize,
}

#[pymethods]
impl PyStudyConversionResult {
    /// Check if all conversions were successful
    ///
    /// Returns:
    ///     bool: True if all series converted successfully
    fn is_complete(&self) -> bool {
        self.failed == 0 && self.successful > 0
    }

    /// Get the success rate as a percentage
    ///
    /// Returns:
    ///     float: Success rate (0.0 to 100.0)
    fn success_rate(&self) -> f64 {
        if self.total_series == 0 {
            return 0.0;
        }
        (self.successful as f64 / self.total_series as f64) * 100.0
    }

    fn __repr__(&self) -> String {
        format!(
            "StudyConversionResult(study_folder={:?}, patient_id={:?}, \
             total_files={}, total_series={}, successful={}, failed={})",
            self.study_folder,
            self.patient_id,
            self.total_files,
            self.total_series,
            self.successful,
            self.failed
        )
    }

    fn __str__(&self) -> String {
        format!(
            "Study: {} | Files: {} | Series: {} | Success: {}/{} ({:.1}%)",
            self.study_folder,
            self.total_files,
            self.total_series,
            self.successful,
            self.total_series,
            self.success_rate()
        )
    }
}

impl From<StudyConversionResult> for PyStudyConversionResult {
    fn from(result: StudyConversionResult) -> Self {
        Self {
            study_folder: result.study_folder,
            patient_id: result.patient_id,
            study_date: result.study_date,
            total_files: result.total_files,
            total_series: result.total_series,
            successful: result.successful,
            failed: result.failed,
        }
    }
}

// ============================================================================
// Convert Manager Wrapper
// ============================================================================

/// DICOM to NIfTI conversion manager
///
/// Orchestrates the conversion pipeline: DICOM reading, series recognition,
/// and NIfTI conversion.
///
/// Example:
///     ```python
///     manager = PyConvertManager()
///     result = manager.process_directory("/input", "/output")
///     print(f"Converted {result.successful} series")
///     ```
#[pyclass(name = "ConvertManager", module = "dicom2nii._native")]
pub struct PyConvertManager {
    inner: ConvertManager,
}

#[pymethods]
impl PyConvertManager {
    /// Create a new conversion manager
    ///
    /// Returns:
    ///     ConvertManager: A new manager instance with default strategies
    #[new]
    fn new() -> Self {
        Self {
            inner: ConvertManager::new(),
        }
    }

    /// Process a directory of DICOM files
    ///
    /// Scans the input directory for DICOM files, groups them by series,
    /// identifies each series type, and converts them to NIfTI format.
    ///
    /// Args:
    ///     input_dir: Path to the input directory containing DICOM files
    ///     output_dir: Path to the output directory for NIfTI files
    ///
    /// Returns:
    ///     StudyConversionResult: Results of the conversion
    ///
    /// Raises:
    ///     IOError: If directories cannot be accessed
    ///     RuntimeError: If conversion fails
    fn process_directory(
        &self,
        input_dir: &str,
        output_dir: &str,
    ) -> PyResult<PyStudyConversionResult> {
        let result = self
            .inner
            .process_directory(input_dir, output_dir)
            .map_err(|e| {
                pyo3::exceptions::PyRuntimeError::new_err(format!("Conversion failed: {}", e))
            })?;

        Ok(PyStudyConversionResult::from(result))
    }

    /// Identify the series type of a single DICOM file
    ///
    /// Args:
    ///     path: Path to the DICOM file
    ///
    /// Returns:
    ///     str: The identified series name, or "unknown" if not recognized
    ///
    /// Raises:
    ///     IOError: If the file cannot be read
    fn identify_series(&self, path: &str) -> PyResult<String> {
        let result = self.inner.identify_series(path).map_err(|e| {
            pyo3::exceptions::PyIOError::new_err(format!("Failed to identify series: {}", e))
        })?;

        Ok(match result {
            crate::strategies::ProcessingResult::Matched { series_name, .. } => series_name,
            crate::strategies::ProcessingResult::Skip { reason } => {
                format!("skipped: {}", reason)
            }
            crate::strategies::ProcessingResult::NotMatched => "unknown".to_string(),
        })
    }

    /// Get the number of registered strategies
    ///
    /// Returns:
    ///     int: Number of strategies in the registry
    fn strategy_count(&self) -> usize {
        self.inner.strategy_registry().strategies().len()
    }

    fn __repr__(&self) -> String {
        format!(
            "ConvertManager(strategies={})",
            self.inner.strategy_registry().strategies().len()
        )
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
// Module Registration
// ============================================================================

/// Initialize the dicom2nii native module
///
/// This function is called by PyO3 to register the module and its contents
/// with the Python interpreter.
#[pymodule]
#[pyo3(name = "_native")]
pub fn dicom2nii_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Add version constant
    m.add("__version__", VERSION)?;

    // Add enums
    m.add_class::<PyModalityEnum>()?;
    m.add_class::<PyContrastEnum>()?;
    m.add_class::<PyImageOrientationEnum>()?;

    // Add data classes
    m.add_class::<PyDicomMetadata>()?;
    m.add_class::<PyStudyConversionResult>()?;

    // Add manager
    m.add_class::<PyConvertManager>()?;

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modality_enum_conversion() {
        let rust_ct = ModalityEnum::CT;
        let py_ct: PyModalityEnum = rust_ct.into();
        assert_eq!(py_ct.__str__(), "CT");

        let back: ModalityEnum = py_ct.into();
        assert_eq!(back, ModalityEnum::CT);
    }

    #[test]
    fn test_contrast_enum_conversion() {
        let rust_ce = ContrastEnum::CE;
        let py_ce: PyContrastEnum = rust_ce.into();
        assert_eq!(py_ce.__str__(), "CE");
    }

    #[test]
    fn test_orientation_enum_conversion() {
        let rust_axi = ImageOrientationEnum::AXI;
        let py_axi: PyImageOrientationEnum = rust_axi.into();
        assert_eq!(py_axi.__str__(), "AXI");
        assert!(!py_axi.is_reformatted());

        let py_axir = PyImageOrientationEnum::AXIr;
        assert!(py_axir.is_reformatted());
        assert_eq!(py_axir.base_orientation().__str__(), "AXI");
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("test123"), "test123");
        assert_eq!(sanitize_filename("test/file"), "test_file");
        assert_eq!(sanitize_filename("test:file*name"), "test_file_name");
    }

    #[test]
    fn test_study_conversion_result_success_rate() {
        let result = PyStudyConversionResult {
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
        let result = PyStudyConversionResult {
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
}
