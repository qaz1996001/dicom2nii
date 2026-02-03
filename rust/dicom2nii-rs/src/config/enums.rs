//! Enum definitions for DICOM to NIfTI conversion
//!
//! This module contains all enumerations used for:
//! - Series naming conventions
//! - Image orientations
//! - Modalities
//! - Contrast types
//! - Acquisition parameters

#![allow(non_camel_case_types)]

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

// ============================================================================
// Trait for enum utilities
// ============================================================================

/// Trait providing utility methods for enums
pub trait EnumExt: Sized {
    /// Returns all variants as a vector
    fn to_list() -> Vec<Self>;

    /// Returns the string representation
    fn as_str(&self) -> &'static str;
}

// ============================================================================
// Null/Empty enum
// ============================================================================

/// Represents a null or unmatched value
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum NullEnum {
    #[default]
    Null,
}

impl fmt::Display for NullEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "")
    }
}

impl EnumExt for NullEnum {
    fn to_list() -> Vec<Self> {
        vec![NullEnum::Null]
    }

    fn as_str(&self) -> &'static str {
        ""
    }
}

// ============================================================================
// Modality enums
// ============================================================================

/// Medical imaging modality
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModalityEnum {
    CT,
    MR,
}

impl fmt::Display for ModalityEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModalityEnum::CT => write!(f, "CT"),
            ModalityEnum::MR => write!(f, "MR"),
        }
    }
}

impl FromStr for ModalityEnum {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "CT" => Ok(ModalityEnum::CT),
            "MR" | "MRI" => Ok(ModalityEnum::MR),
            _ => Err(format!("Unknown modality: {}", s)),
        }
    }
}

impl EnumExt for ModalityEnum {
    fn to_list() -> Vec<Self> {
        vec![ModalityEnum::CT, ModalityEnum::MR]
    }

    fn as_str(&self) -> &'static str {
        match self {
            ModalityEnum::CT => "CT",
            ModalityEnum::MR => "MR",
        }
    }
}

// ============================================================================
// MR Acquisition Type
// ============================================================================

/// MR acquisition type (2D or 3D)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MRAcquisitionType {
    Type2D,
    Type3D,
}

impl fmt::Display for MRAcquisitionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MRAcquisitionType::Type2D => write!(f, "2D"),
            MRAcquisitionType::Type3D => write!(f, "3D"),
        }
    }
}

impl FromStr for MRAcquisitionType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "2D" => Ok(MRAcquisitionType::Type2D),
            "3D" => Ok(MRAcquisitionType::Type3D),
            _ => Err(format!("Unknown acquisition type: {}", s)),
        }
    }
}

impl EnumExt for MRAcquisitionType {
    fn to_list() -> Vec<Self> {
        vec![MRAcquisitionType::Type2D, MRAcquisitionType::Type3D]
    }

    fn as_str(&self) -> &'static str {
        match self {
            MRAcquisitionType::Type2D => "2D",
            MRAcquisitionType::Type3D => "3D",
        }
    }
}

// ============================================================================
// Image Orientation
// ============================================================================

/// Image orientation/plane
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageOrientationEnum {
    /// Axial (transverse) - ORIGINAL/PRIMARY/OTHER
    AXI,
    /// Sagittal - ORIGINAL/PRIMARY/OTHER
    SAG,
    /// Coronal - ORIGINAL/PRIMARY/OTHER
    COR,
    /// Axial reformatted - DERIVED/SECONDARY/REFORMATTED
    AXIr,
    /// Sagittal reformatted - DERIVED/SECONDARY/REFORMATTED
    SAGr,
    /// Coronal reformatted - DERIVED/SECONDARY/REFORMATTED
    CORr,
}

impl fmt::Display for ImageOrientationEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for ImageOrientationEnum {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "AXI" => Ok(ImageOrientationEnum::AXI),
            "SAG" => Ok(ImageOrientationEnum::SAG),
            "COR" => Ok(ImageOrientationEnum::COR),
            "AXIr" => Ok(ImageOrientationEnum::AXIr),
            "SAGr" => Ok(ImageOrientationEnum::SAGr),
            "CORr" => Ok(ImageOrientationEnum::CORr),
            _ => Err(format!("Unknown orientation: {}", s)),
        }
    }
}

impl EnumExt for ImageOrientationEnum {
    fn to_list() -> Vec<Self> {
        vec![
            ImageOrientationEnum::AXI,
            ImageOrientationEnum::SAG,
            ImageOrientationEnum::COR,
            ImageOrientationEnum::AXIr,
            ImageOrientationEnum::SAGr,
            ImageOrientationEnum::CORr,
        ]
    }

    fn as_str(&self) -> &'static str {
        match self {
            ImageOrientationEnum::AXI => "AXI",
            ImageOrientationEnum::SAG => "SAG",
            ImageOrientationEnum::COR => "COR",
            ImageOrientationEnum::AXIr => "AXIr",
            ImageOrientationEnum::SAGr => "SAGr",
            ImageOrientationEnum::CORr => "CORr",
        }
    }
}

impl ImageOrientationEnum {
    /// Check if this orientation is a reformatted (derived) image
    pub fn is_reformatted(&self) -> bool {
        matches!(
            self,
            ImageOrientationEnum::AXIr | ImageOrientationEnum::SAGr | ImageOrientationEnum::CORr
        )
    }

    /// Get the base orientation (without reformatted suffix)
    pub fn base_orientation(&self) -> ImageOrientationEnum {
        match self {
            ImageOrientationEnum::AXIr => ImageOrientationEnum::AXI,
            ImageOrientationEnum::SAGr => ImageOrientationEnum::SAG,
            ImageOrientationEnum::CORr => ImageOrientationEnum::COR,
            other => *other,
        }
    }
}

// ============================================================================
// Contrast
// ============================================================================

/// Contrast agent status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContrastEnum {
    /// Contrast Enhanced
    CE,
    /// Non-Enhanced (no contrast)
    NE,
}

impl fmt::Display for ContrastEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContrastEnum::CE => write!(f, "CE"),
            ContrastEnum::NE => write!(f, "NE"),
        }
    }
}

impl EnumExt for ContrastEnum {
    fn to_list() -> Vec<Self> {
        vec![ContrastEnum::CE, ContrastEnum::NE]
    }

    fn as_str(&self) -> &'static str {
        match self {
            ContrastEnum::CE => "CE",
            ContrastEnum::NE => "NE",
        }
    }
}

// ============================================================================
// Series Types
// ============================================================================

/// Common MR series types/pulse sequences
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SeriesType {
    FLAIR,
    CUBE,
    BRAVO,
    /// FSPGR (Fast Spoiled Gradient Echo) - efgre3d
    FSPGR,
    SWAN,
    ESWAN,
    /// Minimum Intensity Projection
    MIP,
    /// Magnitude
    MAG,
    ORIGINAL,
    SWANPHASE,
}

impl fmt::Display for SeriesType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl EnumExt for SeriesType {
    fn to_list() -> Vec<Self> {
        vec![
            SeriesType::FLAIR,
            SeriesType::CUBE,
            SeriesType::BRAVO,
            SeriesType::FSPGR,
            SeriesType::SWAN,
            SeriesType::ESWAN,
            SeriesType::MIP,
            SeriesType::MAG,
            SeriesType::ORIGINAL,
            SeriesType::SWANPHASE,
        ]
    }

    fn as_str(&self) -> &'static str {
        match self {
            SeriesType::FLAIR => "FLAIR",
            SeriesType::CUBE => "CUBE",
            SeriesType::BRAVO => "BRAVO",
            SeriesType::FSPGR => "efgre3d",
            SeriesType::SWAN => "SWAN",
            SeriesType::ESWAN => "eSWAN",
            SeriesType::MIP => "mIP",
            SeriesType::MAG => "mAG",
            SeriesType::ORIGINAL => "ORIGINAL",
            SeriesType::SWANPHASE => "SWANPHASE",
        }
    }
}

// ============================================================================
// CT Series Rename
// ============================================================================

/// CT series naming conventions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CTSeriesRename {
    /// Non-Contrast CT 5mm
    NCCT5mm,
    /// Non-Contrast CT Coronal
    NCCT_COR,
    /// Non-Contrast CT Bone Window
    NCCTBONE,
    /// Contrast-Enhanced CT 5mm
    CECT5mm,
    /// CT Angiography
    CTA,
}

impl fmt::Display for CTSeriesRename {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl EnumExt for CTSeriesRename {
    fn to_list() -> Vec<Self> {
        vec![
            CTSeriesRename::NCCT5mm,
            CTSeriesRename::NCCT_COR,
            CTSeriesRename::NCCTBONE,
            CTSeriesRename::CECT5mm,
            CTSeriesRename::CTA,
        ]
    }

    fn as_str(&self) -> &'static str {
        match self {
            CTSeriesRename::NCCT5mm => "NCCT5mm",
            CTSeriesRename::NCCT_COR => "NCCT_COR",
            CTSeriesRename::NCCTBONE => "NCCTBONE",
            CTSeriesRename::CECT5mm => "CECT5mm",
            CTSeriesRename::CTA => "CTA",
        }
    }
}

// ============================================================================
// MR Series Rename - General
// ============================================================================

/// General MR series naming conventions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MRSeriesRenameEnum {
    // CVR (Cerebrovascular Reactivity)
    CVR,
    CVR1000,
    CVR2000,
    CVR2000_EAR,
    CVR2000_EYE,

    // Resting state
    RESTING,
    RESTING2000,

    // DSC (Dynamic Susceptibility Contrast)
    DSC_RAW,
    /// DSC Cerebral Blood Flow (color map)
    DSCCBF_COLOR,
    /// DSC Cerebral Blood Volume (color map)
    DSCCBV_COLOR,
    /// DSC Mean Transit Time (color map)
    DSCMTT_COLOR,

    // DTI (Diffusion Tensor Imaging)
    DTI32D,
    DTI64D,

    // DWI (Diffusion Weighted Imaging)
    ADC,
    DWI,
    DWI0,
    SynthsegDWI0OriginalDWI,
    DWI1000,

    // SWAN (Susceptibility Weighted Angiography)
    SWAN,
    SWANmIP,
    SWANPHASE,

    // Enhanced/Extended versions
    EADC,
    ESWAN,
    ESWANmag,
    ESWANmIP,

    // MRA (MR Angiography)
    MRA_BRAIN,
    MRA_NECK,
    MRAVR_BRAIN,
    MRAVR_NECK,

    // MRV (MR Venography)
    MRV,
    MRV_SAG,

    // ASL (Arterial Spin Labeling)
    /// Basic ASL sequence
    ASLSEQ,
    /// ASL Cerebral Blood Flow
    ASLSEQCBF,
    /// ASL Cerebral Blood Flow (color map)
    ASLSEQCBF_COLOR,
    /// ASL Arterial Transit Time
    ASLSEQATT,
    /// ASL Arterial Transit Time (color map)
    ASLSEQATT_COLOR,
    /// ASL Perfusion Weighted
    ASLSEQPW,
    /// ASL Production/Processed
    ASLPROD,
    /// ASL Production CBF
    ASLPRODCBF,
    /// ASL Production CBF (color map)
    ASLPRODCBF_COLOR,
}

impl fmt::Display for MRSeriesRenameEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl EnumExt for MRSeriesRenameEnum {
    fn to_list() -> Vec<Self> {
        vec![
            MRSeriesRenameEnum::CVR,
            MRSeriesRenameEnum::CVR1000,
            MRSeriesRenameEnum::CVR2000,
            MRSeriesRenameEnum::CVR2000_EAR,
            MRSeriesRenameEnum::CVR2000_EYE,
            MRSeriesRenameEnum::RESTING,
            MRSeriesRenameEnum::RESTING2000,
            MRSeriesRenameEnum::DSC_RAW,
            MRSeriesRenameEnum::DSCCBF_COLOR,
            MRSeriesRenameEnum::DSCCBV_COLOR,
            MRSeriesRenameEnum::DSCMTT_COLOR,
            MRSeriesRenameEnum::DTI32D,
            MRSeriesRenameEnum::DTI64D,
            MRSeriesRenameEnum::ADC,
            MRSeriesRenameEnum::DWI,
            MRSeriesRenameEnum::DWI0,
            MRSeriesRenameEnum::SynthsegDWI0OriginalDWI,
            MRSeriesRenameEnum::DWI1000,
            MRSeriesRenameEnum::SWAN,
            MRSeriesRenameEnum::SWANmIP,
            MRSeriesRenameEnum::SWANPHASE,
            MRSeriesRenameEnum::EADC,
            MRSeriesRenameEnum::ESWAN,
            MRSeriesRenameEnum::ESWANmag,
            MRSeriesRenameEnum::ESWANmIP,
            MRSeriesRenameEnum::MRA_BRAIN,
            MRSeriesRenameEnum::MRA_NECK,
            MRSeriesRenameEnum::MRAVR_BRAIN,
            MRSeriesRenameEnum::MRAVR_NECK,
            MRSeriesRenameEnum::MRV,
            MRSeriesRenameEnum::MRV_SAG,
            // ASL
            MRSeriesRenameEnum::ASLSEQ,
            MRSeriesRenameEnum::ASLSEQCBF,
            MRSeriesRenameEnum::ASLSEQCBF_COLOR,
            MRSeriesRenameEnum::ASLSEQATT,
            MRSeriesRenameEnum::ASLSEQATT_COLOR,
            MRSeriesRenameEnum::ASLSEQPW,
            MRSeriesRenameEnum::ASLPROD,
            MRSeriesRenameEnum::ASLPRODCBF,
            MRSeriesRenameEnum::ASLPRODCBF_COLOR,
        ]
    }

    fn as_str(&self) -> &'static str {
        match self {
            MRSeriesRenameEnum::CVR => "CVR",
            MRSeriesRenameEnum::CVR1000 => "CVR1000",
            MRSeriesRenameEnum::CVR2000 => "CVR2000",
            MRSeriesRenameEnum::CVR2000_EAR => "CVR2000_EAR",
            MRSeriesRenameEnum::CVR2000_EYE => "CVR2000_EYE",
            MRSeriesRenameEnum::RESTING => "RESTING",
            MRSeriesRenameEnum::RESTING2000 => "RESTING2000",
            MRSeriesRenameEnum::DSC_RAW => "DSC_RAW",
            MRSeriesRenameEnum::DSCCBF_COLOR => "DSCCBF_COLOR",
            MRSeriesRenameEnum::DSCCBV_COLOR => "DSCCBV_COLOR",
            MRSeriesRenameEnum::DSCMTT_COLOR => "DSCMTT_COLOR",
            MRSeriesRenameEnum::DTI32D => "DTI32D",
            MRSeriesRenameEnum::DTI64D => "DTI64D",
            MRSeriesRenameEnum::ADC => "ADC",
            MRSeriesRenameEnum::DWI => "DWI",
            MRSeriesRenameEnum::DWI0 => "DWI0",
            MRSeriesRenameEnum::SynthsegDWI0OriginalDWI => "synthseg_DWI0_original_DWI",
            MRSeriesRenameEnum::DWI1000 => "DWI1000",
            MRSeriesRenameEnum::SWAN => "SWAN",
            MRSeriesRenameEnum::SWANmIP => "SWANmIP",
            MRSeriesRenameEnum::SWANPHASE => "SWANPHASE",
            MRSeriesRenameEnum::EADC => "eADC",
            MRSeriesRenameEnum::ESWAN => "eSWAN",
            MRSeriesRenameEnum::ESWANmag => "eSWANmag",
            MRSeriesRenameEnum::ESWANmIP => "eSWANmIP",
            MRSeriesRenameEnum::MRA_BRAIN => "MRA_BRAIN",
            MRSeriesRenameEnum::MRA_NECK => "MRA_NECK",
            MRSeriesRenameEnum::MRAVR_BRAIN => "MRAVR_BRAIN",
            MRSeriesRenameEnum::MRAVR_NECK => "MRAVR_NECK",
            MRSeriesRenameEnum::MRV => "MRV",
            MRSeriesRenameEnum::MRV_SAG => "MRV_SAG",
            // ASL
            MRSeriesRenameEnum::ASLSEQ => "ASLSEQ",
            MRSeriesRenameEnum::ASLSEQCBF => "ASLSEQCBF",
            MRSeriesRenameEnum::ASLSEQCBF_COLOR => "ASLSEQCBF_COLOR",
            MRSeriesRenameEnum::ASLSEQATT => "ASLSEQATT",
            MRSeriesRenameEnum::ASLSEQATT_COLOR => "ASLSEQATT_COLOR",
            MRSeriesRenameEnum::ASLSEQPW => "ASLSEQPW",
            MRSeriesRenameEnum::ASLPROD => "ASLPROD",
            MRSeriesRenameEnum::ASLPRODCBF => "ASLPRODCBF",
            MRSeriesRenameEnum::ASLPRODCBF_COLOR => "ASLPRODCBF_COLOR",
        }
    }
}

// ============================================================================
// T1 Series Rename
// ============================================================================

/// T1-weighted series naming conventions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum T1SeriesRenameEnum {
    // Base
    T1,

    // 2D Basic
    T1_AXI,
    T1_COR,
    T1_SAG,

    // 2D Contrast Enhanced
    T1CE,
    T1CE_AXI,
    T1CE_COR,
    T1CE_SAG,

    // 2D FLAIR
    T1FLAIR,
    T1FLAIR_AXI,
    T1FLAIR_COR,
    T1FLAIR_SAG,

    // 2D FLAIR CE
    T1FLAIRCE,
    T1FLAIRCE_AXI,
    T1FLAIRCE_COR,
    T1FLAIRCE_SAG,

    // 3D CUBE
    T1CUBE,
    T1CUBE_AXI,
    T1CUBE_COR,
    T1CUBE_SAG,

    // 3D CUBE CE
    T1CUBECE,
    T1CUBECE_AXI,
    T1CUBECE_COR,
    T1CUBECE_SAG,

    // 3D FLAIR CUBE
    T1FLAIRCUBE,
    T1FLAIRCUBE_AXI,
    T1FLAIRCUBE_COR,
    T1FLAIRCUBE_SAG,

    // 3D FLAIR CUBE CE
    T1FLAIRCUBECE,
    T1FLAIRCUBECE_AXI,
    T1FLAIRCUBECE_COR,
    T1FLAIRCUBECE_SAG,

    // 3D BRAVO
    T1BRAVO,
    T1BRAVO_AXI,
    T1BRAVOCE_AXI,
    T1BRAVO_SAG,
    T1BRAVOCE_SAG,
    T1BRAVO_COR,
    T1BRAVOCE_COR,

    // 3D CUBE Reformatted
    T1CUBE_AXIr,
    T1CUBE_CORr,
    T1CUBE_SAGr,

    // 3D CUBE CE Reformatted
    T1CUBECE_AXIr,
    T1CUBECE_CORr,
    T1CUBECE_SAGr,

    // 3D FLAIR CUBE Reformatted
    T1FLAIRCUBE_AXIr,
    T1FLAIRCUBE_CORr,
    T1FLAIRCUBE_SAGr,

    // 3D FLAIR CUBE CE Reformatted
    T1FLAIRCUBECE_AXIr,
    T1FLAIRCUBECE_CORr,
    T1FLAIRCUBECE_SAGr,

    // 3D BRAVO Reformatted
    T1BRAVO_AXIr,
    T1BRAVOCE_AXIr,
    T1BRAVO_SAGr,
    T1BRAVOCE_SAGr,
    T1BRAVO_CORr,
    T1BRAVOCE_CORr,
}

impl fmt::Display for T1SeriesRenameEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl EnumExt for T1SeriesRenameEnum {
    fn to_list() -> Vec<Self> {
        vec![
            T1SeriesRenameEnum::T1,
            T1SeriesRenameEnum::T1_AXI,
            T1SeriesRenameEnum::T1_COR,
            T1SeriesRenameEnum::T1_SAG,
            T1SeriesRenameEnum::T1CE,
            T1SeriesRenameEnum::T1CE_AXI,
            T1SeriesRenameEnum::T1CE_COR,
            T1SeriesRenameEnum::T1CE_SAG,
            T1SeriesRenameEnum::T1FLAIR,
            T1SeriesRenameEnum::T1FLAIR_AXI,
            T1SeriesRenameEnum::T1FLAIR_COR,
            T1SeriesRenameEnum::T1FLAIR_SAG,
            T1SeriesRenameEnum::T1FLAIRCE,
            T1SeriesRenameEnum::T1FLAIRCE_AXI,
            T1SeriesRenameEnum::T1FLAIRCE_COR,
            T1SeriesRenameEnum::T1FLAIRCE_SAG,
            T1SeriesRenameEnum::T1CUBE,
            T1SeriesRenameEnum::T1CUBE_AXI,
            T1SeriesRenameEnum::T1CUBE_COR,
            T1SeriesRenameEnum::T1CUBE_SAG,
            T1SeriesRenameEnum::T1CUBECE,
            T1SeriesRenameEnum::T1CUBECE_AXI,
            T1SeriesRenameEnum::T1CUBECE_COR,
            T1SeriesRenameEnum::T1CUBECE_SAG,
            T1SeriesRenameEnum::T1FLAIRCUBE,
            T1SeriesRenameEnum::T1FLAIRCUBE_AXI,
            T1SeriesRenameEnum::T1FLAIRCUBE_COR,
            T1SeriesRenameEnum::T1FLAIRCUBE_SAG,
            T1SeriesRenameEnum::T1FLAIRCUBECE,
            T1SeriesRenameEnum::T1FLAIRCUBECE_AXI,
            T1SeriesRenameEnum::T1FLAIRCUBECE_COR,
            T1SeriesRenameEnum::T1FLAIRCUBECE_SAG,
            T1SeriesRenameEnum::T1BRAVO,
            T1SeriesRenameEnum::T1BRAVO_AXI,
            T1SeriesRenameEnum::T1BRAVOCE_AXI,
            T1SeriesRenameEnum::T1BRAVO_SAG,
            T1SeriesRenameEnum::T1BRAVOCE_SAG,
            T1SeriesRenameEnum::T1BRAVO_COR,
            T1SeriesRenameEnum::T1BRAVOCE_COR,
            T1SeriesRenameEnum::T1CUBE_AXIr,
            T1SeriesRenameEnum::T1CUBE_CORr,
            T1SeriesRenameEnum::T1CUBE_SAGr,
            T1SeriesRenameEnum::T1CUBECE_AXIr,
            T1SeriesRenameEnum::T1CUBECE_CORr,
            T1SeriesRenameEnum::T1CUBECE_SAGr,
            T1SeriesRenameEnum::T1FLAIRCUBE_AXIr,
            T1SeriesRenameEnum::T1FLAIRCUBE_CORr,
            T1SeriesRenameEnum::T1FLAIRCUBE_SAGr,
            T1SeriesRenameEnum::T1FLAIRCUBECE_AXIr,
            T1SeriesRenameEnum::T1FLAIRCUBECE_CORr,
            T1SeriesRenameEnum::T1FLAIRCUBECE_SAGr,
            T1SeriesRenameEnum::T1BRAVO_AXIr,
            T1SeriesRenameEnum::T1BRAVOCE_AXIr,
            T1SeriesRenameEnum::T1BRAVO_SAGr,
            T1SeriesRenameEnum::T1BRAVOCE_SAGr,
            T1SeriesRenameEnum::T1BRAVO_CORr,
            T1SeriesRenameEnum::T1BRAVOCE_CORr,
        ]
    }

    fn as_str(&self) -> &'static str {
        match self {
            T1SeriesRenameEnum::T1 => "T1",
            T1SeriesRenameEnum::T1_AXI => "T1_AXI",
            T1SeriesRenameEnum::T1_COR => "T1_COR",
            T1SeriesRenameEnum::T1_SAG => "T1_SAG",
            T1SeriesRenameEnum::T1CE => "T1CE",
            T1SeriesRenameEnum::T1CE_AXI => "T1CE_AXI",
            T1SeriesRenameEnum::T1CE_COR => "T1CE_COR",
            T1SeriesRenameEnum::T1CE_SAG => "T1CE_SAG",
            T1SeriesRenameEnum::T1FLAIR => "T1FLAIR",
            T1SeriesRenameEnum::T1FLAIR_AXI => "T1FLAIR_AXI",
            T1SeriesRenameEnum::T1FLAIR_COR => "T1FLAIR_COR",
            T1SeriesRenameEnum::T1FLAIR_SAG => "T1FLAIR_SAG",
            T1SeriesRenameEnum::T1FLAIRCE => "T1FLAIRCE",
            T1SeriesRenameEnum::T1FLAIRCE_AXI => "T1FLAIRCE_AXI",
            T1SeriesRenameEnum::T1FLAIRCE_COR => "T1FLAIRCE_COR",
            T1SeriesRenameEnum::T1FLAIRCE_SAG => "T1FLAIRCE_SAG",
            T1SeriesRenameEnum::T1CUBE => "T1CUBE",
            T1SeriesRenameEnum::T1CUBE_AXI => "T1CUBE_AXI",
            T1SeriesRenameEnum::T1CUBE_COR => "T1CUBE_COR",
            T1SeriesRenameEnum::T1CUBE_SAG => "T1CUBE_SAG",
            T1SeriesRenameEnum::T1CUBECE => "T1CUBECE",
            T1SeriesRenameEnum::T1CUBECE_AXI => "T1CUBECE_AXI",
            T1SeriesRenameEnum::T1CUBECE_COR => "T1CUBECE_COR",
            T1SeriesRenameEnum::T1CUBECE_SAG => "T1CUBECE_SAG",
            T1SeriesRenameEnum::T1FLAIRCUBE => "T1FLAIRCUBE",
            T1SeriesRenameEnum::T1FLAIRCUBE_AXI => "T1FLAIRCUBE_AXI",
            T1SeriesRenameEnum::T1FLAIRCUBE_COR => "T1FLAIRCUBE_COR",
            T1SeriesRenameEnum::T1FLAIRCUBE_SAG => "T1FLAIRCUBE_SAG",
            T1SeriesRenameEnum::T1FLAIRCUBECE => "T1FLAIRCUBECE",
            T1SeriesRenameEnum::T1FLAIRCUBECE_AXI => "T1FLAIRCUBECE_AXI",
            T1SeriesRenameEnum::T1FLAIRCUBECE_COR => "T1FLAIRCUBECE_COR",
            T1SeriesRenameEnum::T1FLAIRCUBECE_SAG => "T1FLAIRCUBECE_SAG",
            T1SeriesRenameEnum::T1BRAVO => "T1BRAVO",
            T1SeriesRenameEnum::T1BRAVO_AXI => "T1BRAVO_AXI",
            T1SeriesRenameEnum::T1BRAVOCE_AXI => "T1BRAVOCE_AXI",
            T1SeriesRenameEnum::T1BRAVO_SAG => "T1BRAVO_SAG",
            T1SeriesRenameEnum::T1BRAVOCE_SAG => "T1BRAVOCE_SAG",
            T1SeriesRenameEnum::T1BRAVO_COR => "T1BRAVO_COR",
            T1SeriesRenameEnum::T1BRAVOCE_COR => "T1BRAVOCE_COR",
            T1SeriesRenameEnum::T1CUBE_AXIr => "T1CUBE_AXIr",
            T1SeriesRenameEnum::T1CUBE_CORr => "T1CUBE_CORr",
            T1SeriesRenameEnum::T1CUBE_SAGr => "T1CUBE_SAGr",
            T1SeriesRenameEnum::T1CUBECE_AXIr => "T1CUBECE_AXIr",
            T1SeriesRenameEnum::T1CUBECE_CORr => "T1CUBECE_CORr",
            T1SeriesRenameEnum::T1CUBECE_SAGr => "T1CUBECE_SAGr",
            T1SeriesRenameEnum::T1FLAIRCUBE_AXIr => "T1FLAIRCUBE_AXIr",
            T1SeriesRenameEnum::T1FLAIRCUBE_CORr => "T1FLAIRCUBE_CORr",
            T1SeriesRenameEnum::T1FLAIRCUBE_SAGr => "T1FLAIRCUBE_SAGr",
            T1SeriesRenameEnum::T1FLAIRCUBECE_AXIr => "T1FLAIRCUBECE_AXIr",
            T1SeriesRenameEnum::T1FLAIRCUBECE_CORr => "T1FLAIRCUBECE_CORr",
            T1SeriesRenameEnum::T1FLAIRCUBECE_SAGr => "T1FLAIRCUBECE_SAGr",
            T1SeriesRenameEnum::T1BRAVO_AXIr => "T1BRAVO_AXIr",
            T1SeriesRenameEnum::T1BRAVOCE_AXIr => "T1BRAVOCE_AXIr",
            T1SeriesRenameEnum::T1BRAVO_SAGr => "T1BRAVO_SAGr",
            T1SeriesRenameEnum::T1BRAVOCE_SAGr => "T1BRAVOCE_SAGr",
            T1SeriesRenameEnum::T1BRAVO_CORr => "T1BRAVO_CORr",
            T1SeriesRenameEnum::T1BRAVOCE_CORr => "T1BRAVOCE_CORr",
        }
    }
}

// ============================================================================
// T2 Series Rename
// ============================================================================

/// T2-weighted series naming conventions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum T2SeriesRenameEnum {
    // Base
    T2,

    // 2D Basic
    T2_AXI,
    T2_COR,
    T2_SAG,

    // 2D Contrast Enhanced
    T2CE,
    T2CE_AXI,
    T2CE_COR,
    T2CE_SAG,

    // 2D FLAIR
    T2FLAIR,
    T2FLAIR_AXI,
    T2FLAIR_COR,
    T2FLAIR_SAG,

    // 2D FLAIR CE
    T2FLAIRCE,
    T2FLAIRCE_AXI,
    T2FLAIRCE_COR,
    T2FLAIRCE_SAG,

    // 3D CUBE
    T2CUBE,
    T2CUBE_AXI,
    T2CUBE_COR,
    T2CUBE_SAG,

    // 3D CUBE CE
    T2CUBECE,
    T2CUBECE_AXI,
    T2CUBECE_COR,
    T2CUBECE_SAG,

    // 3D FLAIR CUBE
    T2FLAIRCUBE,
    T2FLAIRCUBE_AXI,
    T2FLAIRCUBE_COR,
    T2FLAIRCUBE_SAG,

    // 3D FLAIR CUBE CE
    T2FLAIRCUBECE,
    T2FLAIRCUBECE_AXI,
    T2FLAIRCUBECE_COR,
    T2FLAIRCUBECE_SAG,

    // 3D CUBE Reformatted
    T2CUBE_AXIr,
    T2CUBE_CORr,
    T2CUBE_SAGr,

    // 3D CUBE CE Reformatted
    T2CUBECE_AXIr,
    T2CUBECE_CORr,
    T2CUBECE_SAGr,

    // 3D FLAIR CUBE Reformatted
    T2FLAIRCUBE_AXIr,
    T2FLAIRCUBE_CORr,
    T2FLAIRCUBE_SAGr,

    // 3D FLAIR CUBE CE Reformatted
    T2FLAIRCUBECE_AXIr,
    T2FLAIRCUBECE_CORr,
    T2FLAIRCUBECE_SAGr,
}

impl fmt::Display for T2SeriesRenameEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl EnumExt for T2SeriesRenameEnum {
    fn to_list() -> Vec<Self> {
        vec![
            T2SeriesRenameEnum::T2,
            T2SeriesRenameEnum::T2_AXI,
            T2SeriesRenameEnum::T2_COR,
            T2SeriesRenameEnum::T2_SAG,
            T2SeriesRenameEnum::T2CE,
            T2SeriesRenameEnum::T2CE_AXI,
            T2SeriesRenameEnum::T2CE_COR,
            T2SeriesRenameEnum::T2CE_SAG,
            T2SeriesRenameEnum::T2FLAIR,
            T2SeriesRenameEnum::T2FLAIR_AXI,
            T2SeriesRenameEnum::T2FLAIR_COR,
            T2SeriesRenameEnum::T2FLAIR_SAG,
            T2SeriesRenameEnum::T2FLAIRCE,
            T2SeriesRenameEnum::T2FLAIRCE_AXI,
            T2SeriesRenameEnum::T2FLAIRCE_COR,
            T2SeriesRenameEnum::T2FLAIRCE_SAG,
            T2SeriesRenameEnum::T2CUBE,
            T2SeriesRenameEnum::T2CUBE_AXI,
            T2SeriesRenameEnum::T2CUBE_COR,
            T2SeriesRenameEnum::T2CUBE_SAG,
            T2SeriesRenameEnum::T2CUBECE,
            T2SeriesRenameEnum::T2CUBECE_AXI,
            T2SeriesRenameEnum::T2CUBECE_COR,
            T2SeriesRenameEnum::T2CUBECE_SAG,
            T2SeriesRenameEnum::T2FLAIRCUBE,
            T2SeriesRenameEnum::T2FLAIRCUBE_AXI,
            T2SeriesRenameEnum::T2FLAIRCUBE_COR,
            T2SeriesRenameEnum::T2FLAIRCUBE_SAG,
            T2SeriesRenameEnum::T2FLAIRCUBECE,
            T2SeriesRenameEnum::T2FLAIRCUBECE_AXI,
            T2SeriesRenameEnum::T2FLAIRCUBECE_COR,
            T2SeriesRenameEnum::T2FLAIRCUBECE_SAG,
            T2SeriesRenameEnum::T2CUBE_AXIr,
            T2SeriesRenameEnum::T2CUBE_CORr,
            T2SeriesRenameEnum::T2CUBE_SAGr,
            T2SeriesRenameEnum::T2CUBECE_AXIr,
            T2SeriesRenameEnum::T2CUBECE_CORr,
            T2SeriesRenameEnum::T2CUBECE_SAGr,
            T2SeriesRenameEnum::T2FLAIRCUBE_AXIr,
            T2SeriesRenameEnum::T2FLAIRCUBE_CORr,
            T2SeriesRenameEnum::T2FLAIRCUBE_SAGr,
            T2SeriesRenameEnum::T2FLAIRCUBECE_AXIr,
            T2SeriesRenameEnum::T2FLAIRCUBECE_CORr,
            T2SeriesRenameEnum::T2FLAIRCUBECE_SAGr,
        ]
    }

    fn as_str(&self) -> &'static str {
        match self {
            T2SeriesRenameEnum::T2 => "T2",
            T2SeriesRenameEnum::T2_AXI => "T2_AXI",
            T2SeriesRenameEnum::T2_COR => "T2_COR",
            T2SeriesRenameEnum::T2_SAG => "T2_SAG",
            T2SeriesRenameEnum::T2CE => "T2CE",
            T2SeriesRenameEnum::T2CE_AXI => "T2CE_AXI",
            T2SeriesRenameEnum::T2CE_COR => "T2CE_COR",
            T2SeriesRenameEnum::T2CE_SAG => "T2CE_SAG",
            T2SeriesRenameEnum::T2FLAIR => "T2FLAIR",
            T2SeriesRenameEnum::T2FLAIR_AXI => "T2FLAIR_AXI",
            T2SeriesRenameEnum::T2FLAIR_COR => "T2FLAIR_COR",
            T2SeriesRenameEnum::T2FLAIR_SAG => "T2FLAIR_SAG",
            T2SeriesRenameEnum::T2FLAIRCE => "T2FLAIRCE",
            T2SeriesRenameEnum::T2FLAIRCE_AXI => "T2FLAIRCE_AXI",
            T2SeriesRenameEnum::T2FLAIRCE_COR => "T2FLAIRCE_COR",
            T2SeriesRenameEnum::T2FLAIRCE_SAG => "T2FLAIRCE_SAG",
            T2SeriesRenameEnum::T2CUBE => "T2CUBE",
            T2SeriesRenameEnum::T2CUBE_AXI => "T2CUBE_AXI",
            T2SeriesRenameEnum::T2CUBE_COR => "T2CUBE_COR",
            T2SeriesRenameEnum::T2CUBE_SAG => "T2CUBE_SAG",
            T2SeriesRenameEnum::T2CUBECE => "T2CUBECE",
            T2SeriesRenameEnum::T2CUBECE_AXI => "T2CUBECE_AXI",
            T2SeriesRenameEnum::T2CUBECE_COR => "T2CUBECE_COR",
            T2SeriesRenameEnum::T2CUBECE_SAG => "T2CUBECE_SAG",
            T2SeriesRenameEnum::T2FLAIRCUBE => "T2FLAIRCUBE",
            T2SeriesRenameEnum::T2FLAIRCUBE_AXI => "T2FLAIRCUBE_AXI",
            T2SeriesRenameEnum::T2FLAIRCUBE_COR => "T2FLAIRCUBE_COR",
            T2SeriesRenameEnum::T2FLAIRCUBE_SAG => "T2FLAIRCUBE_SAG",
            T2SeriesRenameEnum::T2FLAIRCUBECE => "T2FLAIRCUBECE",
            T2SeriesRenameEnum::T2FLAIRCUBECE_AXI => "T2FLAIRCUBECE_AXI",
            T2SeriesRenameEnum::T2FLAIRCUBECE_COR => "T2FLAIRCUBECE_COR",
            T2SeriesRenameEnum::T2FLAIRCUBECE_SAG => "T2FLAIRCUBECE_SAG",
            T2SeriesRenameEnum::T2CUBE_AXIr => "T2CUBE_AXIr",
            T2SeriesRenameEnum::T2CUBE_CORr => "T2CUBE_CORr",
            T2SeriesRenameEnum::T2CUBE_SAGr => "T2CUBE_SAGr",
            T2SeriesRenameEnum::T2CUBECE_AXIr => "T2CUBECE_AXIr",
            T2SeriesRenameEnum::T2CUBECE_CORr => "T2CUBECE_CORr",
            T2SeriesRenameEnum::T2CUBECE_SAGr => "T2CUBECE_SAGr",
            T2SeriesRenameEnum::T2FLAIRCUBE_AXIr => "T2FLAIRCUBE_AXIr",
            T2SeriesRenameEnum::T2FLAIRCUBE_CORr => "T2FLAIRCUBE_CORr",
            T2SeriesRenameEnum::T2FLAIRCUBE_SAGr => "T2FLAIRCUBE_SAGr",
            T2SeriesRenameEnum::T2FLAIRCUBECE_AXIr => "T2FLAIRCUBECE_AXIr",
            T2SeriesRenameEnum::T2FLAIRCUBECE_CORr => "T2FLAIRCUBECE_CORr",
            T2SeriesRenameEnum::T2FLAIRCUBECE_SAGr => "T2FLAIRCUBECE_SAGr",
        }
    }
}

// ============================================================================
// B-Values for DWI
// ============================================================================

/// Common b-values for DWI sequences
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BValue {
    B0,
    B1000,
}

impl BValue {
    /// Get the b-value
    pub fn value(&self) -> u32 {
        match self {
            BValue::B0 => 0,
            BValue::B1000 => 1000,
        }
    }
}

impl fmt::Display for BValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

impl EnumExt for BValue {
    fn to_list() -> Vec<Self> {
        vec![BValue::B0, BValue::B1000]
    }

    fn as_str(&self) -> &'static str {
        match self {
            BValue::B0 => "0",
            BValue::B1000 => "1000",
        }
    }
}

// ============================================================================
// Unified Series Rename (combining all series types)
// ============================================================================

/// Unified series rename enum that can hold any series type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SeriesRename {
    CT(CTSeriesRename),
    MR(MRSeriesRenameEnum),
    T1(T1SeriesRenameEnum),
    T2(T2SeriesRenameEnum),
    #[default]
    Null,
}

impl fmt::Display for SeriesRename {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeriesRename::CT(s) => write!(f, "{}", s),
            SeriesRename::MR(s) => write!(f, "{}", s),
            SeriesRename::T1(s) => write!(f, "{}", s),
            SeriesRename::T2(s) => write!(f, "{}", s),
            SeriesRename::Null => write!(f, ""),
        }
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modality_display() {
        assert_eq!(ModalityEnum::CT.to_string(), "CT");
        assert_eq!(ModalityEnum::MR.to_string(), "MR");
    }

    #[test]
    fn test_modality_from_str() {
        assert_eq!(ModalityEnum::from_str("CT").unwrap(), ModalityEnum::CT);
        assert_eq!(ModalityEnum::from_str("MR").unwrap(), ModalityEnum::MR);
        assert_eq!(ModalityEnum::from_str("mr").unwrap(), ModalityEnum::MR);
        assert!(ModalityEnum::from_str("UNKNOWN").is_err());
    }

    #[test]
    fn test_image_orientation_reformatted() {
        assert!(!ImageOrientationEnum::AXI.is_reformatted());
        assert!(ImageOrientationEnum::AXIr.is_reformatted());
        assert_eq!(
            ImageOrientationEnum::AXIr.base_orientation(),
            ImageOrientationEnum::AXI
        );
    }

    #[test]
    fn test_b_value() {
        assert_eq!(BValue::B0.value(), 0);
        assert_eq!(BValue::B1000.value(), 1000);
    }

    #[test]
    fn test_enum_to_list() {
        let modalities = ModalityEnum::to_list();
        assert_eq!(modalities.len(), 2);
        assert!(modalities.contains(&ModalityEnum::CT));
        assert!(modalities.contains(&ModalityEnum::MR));
    }

    #[test]
    fn test_series_rename_display() {
        let ct = SeriesRename::CT(CTSeriesRename::CTA);
        assert_eq!(ct.to_string(), "CTA");

        let t1 = SeriesRename::T1(T1SeriesRenameEnum::T1BRAVO_AXI);
        assert_eq!(t1.to_string(), "T1BRAVO_AXI");
    }
}
