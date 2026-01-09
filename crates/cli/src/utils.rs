//! Utility Functions
//!
//! Common utility functions used across the CLI.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

/// Write data to a file atomically.
///
/// This function writes to a temporary file first, then renames it to the
/// target path. This ensures that the target file is never left in a
/// partially written state, even if the process is interrupted.
///
/// # Arguments
///
/// * `path` - The target file path
/// * `data` - The data to write
///
/// # Returns
///
/// Returns `Ok(())` if the write was successful, or an error if it failed.
///
/// # Example
///
/// ```ignore
/// use crate::utils::write_atomic;
///
/// write_atomic("config.json", b"{\"key\": \"value\"}")?;
/// ```
pub fn write_atomic<P: AsRef<Path>>(path: P, data: &[u8]) -> Result<()> {
    let path = path.as_ref();

    // Create parent directory if it doesn't exist
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
    }

    // Generate temp file path in the same directory
    let temp_path = path.with_extension("tmp");

    // Write to temp file
    fs::write(&temp_path, data)
        .with_context(|| format!("Failed to write temp file: {}", temp_path.display()))?;

    // Rename temp file to target (atomic on most filesystems)
    fs::rename(&temp_path, path).with_context(|| {
        // Clean up temp file on error
        let _ = fs::remove_file(&temp_path);
        format!("Failed to rename temp file to: {}", path.display())
    })?;

    Ok(())
}

/// Write string data to a file atomically.
///
/// Convenience wrapper around `write_atomic` for string data.
pub fn write_atomic_string<P: AsRef<Path>>(path: P, data: &str) -> Result<()> {
    write_atomic(path, data.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_write_atomic_creates_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.txt");

        write_atomic(&path, b"hello world").unwrap();

        assert!(path.exists());
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello world");
    }

    #[test]
    fn test_write_atomic_creates_parent_dirs() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nested").join("dir").join("test.txt");

        write_atomic(&path, b"nested content").unwrap();

        assert!(path.exists());
        assert_eq!(fs::read_to_string(&path).unwrap(), "nested content");
    }

    #[test]
    fn test_write_atomic_overwrites_existing() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.txt");

        fs::write(&path, "original").unwrap();
        write_atomic(&path, b"updated").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "updated");
    }

    #[test]
    fn test_write_atomic_string() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.txt");

        write_atomic_string(&path, "string content").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "string content");
    }
}
