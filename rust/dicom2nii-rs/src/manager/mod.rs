//! Manager module
//!
//! High-level conversion management and series organization.

mod convert_manager;
mod series_organizer;

pub use convert_manager::{ConvertManager, SeriesConversionResult, StudyConversionResult};
pub use series_organizer::{OrganizeEntry, OrganizeResult, OrganizeStatus, SeriesOrganizer};
