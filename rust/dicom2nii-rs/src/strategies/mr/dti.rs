//! DTI (Diffusion Tensor Imaging) series processing strategy
//!
//! This module implements the strategy for identifying DTI MRI series
//! including 32-direction and 64-direction DTI acquisitions.
//! FA (Fractional Anisotropy) and MD (Mean Diffusivity) derived maps
//! are excluded from processing as they are post-processed outputs.
//!
//! Python reference: dicom_rename_mr.py
//! MR Acquisition Type: 2D only

use crate::config::MRSeriesRenameEnum;
use crate::dicom::DicomMetadata;
use crate::strategies::traits::{ProcessingResult, ProcessingStrategy};
use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    /// Pattern for DTI series description
    /// Matches: DTI, TENSOR, diffusion tensor
    static ref DTI_PATTERN: Regex = Regex::new(r"(?i).*(DTI|TENSOR|DIFFUSION\s*TENSOR).*").unwrap();

    /// Pattern to exclude derived maps (FA, MD, etc.)
    /// These are post-processed outputs, not raw DTI acquisitions
    static ref DTI_EXCLUDE_PATTERN: Regex = Regex::new(
        r"(?i).*(FA|MD|FRACTIONAL\s*ANISOTROPY|MEAN\s*DIFFUSIVITY|ADC|TRACE|COLOR|RGB|ISOTROPIC|COLORFA).*"
    ).unwrap();
}

/// Threshold for distinguishing between 32 and 64 direction DTI
const DTI_DIRECTION_THRESHOLD: u32 = 32;

/// DTI series processing strategy
pub struct DtiProcessingStrategy {
    pattern: Regex,
}

impl DtiProcessingStrategy {
    /// Create a new DTI processing strategy
    pub fn new() -> Self {
        Self {
            pattern: DTI_PATTERN.clone(),
        }
    }

    /// Determine the DTI series name based on diffusion directions
    ///
    /// - <= 32 directions: DTI32D
    /// - > 32 directions: DTI64D
    /// - Unknown directions: fallback to DTI32D
    fn get_dti_series_name(&self, metadata: &DicomMetadata) -> MRSeriesRenameEnum {
        match metadata.dti_diffusion_directions {
            Some(directions) if directions > DTI_DIRECTION_THRESHOLD => MRSeriesRenameEnum::DTI64D,
            Some(_) => MRSeriesRenameEnum::DTI32D,
            None => {
                // Fallback: try to infer from series description
                if let Some(ref desc) = metadata.series_description {
                    let upper = desc.to_uppercase();
                    if upper.contains("64") || upper.contains("64D") || upper.contains("64DIR") {
                        return MRSeriesRenameEnum::DTI64D;
                    }
                }
                // Default to 32 direction if unknown
                MRSeriesRenameEnum::DTI32D
            }
        }
    }

    /// Check if this is a derived DTI map (FA, MD, etc.)
    fn is_derived_map(&self, metadata: &DicomMetadata) -> bool {
        // Check series description
        if let Some(ref desc) = metadata.series_description {
            if DTI_EXCLUDE_PATTERN.is_match(desc) {
                return true;
            }
        }

        // Check image type for DERIVED
        if metadata.is_derived() {
            // Only exclude if also contains FA/MD keywords
            if let Some(ref desc) = metadata.series_description {
                let upper = desc.to_uppercase();
                if upper.contains("FA") || upper.contains("MD") {
                    return true;
                }
            }
        }

        false
    }
}

impl Default for DtiProcessingStrategy {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingStrategy for DtiProcessingStrategy {
    fn name(&self) -> &'static str {
        "DTI"
    }

    fn priority(&self) -> i32 {
        28 // Higher priority than DWI (30) since DTI is more specific
    }

    fn supports_modality(&self, modality: &str) -> bool {
        modality.eq_ignore_ascii_case("MR")
    }

    fn process(&self, metadata: &DicomMetadata) -> Result<ProcessingResult> {
        // Python: mr_acquisition_type = (MRAcquisitionTypeEnum.TYPE_2D,)
        // Only process 2D acquisitions
        if !metadata.is_2d_acquisition() {
            return Ok(ProcessingResult::NotMatched);
        }

        // Check series description
        let series_desc = match &metadata.series_description {
            Some(desc) => desc,
            None => return Ok(ProcessingResult::NotMatched),
        };

        // Check if this matches DTI pattern
        if !self.pattern.is_match(series_desc) {
            return Ok(ProcessingResult::NotMatched);
        }

        // Exclude derived maps (FA, MD, etc.)
        if self.is_derived_map(metadata) {
            return Ok(ProcessingResult::Skip {
                reason: "Derived DTI map (FA/MD/etc.) - skipping".to_string(),
            });
        }

        // Get the series name based on diffusion directions
        let series = self.get_dti_series_name(metadata);

        // Add metadata about direction count if available
        if let Some(directions) = metadata.dti_diffusion_directions {
            Ok(ProcessingResult::matched_with_metadata(
                series.to_string(),
                format!("directions={}", directions),
            ))
        } else {
            Ok(ProcessingResult::matched(series.to_string()))
        }
    }

    fn get_pattern(&self) -> Option<&Regex> {
        Some(&self.pattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Create test metadata for 2D acquisition
    fn create_2d_metadata(series_desc: &str, directions: Option<u32>) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: Some("2D".to_string()),
            dti_diffusion_directions: directions,
            ..Default::default()
        }
    }

    /// Create test metadata for 3D acquisition
    fn create_3d_metadata(series_desc: &str) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: Some("3D".to_string()),
            ..Default::default()
        }
    }

    /// Create test metadata for NULL acquisition (no acquisition type)
    fn create_null_metadata(series_desc: &str) -> DicomMetadata {
        DicomMetadata {
            modality: Some("MR".to_string()),
            series_description: Some(series_desc.to_string()),
            mr_acquisition_type: None,
            ..Default::default()
        }
    }

    #[test]
    fn test_dti_pattern() {
        assert!(DTI_PATTERN.is_match("AX DTI"));
        assert!(DTI_PATTERN.is_match("DTI 32 DIRECTIONS"));
        assert!(DTI_PATTERN.is_match("TENSOR"));
        assert!(DTI_PATTERN.is_match("Diffusion Tensor"));
        assert!(DTI_PATTERN.is_match("DTI_64DIR"));
        assert!(!DTI_PATTERN.is_match("T1 BRAVO"));
        assert!(!DTI_PATTERN.is_match("DWI b1000"));
    }

    #[test]
    fn test_dti_exclude_pattern() {
        assert!(DTI_EXCLUDE_PATTERN.is_match("FA"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("DTI_FA"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("MD"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("DTI_MD"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("FRACTIONAL ANISOTROPY"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("MEAN DIFFUSIVITY"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("COLORFA"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("COLOR FA"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("ADC"));
        assert!(DTI_EXCLUDE_PATTERN.is_match("TRACE"));
        assert!(!DTI_EXCLUDE_PATTERN.is_match("DTI 32 DIRECTIONS"));
        assert!(!DTI_EXCLUDE_PATTERN.is_match("AX DTI"));
    }

    #[test]
    fn test_dti_strategy_priority() {
        let strategy = DtiProcessingStrategy::new();
        assert_eq!(strategy.priority(), 28);
        assert!(strategy.priority() < 30); // Higher priority than DWI
    }

    #[test]
    fn test_dti_strategy_name() {
        let strategy = DtiProcessingStrategy::new();
        assert_eq!(strategy.name(), "DTI");
    }

    #[test]
    fn test_dti_supports_modality() {
        let strategy = DtiProcessingStrategy::new();
        assert!(strategy.supports_modality("MR"));
        assert!(strategy.supports_modality("mr"));
        assert!(!strategy.supports_modality("CT"));
    }

    #[test]
    fn test_requires_2d_acquisition() {
        let strategy = DtiProcessingStrategy::new();

        // 2D acquisition should match
        let metadata = create_2d_metadata("AX DTI", Some(32));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());

        // 3D acquisition should NOT match
        let metadata_3d = create_3d_metadata("AX DTI");
        let result = strategy.process(&metadata_3d).unwrap();
        assert!(!result.is_matched());

        // NULL acquisition type should NOT match
        let metadata_null = create_null_metadata("AX DTI");
        let result = strategy.process(&metadata_null).unwrap();
        assert!(!result.is_matched());
    }

    #[test]
    fn test_process_dti_32d() {
        let strategy = DtiProcessingStrategy::new();

        // 32 directions
        let metadata = create_2d_metadata("AX DTI", Some(32));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DTI32D"));

        // Less than 32 directions
        let metadata = create_2d_metadata("DTI", Some(20));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DTI32D"));
    }

    #[test]
    fn test_process_dti_64d() {
        let strategy = DtiProcessingStrategy::new();

        // More than 32 directions
        let metadata = create_2d_metadata("AX DTI", Some(64));
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DTI64D"));

        // 64DIR in description (fallback)
        let metadata = create_2d_metadata("DTI_64DIR", None);
        let result = strategy.process(&metadata).unwrap();
        assert!(result.is_matched());
        assert_eq!(result.series_name(), Some("DTI64D"));
    }

    #[test]
    fn test_process_no_series_description() {
        let strategy = DtiProcessingStrategy::new();
        let mut metadata = create_2d_metadata("DTI", None);
        metadata.series_description = None;
        let result = strategy.process(&metadata).unwrap();
        assert!(!result.is_matched());
    }
}
