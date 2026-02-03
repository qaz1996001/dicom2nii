//! DICOM Download Library
//!
//! This crate provides functionality for downloading DICOM files from Orthanc PACS servers
//! with intelligent series filtering, conversion support, and comprehensive error handling.
//!
//! # Features
//!
//! - **Orthanc Integration**: Query and download studies/series via Orthanc REST API
//! - **C-MOVE Support**: Initiate DICOM C-MOVE operations to transfer data
//! - **Series Analysis**: Intelligent series type detection and filtering
//! - **DICOM Validation**: Check and fix common DICOM organization issues (DWI, ADC)
//! - **NIfTI Conversion**: Integration with dcm2niix for DICOM to NIfTI conversion
//!
//! # Example
//!
//! ```ignore
//! use dicom_download::{OrthancClient, AnalysisConfig};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let client = OrthancClient::new(
//!         "http://localhost:8042",
//!         "http://localhost:8000/api/analyze",
//!         "TARGET_AET",
//!         Some("username".to_string()),
//!         Some("password".to_string()),
//!     )?;
//!
//!     let study_uid = client.find_study_by_accession("12345", "PACS").await?;
//!     println!("Found study: {}", study_uid);
//!
//!     Ok(())
//! }
//! ```

pub mod checker;
pub mod client;
pub mod config;
pub mod converter;
pub mod processor;

// Re-export main types for convenience
pub use checker::{
    check_adc_series, check_dwi_series, execute_actions, run_check,
    write_csv_report as write_check_csv_report, write_json_report as write_check_json_report,
    ActionType, CheckReport, CheckSummary, CheckType, FileAction, SeriesCheckResult,
    StudyCheckResult,
};
pub use client::{
    parse_dicom_study_info, DicomStudyInfo, DownloadPlan, OrthancClient, SeriesDownloadPlan,
    SeriesMeta,
};
pub use config::{
    load_runtime_config, parse_input_file, sanitize_optional_string, should_download,
    AnalysisConfig, ConversionConfig, EffectiveConfig, PerInstanceConfig, RuntimeConfigFile,
    DEFAULT_ANALYZE_URL, DEFAULT_CONCURRENCY, DEFAULT_CONFIG_PATH, DEFAULT_DCM2NIIX_PATH,
    DEFAULT_MODALITY, DEFAULT_REPORT_CSV, DEFAULT_REPORT_JSON, DEFAULT_TARGET, DEFAULT_URL,
};
pub use converter::{
    check_dcm2niix_available, convert_series_to_nifti, delete_dicom_files, find_nifti_files,
    ConversionResult,
};
pub use processor::{process_single_accession, summarize_status, write_reports, ProcessResult};
