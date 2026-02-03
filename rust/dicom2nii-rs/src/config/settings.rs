//! Configuration settings management
//!
//! This module provides structures and functions for loading and managing
//! application configuration from TOML files.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Global configuration instance
static CONFIG: OnceLock<Settings> = OnceLock::new();

/// Get the global configuration instance
pub fn get_config() -> &'static Settings {
    CONFIG.get_or_init(Settings::default)
}

/// Initialize configuration from a file
pub fn init_config(path: impl AsRef<Path>) -> Result<&'static Settings> {
    let settings = Settings::load(path)?;
    CONFIG
        .set(settings)
        .map_err(|_| anyhow::anyhow!("Configuration already initialized"))?;
    Ok(CONFIG.get().unwrap())
}

/// Initialize configuration with defaults
pub fn init_default_config() -> &'static Settings {
    CONFIG.get_or_init(Settings::default)
}

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// General application settings
    #[serde(default)]
    pub general: GeneralSettings,

    /// File system settings
    #[serde(default)]
    pub filesystem: FilesystemSettings,

    /// dcm2niix settings
    #[serde(default)]
    pub dcm2niix: Dcm2niixSettings,

    /// Threshold settings
    #[serde(default)]
    pub thresholds: ThresholdSettings,

    /// DWI/DTI settings
    #[serde(default)]
    pub dwi: DwiSettings,

    /// Output settings
    #[serde(default)]
    pub output: OutputSettings,

    /// Post-processing settings
    #[serde(default)]
    pub postprocess: PostprocessSettings,
}

impl Settings {
    /// Load configuration from a TOML file
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {:?}", path))?;
        let settings: Settings = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {:?}", path))?;
        Ok(settings)
    }

    /// Save configuration to a TOML file
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    /// Find config file in standard locations
    pub fn find_config_file() -> Option<PathBuf> {
        let locations = [
            PathBuf::from("config.toml"),
            PathBuf::from("dicom2nii.toml"),
            dirs::config_dir()
                .map(|p| p.join("dicom2nii").join("config.toml"))
                .unwrap_or_default(),
        ];

        locations.into_iter().find(|p| p.exists())
    }

    /// Load from default locations or use defaults
    pub fn load_or_default() -> Self {
        Self::find_config_file()
            .and_then(|p| Self::load(&p).ok())
            .unwrap_or_default()
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            general: GeneralSettings::default(),
            filesystem: FilesystemSettings::default(),
            dcm2niix: Dcm2niixSettings::default(),
            thresholds: ThresholdSettings::default(),
            dwi: DwiSettings::default(),
            output: OutputSettings::default(),
            postprocess: PostprocessSettings::default(),
        }
    }
}

// ============================================================================
// General Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub name: String,
    pub version: String,
    pub default_workers: usize,
    pub max_workers: usize,
    pub min_workers: usize,
    pub log_level: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            name: "dicom2nii".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            default_workers: 4,
            max_workers: 16,
            min_workers: 1,
            log_level: "info".to_string(),
        }
    }
}

// ============================================================================
// Filesystem Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemSettings {
    pub nifti_extension: String,
    pub json_extension: String,
    pub dicom_extension: String,
    pub meta_directory: String,
    pub intermediate_directory: String,
}

impl Default for FilesystemSettings {
    fn default() -> Self {
        Self {
            nifti_extension: ".nii.gz".to_string(),
            json_extension: ".json".to_string(),
            dicom_extension: ".dcm".to_string(),
            meta_directory: ".meta".to_string(),
            intermediate_directory: ".intermediate_dicom".to_string(),
        }
    }
}

// ============================================================================
// DCM2NIIX Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dcm2niixSettings {
    pub executable: String,
    pub compression: String,
    pub filename_format: String,
    pub extra_args: Vec<String>,
    pub output_format: String,
}

impl Default for Dcm2niixSettings {
    fn default() -> Self {
        Self {
            executable: "dcm2niix".to_string(),
            compression: "y".to_string(),
            filename_format: "%f".to_string(),
            extra_args: vec![],
            output_format: "nii.gz".to_string(),
        }
    }
}

impl Dcm2niixSettings {
    /// Build the dcm2niix command arguments
    pub fn build_args(&self, output_dir: &Path, input_dir: &Path, filename: &str) -> Vec<String> {
        let mut args = vec![
            "-z".to_string(),
            self.compression.clone(),
            "-f".to_string(),
            filename.to_string(),
            "-o".to_string(),
            output_dir.to_string_lossy().to_string(),
        ];
        args.extend(self.extra_args.clone());
        args.push(input_dir.to_string_lossy().to_string());
        args
    }
}

// ============================================================================
// Threshold Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThresholdSettings {
    pub file_size: FileSizeThresholds,
    pub mr_parameters: MrParameterThresholds,
}

impl Default for ThresholdSettings {
    fn default() -> Self {
        Self {
            file_size: FileSizeThresholds::default(),
            mr_parameters: MrParameterThresholds::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSizeThresholds {
    /// General minimum file size in KB
    pub general: u64,
    /// ADC minimum file size in KB
    pub adc: u64,
    /// DWI minimum file size in KB
    pub dwi: u64,
    /// SWAN minimum file size in KB
    pub swan: u64,
    /// T1 minimum file size in KB
    pub t1: u64,
    /// T2 minimum file size in KB
    pub t2: u64,
}

impl Default for FileSizeThresholds {
    fn default() -> Self {
        Self {
            general: 1024, // 1 MB
            adc: 100,
            dwi: 100,
            swan: 800,
            t1: 800,
            t2: 800,
        }
    }
}

impl FileSizeThresholds {
    /// Get threshold for a series type in bytes
    pub fn get_threshold_bytes(&self, series_type: &str) -> u64 {
        let kb = match series_type.to_uppercase().as_str() {
            s if s.contains("ADC") => self.adc,
            s if s.contains("DWI") => self.dwi,
            s if s.contains("SWAN") => self.swan,
            s if s.starts_with("T1") => self.t1,
            s if s.starts_with("T2") => self.t2,
            _ => self.general,
        };
        kb * 1024
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrParameterThresholds {
    pub t1_flair: TrTeThreshold,
    pub t1_standard: TrTeThreshold,
    pub t2_flair: TrTeThreshold,
    pub t2_standard: TrTeThreshold,
}

impl Default for MrParameterThresholds {
    fn default() -> Self {
        Self {
            t1_flair: TrTeThreshold {
                tr_min: Some(800.0),
                tr_max: Some(3000.0),
                te_min: None,
                te_max: Some(30.0),
            },
            t1_standard: TrTeThreshold {
                tr_min: None,
                tr_max: Some(800.0),
                te_min: None,
                te_max: Some(30.0),
            },
            t2_flair: TrTeThreshold {
                tr_min: Some(5990.0),
                tr_max: Some(10000.0),
                te_min: Some(80.0),
                te_max: None,
            },
            t2_standard: TrTeThreshold {
                tr_min: Some(1000.0),
                tr_max: Some(5990.0),
                te_min: Some(80.0),
                te_max: None,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrTeThreshold {
    pub tr_min: Option<f64>,
    pub tr_max: Option<f64>,
    pub te_min: Option<f64>,
    pub te_max: Option<f64>,
}

impl TrTeThreshold {
    /// Check if TR/TE values match this threshold
    pub fn matches(&self, tr: f64, te: f64) -> bool {
        let tr_ok = self.tr_min.map_or(true, |min| tr >= min)
            && self.tr_max.map_or(true, |max| tr <= max);
        let te_ok = self.te_min.map_or(true, |min| te >= min)
            && self.te_max.map_or(true, |max| te <= max);
        tr_ok && te_ok
    }
}

// ============================================================================
// DWI Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DwiSettings {
    pub b_value_0: i32,
    pub b_value_1000: i32,
    pub dti_directions_32: u32,
    pub dti_directions_64: u32,
}

impl Default for DwiSettings {
    fn default() -> Self {
        Self {
            b_value_0: 0,
            b_value_1000: 1000,
            dti_directions_32: 32,
            dti_directions_64: 64,
        }
    }
}

// ============================================================================
// Output Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputSettings {
    pub study_folder_format: String,
    pub char_offset: u8,
    pub stats_formats: Vec<String>,
}

impl Default for OutputSettings {
    fn default() -> Self {
        Self {
            study_folder_format: "{patient_id}_{study_date}_{modality}_{accession}".to_string(),
            char_offset: 95,
            stats_formats: vec!["csv".into(), "json".into()],
        }
    }
}

// ============================================================================
// Post-process Settings
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostprocessSettings {
    pub delete_json: bool,
    pub cleanup_small_files: bool,
    pub adc_header_correction: bool,
}

impl Default for PostprocessSettings {
    fn default() -> Self {
        Self {
            delete_json: true,
            cleanup_small_files: true,
            adc_header_correction: true,
        }
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.general.default_workers, 4);
        assert_eq!(settings.filesystem.nifti_extension, ".nii.gz");
    }

    #[test]
    fn test_save_and_load() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("test_config.toml");

        let settings = Settings::default();
        settings.save(&path).unwrap();

        let loaded = Settings::load(&path).unwrap();
        assert_eq!(
            loaded.general.default_workers,
            settings.general.default_workers
        );
    }

    #[test]
    fn test_file_size_threshold() {
        let thresholds = FileSizeThresholds::default();
        assert_eq!(thresholds.get_threshold_bytes("ADC"), 100 * 1024);
        assert_eq!(thresholds.get_threshold_bytes("T1_AXI"), 800 * 1024);
        assert_eq!(thresholds.get_threshold_bytes("UNKNOWN"), 1024 * 1024);
    }

    #[test]
    fn test_tr_te_threshold() {
        let threshold = TrTeThreshold {
            tr_min: Some(800.0),
            tr_max: Some(3000.0),
            te_min: None,
            te_max: Some(30.0),
        };

        assert!(threshold.matches(1000.0, 20.0));
        assert!(!threshold.matches(500.0, 20.0)); // TR too low
        assert!(!threshold.matches(1000.0, 40.0)); // TE too high
    }

    #[test]
    fn test_dcm2niix_args() {
        let settings = Dcm2niixSettings::default();
        let args = settings.build_args(Path::new("/output"), Path::new("/input"), "T1_BRAVO");

        assert!(args.contains(&"-z".to_string()));
        assert!(args.contains(&"y".to_string()));
        assert!(args.contains(&"-f".to_string()));
        assert!(args.contains(&"T1_BRAVO".to_string()));
    }
}
