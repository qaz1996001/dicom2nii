//! Embedded dcm2niix binary management
//!
//! This module handles extraction and caching of the embedded dcm2niix binary.
//! When the `embed-dcm2niix` feature is enabled, the appropriate platform-specific
//! binary is compiled into the executable and extracted to a system temp directory
//! on first use.
//!
//! # Setup Required
//!
//! Before building with `--features embed-dcm2niix`, you must download the
//! dcm2niix binaries and place them in the `dcm2niix/` directory:
//!
//! ```text
//! dcm2niix/
//! ├── dcm2niix_win/dcm2niix.exe  (Windows)
//! ├── dcm2niix_lnx/dcm2niix      (Linux)
//! └── dcm2niix_mac/dcm2niix      (macOS)
//! ```
//!
//! Download from: <https://github.com/rordenlab/dcm2niix/releases>

use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tracing::{debug, info, warn};

// Embedded binary data - conditionally included based on feature and target OS
#[cfg(all(feature = "embed-dcm2niix", target_os = "windows"))]
static EMBEDDED_DCM2NIIX: &[u8] = include_bytes!("../../../../dcm2niix/dcm2niix_win/dcm2niix.exe");

#[cfg(all(feature = "embed-dcm2niix", target_os = "linux"))]
static EMBEDDED_DCM2NIIX: &[u8] = include_bytes!("../../../../dcm2niix/dcm2niix_lnx/dcm2niix");

#[cfg(all(feature = "embed-dcm2niix", target_os = "macos"))]
static EMBEDDED_DCM2NIIX: &[u8] = include_bytes!("../../../../dcm2niix/dcm2niix_mac/dcm2niix");

// Empty fallback when feature is disabled or unsupported platform
#[cfg(not(feature = "embed-dcm2niix"))]
static EMBEDDED_DCM2NIIX: &[u8] = &[];

#[cfg(all(
    feature = "embed-dcm2niix",
    not(any(target_os = "windows", target_os = "linux", target_os = "macos"))
))]
static EMBEDDED_DCM2NIIX: &[u8] = &[];

/// Minimum valid size for a dcm2niix binary (real binaries are typically 1-2MB+)
/// Placeholder files are much smaller than this threshold.
const MIN_VALID_BINARY_SIZE: usize = 100_000; // 100KB minimum

/// Get the binary name for the current platform
fn get_binary_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "dcm2niix.exe"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "dcm2niix"
    }
}

/// Get the cache directory for dcm2niix
///
/// Returns the path to the dicom2nii cache directory in the system temp folder.
/// On Windows: `%TEMP%\dicom2nii\`
/// On Unix: `/tmp/dicom2nii/`
fn get_cache_dir() -> PathBuf {
    std::env::temp_dir().join("dicom2nii")
}

/// Check if an embedded binary is available and valid
///
/// Returns `true` if the `embed-dcm2niix` feature is enabled and a valid binary
/// for the current platform is embedded. Placeholder files (< 100KB) are rejected.
pub fn has_embedded_binary() -> bool {
    EMBEDDED_DCM2NIIX.len() >= MIN_VALID_BINARY_SIZE
}

/// Check if the embedded binary appears to be a placeholder
///
/// Returns `true` if the binary is too small to be a real dcm2niix executable.
pub fn is_placeholder_binary() -> bool {
    !EMBEDDED_DCM2NIIX.is_empty() && EMBEDDED_DCM2NIIX.len() < MIN_VALID_BINARY_SIZE
}

/// Get the size of the embedded binary
///
/// Returns the size in bytes, or 0 if no binary is embedded.
pub fn embedded_binary_size() -> usize {
    EMBEDDED_DCM2NIIX.len()
}

/// Extract the embedded dcm2niix binary to the system temp directory
///
/// The binary is cached at `$TEMP/dicom2nii/dcm2niix[.exe]` and reused
/// across sessions. The cache persists until system reboot or manual cleanup.
///
/// # Returns
/// - `Ok(PathBuf)` - Path to the extracted executable
/// - `Err` - If extraction fails (no embedded binary, permission issues, etc.)
///
/// # Caching Behavior
/// - If the cached binary exists and matches the embedded size, it's reused
/// - If the sizes differ (e.g., after version update), the binary is re-extracted
///
/// # Errors
/// - Returns an error if no valid binary is embedded (placeholder or empty)
/// - Returns an error if extraction fails due to filesystem permissions
pub fn extract_embedded_dcm2niix() -> Result<PathBuf> {
    if is_placeholder_binary() {
        warn!(
            "Embedded dcm2niix is a placeholder ({} bytes). \
             Download the real binary from https://github.com/rordenlab/dcm2niix/releases \
             and place it in dcm2niix/dcm2niix_{{win,lnx,mac}}/",
            EMBEDDED_DCM2NIIX.len()
        );
        anyhow::bail!(
            "Embedded dcm2niix binary is a placeholder. \
             Please download the real binary and rebuild with --features embed-dcm2niix"
        );
    }

    if !has_embedded_binary() {
        anyhow::bail!("No embedded dcm2niix binary available for this platform");
    }

    let cache_dir = get_cache_dir();
    fs::create_dir_all(&cache_dir).context("Failed to create dcm2niix cache directory")?;

    let binary_path = cache_dir.join(get_binary_name());

    // Check if already extracted and valid (simple size check)
    if binary_path.exists() {
        if let Ok(metadata) = fs::metadata(&binary_path) {
            if metadata.len() == EMBEDDED_DCM2NIIX.len() as u64 {
                debug!("Using cached dcm2niix at {:?}", binary_path);
                return Ok(binary_path);
            }
            info!(
                "Cached dcm2niix size mismatch (expected {}, found {}), re-extracting",
                EMBEDDED_DCM2NIIX.len(),
                metadata.len()
            );
        }
    }

    info!("Extracting embedded dcm2niix to {:?}", binary_path);

    // Write the binary
    let mut file =
        fs::File::create(&binary_path).context("Failed to create dcm2niix binary file")?;
    file.write_all(EMBEDDED_DCM2NIIX)
        .context("Failed to write dcm2niix binary data")?;
    file.flush().context("Failed to flush dcm2niix binary")?;

    // Set executable permissions on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&binary_path)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&binary_path, perms).context("Failed to set executable permissions")?;
    }

    info!(
        "Successfully extracted dcm2niix ({} bytes)",
        EMBEDDED_DCM2NIIX.len()
    );
    Ok(binary_path)
}

/// Clean up the cached dcm2niix binary
///
/// Removes the extracted binary from the cache directory.
/// This can be called during cleanup or when a fresh extraction is needed.
pub fn cleanup_cached_binary() -> Result<()> {
    let binary_path = get_cache_dir().join(get_binary_name());
    if binary_path.exists() {
        fs::remove_file(&binary_path).context("Failed to remove cached dcm2niix")?;
        info!("Removed cached dcm2niix at {:?}", binary_path);
    }
    Ok(())
}

/// Get the path to the cached dcm2niix binary if it exists
///
/// Returns `Some(path)` if a cached binary exists, `None` otherwise.
/// Does not verify the binary is valid or executable.
pub fn get_cached_binary_path() -> Option<PathBuf> {
    let binary_path = get_cache_dir().join(get_binary_name());
    if binary_path.exists() {
        Some(binary_path)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_embedded_binary() {
        // This will return false unless embed-dcm2niix feature is enabled
        let has_binary = has_embedded_binary();
        // Just verify it doesn't panic
        println!("has_embedded_binary: {}", has_binary);
    }

    #[test]
    fn test_get_binary_name() {
        let name = get_binary_name();
        #[cfg(target_os = "windows")]
        assert_eq!(name, "dcm2niix.exe");
        #[cfg(not(target_os = "windows"))]
        assert_eq!(name, "dcm2niix");
    }

    #[test]
    fn test_get_cache_dir() {
        let cache_dir = get_cache_dir();
        assert!(cache_dir.ends_with("dicom2nii"));
    }

    #[test]
    fn test_embedded_binary_size() {
        let size = embedded_binary_size();
        // Without the feature, size should be 0
        #[cfg(not(feature = "embed-dcm2niix"))]
        assert_eq!(size, 0);
    }
}
