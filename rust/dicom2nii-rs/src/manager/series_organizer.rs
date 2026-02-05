//! Series organizer for DICOM files
//!
//! This module provides utilities for organizing DICOM files
//! based on identified series names.

use crate::dicom::DicomReader;
use crate::strategies::{ProcessingResult, StrategyRegistry};
use crate::utils::fs::ensure_dir;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tracing::{debug, info, warn};

/// Series organizer for renaming and organizing DICOM files
pub struct SeriesOrganizer {
    /// Strategy registry for series identification
    strategy_registry: Arc<StrategyRegistry>,
    /// Whether to copy files instead of moving
    copy_mode: bool,
    /// Whether to use series description as subfolder
    use_series_subfolder: bool,
}

/// Result of organizing a single file with detailed info
#[derive(Debug)]
pub enum OrganizeFileResult {
    /// Successfully organized
    Organized {
        destination: PathBuf,
        series_name: String,
    },
    /// Skipped (not matched or intentionally skipped)
    Skipped { reason: String },
}

impl SeriesOrganizer {
    /// Create a new series organizer
    pub fn new(strategy_registry: Arc<StrategyRegistry>) -> Self {
        Self {
            strategy_registry,
            copy_mode: false,
            use_series_subfolder: true,
        }
    }

    /// Set copy mode (true = copy, false = move)
    pub fn with_copy_mode(mut self, copy: bool) -> Self {
        self.copy_mode = copy;
        self
    }

    /// Set whether to use series subfolders
    pub fn with_series_subfolder(mut self, use_subfolder: bool) -> Self {
        self.use_series_subfolder = use_subfolder;
        self
    }

    /// Organize a single DICOM file (simple API)
    pub fn organize_file(
        &self,
        source_path: impl AsRef<Path>,
        output_base: impl AsRef<Path>,
    ) -> Result<Option<PathBuf>> {
        match self.organize_file_detailed(source_path, output_base)? {
            OrganizeFileResult::Organized { destination, .. } => Ok(Some(destination)),
            OrganizeFileResult::Skipped { .. } => Ok(None),
        }
    }

    /// Organize a single DICOM file with detailed result
    pub fn organize_file_detailed(
        &self,
        source_path: impl AsRef<Path>,
        output_base: impl AsRef<Path>,
    ) -> Result<OrganizeFileResult> {
        let source_path = source_path.as_ref();
        let output_base = output_base.as_ref();

        // Read metadata
        let metadata = DicomReader::read_metadata(source_path)
            .with_context(|| format!("Failed to read DICOM: {:?}", source_path))?;

        // Identify series
        let result = self.strategy_registry.process(&metadata)?;

        let series_name = match result {
            ProcessingResult::Matched { series_name, .. } => series_name,
            ProcessingResult::Skip { reason } => {
                debug!("Skipping {:?}: {}", source_path, reason);
                return Ok(OrganizeFileResult::Skipped {
                    reason: format!("Skip: {}", reason),
                });
            }
            ProcessingResult::NotMatched => {
                let series_desc = metadata.series_description.as_deref().unwrap_or("N/A");
                debug!(
                    "No match for series_desc='{}' in {:?}",
                    series_desc, source_path
                );
                return Ok(OrganizeFileResult::Skipped {
                    reason: format!("No match: series_desc='{}'", series_desc),
                });
            }
        };

        // Build output path
        let study_folder = metadata.generate_study_folder();
        let mut output_dir = output_base.join(&study_folder);

        if self.use_series_subfolder {
            output_dir = output_dir.join(&series_name);
        }

        ensure_dir(&output_dir)?;

        // Generate output filename
        let filename = source_path
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("Invalid source path"))?;
        let output_path = output_dir.join(filename);

        // Copy or move file
        if self.copy_mode {
            fs::copy(source_path, &output_path)
                .with_context(|| format!("Failed to copy {:?}", source_path))?;
        } else {
            fs::rename(source_path, &output_path)
                .with_context(|| format!("Failed to move {:?}", source_path))?;
        }

        info!("Organized {:?} -> {:?}", source_path, output_path);

        Ok(OrganizeFileResult::Organized {
            destination: output_path,
            series_name,
        })
    }

    /// Organize multiple DICOM files
    pub fn organize_files(
        &self,
        source_paths: &[PathBuf],
        output_base: impl AsRef<Path>,
    ) -> Result<OrganizeResult> {
        let output_base = output_base.as_ref();
        let mut result = OrganizeResult::default();

        for path in source_paths {
            match self.organize_file_detailed(path, output_base) {
                Ok(OrganizeFileResult::Organized {
                    destination,
                    series_name,
                }) => {
                    result.entries.push(OrganizeEntry {
                        source: path.clone(),
                        status: OrganizeStatus::Organized,
                        destination: Some(destination.clone()),
                        series_name: Some(series_name),
                        reason: None,
                    });
                    result.organized.push(destination);
                    result.success_count += 1;
                }
                Ok(OrganizeFileResult::Skipped { reason }) => {
                    result.entries.push(OrganizeEntry {
                        source: path.clone(),
                        status: OrganizeStatus::Skipped,
                        destination: None,
                        series_name: None,
                        reason: Some(reason),
                    });
                    result.skipped.push(path.clone());
                    result.skip_count += 1;
                }
                Err(e) => {
                    let error_msg = e.to_string();
                    result.entries.push(OrganizeEntry {
                        source: path.clone(),
                        status: OrganizeStatus::Failed,
                        destination: None,
                        series_name: None,
                        reason: Some(error_msg.clone()),
                    });
                    warn!("Failed to organize {:?}: {}", path, error_msg);
                    result.failed.push((path.clone(), error_msg));
                    result.fail_count += 1;
                }
            }
        }

        Ok(result)
    }

    /// Group files by identified series
    pub fn group_by_series(&self, files: &[PathBuf]) -> Result<HashMap<String, Vec<PathBuf>>> {
        let mut groups: HashMap<String, Vec<PathBuf>> = HashMap::new();

        for path in files {
            let metadata = match DicomReader::read_metadata(path) {
                Ok(m) => m,
                Err(e) => {
                    warn!("Failed to read {:?}: {}", path, e);
                    continue;
                }
            };

            let result = self.strategy_registry.process(&metadata)?;

            let series_name = match result {
                ProcessingResult::Matched { series_name, .. } => series_name,
                _ => "unknown".to_string(),
            };

            groups.entry(series_name).or_default().push(path.clone());
        }

        Ok(groups)
    }
}

/// A single file organization entry with detailed information
#[derive(Debug, Clone)]
pub struct OrganizeEntry {
    /// Source file path
    pub source: PathBuf,
    /// Status: Organized, Skipped, or Failed
    pub status: OrganizeStatus,
    /// Destination path (for organized files)
    pub destination: Option<PathBuf>,
    /// Series name (for organized files)
    pub series_name: Option<String>,
    /// Reason (for skipped files) or error message (for failed files)
    pub reason: Option<String>,
}

/// Status of a file organization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrganizeStatus {
    Organized,
    Skipped,
    Failed,
}

impl std::fmt::Display for OrganizeStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrganizeStatus::Organized => write!(f, "Organized"),
            OrganizeStatus::Skipped => write!(f, "Skipped"),
            OrganizeStatus::Failed => write!(f, "Failed"),
        }
    }
}

/// Result of organizing multiple files
#[derive(Debug, Default)]
pub struct OrganizeResult {
    /// Successfully organized files
    pub organized: Vec<PathBuf>,
    /// Skipped files (no match)
    pub skipped: Vec<PathBuf>,
    /// Failed files with error messages
    pub failed: Vec<(PathBuf, String)>,
    /// Success count
    pub success_count: usize,
    /// Skip count
    pub skip_count: usize,
    /// Fail count
    pub fail_count: usize,
    /// Detailed entries for CSV export
    pub entries: Vec<OrganizeEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_series_organizer_creation() {
        let registry = Arc::new(StrategyRegistry::default());
        let organizer = SeriesOrganizer::new(registry);
        assert!(!organizer.copy_mode);
        assert!(organizer.use_series_subfolder);
    }
}
