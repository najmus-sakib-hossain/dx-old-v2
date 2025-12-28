//! Cross-platform utilities for path handling, symlinks, and permissions
//!
//! This module provides platform-agnostic abstractions for:
//! - Path separator handling
//! - Symlink creation
//! - File permission management

use std::path::{Path, PathBuf};
use std::fs;
use crate::Result;
use crate::error::Error;

/// Normalize path separators for the current platform
pub fn normalize_path(path: &str) -> PathBuf {
    // Convert forward slashes to platform-native separators
    let normalized = if cfg!(windows) {
        path.replace('/', "\\")
    } else {
        path.replace('\\', "/")
    };
    PathBuf::from(normalized)
}

/// Convert path to use forward slashes (for storage/serialization)
pub fn to_unix_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Join paths in a cross-platform way
pub fn join_paths(base: &Path, relative: &str) -> PathBuf {
    let normalized = normalize_path(relative);
    base.join(normalized)
}

/// Check if a path is safe (no traversal attacks)
pub fn is_safe_path(path: &Path) -> bool {
    let path_str = path.to_string_lossy();
    
    // Check for path traversal patterns
    if path_str.contains("..") {
        return false;
    }
    
    // Check for absolute paths on Windows
    #[cfg(windows)]
    {
        if path_str.contains(':') && !path_str.starts_with('.') {
            return false;
        }
    }
    
    // Check for absolute paths on Unix
    #[cfg(unix)]
    {
        if path_str.starts_with('/') {
            return false;
        }
    }
    
    true
}

/// Create a symlink (cross-platform)
pub fn create_symlink(target: &Path, link: &Path) -> Result<()> {
    // Ensure parent directory exists
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)?;
    }

    #[cfg(windows)]
    {
        // On Windows, we need to determine if target is a file or directory
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(target, link)?;
        } else {
            std::os::windows::fs::symlink_file(target, link)?;
        }
    }

    Ok(())
}

/// Create a junction point (Windows) or symlink (Unix)
/// Junction points don't require admin privileges on Windows
pub fn create_junction(target: &Path, link: &Path) -> Result<()> {
    // Ensure parent directory exists
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }

    #[cfg(windows)]
    {
        // Use junction crate for Windows junction points
        // Junction points work without admin privileges
        junction::create(target, link)
            .map_err(|e| Error::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;
    }

    #[cfg(not(windows))]
    {
        // On Unix, just use symlinks
        std::os::unix::fs::symlink(target, link)?;
    }

    Ok(())
}

/// Check if a path is a symlink
pub fn is_symlink(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

/// Read symlink target
pub fn read_link(path: &Path) -> Result<PathBuf> {
    fs::read_link(path).map_err(Error::from)
}

/// File permissions abstraction
#[derive(Debug, Clone, Copy)]
pub struct FilePermissions {
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
}

impl FilePermissions {
    /// Create from Unix mode
    pub fn from_mode(mode: u32) -> Self {
        Self {
            readable: mode & 0o400 != 0,
            writable: mode & 0o200 != 0,
            executable: mode & 0o100 != 0,
        }
    }

    /// Convert to Unix mode
    pub fn to_mode(&self) -> u32 {
        let mut mode = 0o644; // Default: rw-r--r--
        if self.executable {
            mode |= 0o111; // Add execute bits
        }
        mode
    }

    /// Default permissions for files
    pub fn default_file() -> Self {
        Self {
            readable: true,
            writable: true,
            executable: false,
        }
    }

    /// Default permissions for executables
    pub fn default_executable() -> Self {
        Self {
            readable: true,
            writable: true,
            executable: true,
        }
    }
}

/// Set file permissions (cross-platform)
pub fn set_permissions(path: &Path, perms: FilePermissions) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = perms.to_mode();
        fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    }

    #[cfg(windows)]
    {
        // Windows doesn't have Unix-style permissions
        // We can only set read-only flag
        let mut permissions = fs::metadata(path)?.permissions();
        permissions.set_readonly(!perms.writable);
        fs::set_permissions(path, permissions)?;
    }

    Ok(())
}

/// Get file permissions (cross-platform)
pub fn get_permissions(path: &Path) -> Result<FilePermissions> {
    let metadata = fs::metadata(path)?;
    
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = metadata.permissions().mode();
        Ok(FilePermissions::from_mode(mode))
    }

    #[cfg(windows)]
    {
        let readonly = metadata.permissions().readonly();
        Ok(FilePermissions {
            readable: true,
            writable: !readonly,
            executable: path.extension()
                .map(|ext| ext == "exe" || ext == "bat" || ext == "cmd")
                .unwrap_or(false),
        })
    }
}

/// Copy file with permissions preserved
pub fn copy_with_permissions(src: &Path, dst: &Path) -> Result<()> {
    // Ensure parent directory exists
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }

    // Copy file
    fs::copy(src, dst)?;

    // Preserve permissions
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let src_perms = fs::metadata(src)?.permissions();
        fs::set_permissions(dst, fs::Permissions::from_mode(src_perms.mode()))?;
    }

    Ok(())
}

/// Get the platform-specific executable extension
pub fn executable_extension() -> &'static str {
    if cfg!(windows) {
        ".exe"
    } else {
        ""
    }
}

/// Get the platform-specific path separator
pub fn path_separator() -> char {
    if cfg!(windows) {
        '\\'
    } else {
        '/'
    }
}

/// Check if running on Windows
pub fn is_windows() -> bool {
    cfg!(windows)
}

/// Check if running on macOS
pub fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

/// Check if running on Linux
pub fn is_linux() -> bool {
    cfg!(target_os = "linux")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_normalize_path() {
        let path = normalize_path("foo/bar/baz");
        assert!(path.to_string_lossy().contains("foo"));
        assert!(path.to_string_lossy().contains("bar"));
        assert!(path.to_string_lossy().contains("baz"));
    }

    #[test]
    fn test_to_unix_path() {
        let path = PathBuf::from("foo").join("bar").join("baz");
        let unix = to_unix_path(&path);
        assert_eq!(unix, "foo/bar/baz");
    }

    #[test]
    fn test_is_safe_path() {
        assert!(is_safe_path(Path::new("foo/bar")));
        assert!(is_safe_path(Path::new("./foo/bar")));
        assert!(!is_safe_path(Path::new("../foo/bar")));
        assert!(!is_safe_path(Path::new("foo/../bar")));
    }

    #[test]
    fn test_file_permissions() {
        let perms = FilePermissions::from_mode(0o755);
        assert!(perms.readable);
        assert!(perms.writable);
        assert!(perms.executable);

        let perms = FilePermissions::from_mode(0o644);
        assert!(perms.readable);
        assert!(perms.writable);
        assert!(!perms.executable);
    }

    #[test]
    fn test_symlink_creation() {
        let temp = TempDir::new().unwrap();
        let target = temp.path().join("target.txt");
        let link = temp.path().join("link.txt");

        // Create target file
        fs::write(&target, "hello").unwrap();

        // Create symlink
        let result = create_symlink(&target, &link);
        
        // On some systems (Windows without admin), this might fail
        if result.is_ok() {
            assert!(is_symlink(&link));
            let read_target = read_link(&link).unwrap();
            assert_eq!(read_target, target);
        }
    }

    #[test]
    fn test_copy_with_permissions() {
        let temp = TempDir::new().unwrap();
        let src = temp.path().join("src.txt");
        let dst = temp.path().join("dst.txt");

        fs::write(&src, "hello").unwrap();
        copy_with_permissions(&src, &dst).unwrap();

        assert!(dst.exists());
        assert_eq!(fs::read_to_string(&dst).unwrap(), "hello");
    }
}
