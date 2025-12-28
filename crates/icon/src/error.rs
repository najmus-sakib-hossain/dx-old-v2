//! Error types for the DX Icon library.
//!
//! This module defines the `IconError` enum and `Result` type alias
//! for consistent error handling across the crate.

use thiserror::Error;

/// Error type for icon operations.
#[derive(Error, Debug)]
pub enum IconError {
    /// Icon set with the given prefix was not found.
    #[error("Icon set not found: {0}")]
    SetNotFound(String),

    /// Icon with the given ID was not found in the specified set.
    #[error("Icon not found: {prefix}:{id}")]
    IconNotFound {
        /// The icon set prefix
        prefix: String,
        /// The icon ID
        id: String,
    },

    /// A required field is missing from the data.
    #[error("Missing required field: {0}")]
    MissingField(&'static str),

    /// Failed to parse an icon set from a file.
    #[error("Failed to parse icon set from {path}: {reason}")]
    ParseError {
        /// Path to the file that failed to parse
        path: String,
        /// Reason for the parse failure
        reason: String,
    },

    /// Failed to convert data to DX format.
    #[error("Failed to convert to DX format: {0}")]
    ConversionError(String),

    /// I/O error occurred.
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// JSON parsing error.
    #[error("JSON parse error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// DX Serializer error.
    #[error("DX serializer error: {0}")]
    DxError(String),
}

impl IconError {
    /// Create a new SetNotFound error.
    pub fn set_not_found(prefix: impl Into<String>) -> Self {
        Self::SetNotFound(prefix.into())
    }

    /// Create a new IconNotFound error.
    pub fn icon_not_found(prefix: impl Into<String>, id: impl Into<String>) -> Self {
        Self::IconNotFound {
            prefix: prefix.into(),
            id: id.into(),
        }
    }

    /// Create a new ParseError.
    pub fn parse_error(path: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::ParseError {
            path: path.into(),
            reason: reason.into(),
        }
    }

    /// Create a new ConversionError.
    pub fn conversion_error(msg: impl Into<String>) -> Self {
        Self::ConversionError(msg.into())
    }

    /// Create a new DxError.
    pub fn dx_error(msg: impl Into<String>) -> Self {
        Self::DxError(msg.into())
    }
}

/// Result type alias for icon operations.
pub type Result<T> = std::result::Result<T, IconError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_not_found_error() {
        let err = IconError::set_not_found("heroicons");
        assert_eq!(err.to_string(), "Icon set not found: heroicons");
    }

    #[test]
    fn test_icon_not_found_error() {
        let err = IconError::icon_not_found("heroicons", "home");
        assert_eq!(err.to_string(), "Icon not found: heroicons:home");
    }

    #[test]
    fn test_missing_field_error() {
        let err = IconError::MissingField("prefix");
        assert_eq!(err.to_string(), "Missing required field: prefix");
    }

    #[test]
    fn test_parse_error() {
        let err = IconError::parse_error("/path/to/file.json", "invalid JSON");
        assert_eq!(
            err.to_string(),
            "Failed to parse icon set from /path/to/file.json: invalid JSON"
        );
    }

    #[test]
    fn test_conversion_error() {
        let err = IconError::conversion_error("invalid icon data");
        assert_eq!(err.to_string(), "Failed to convert to DX format: invalid icon data");
    }

    #[test]
    fn test_dx_error() {
        let err = IconError::dx_error("serialization failed");
        assert_eq!(err.to_string(), "DX serializer error: serialization failed");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: IconError = io_err.into();
        assert!(matches!(err, IconError::IoError(_)));
    }
}
