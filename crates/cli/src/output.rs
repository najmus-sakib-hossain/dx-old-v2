//! Shared output formatting utilities for CLI commands.
//!
//! This module provides consistent output formatting across all asset commands
//! (icon, font, media) with support for table, JSON, and simple text formats.

use clap::ValueEnum;
use serde::Serialize;

/// Output format for CLI commands.
///
/// All asset commands (icon, font, media) support these three output formats
/// for consistent programmatic and human-readable output.
#[derive(Debug, Clone, ValueEnum, Default, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable table format with colors and formatting
    #[default]
    Table,
    /// JSON format for programmatic consumption by extensions and scripts
    Json,
    /// Minimal text format for scripting and piping
    Simple,
}

/// Standard success response wrapper for JSON output.
///
/// All successful JSON responses follow this structure for consistency.
#[derive(Debug, Clone, Serialize)]
// Public API: Used by command handlers for JSON output formatting
#[allow(dead_code)]
pub struct SuccessResponse<T: Serialize> {
    /// Whether the operation succeeded
    pub success: bool,
    /// CLI version for compatibility tracking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Total count of results (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
    /// The actual results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<T>,
    /// Single result (for get operations)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<T>,
    /// Optional message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

// Public API: Builder methods for SuccessResponse
#[allow(dead_code)]
impl<T: Serialize> SuccessResponse<T> {
    /// Create a new success response with results array
    pub fn with_results(results: T, total: usize) -> Self {
        Self {
            success: true,
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            total: Some(total),
            results: Some(results),
            result: None,
            message: None,
        }
    }

    /// Create a new success response with a single result
    pub fn with_result(result: T) -> Self {
        Self {
            success: true,
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            total: None,
            results: None,
            result: Some(result),
            message: None,
        }
    }

    /// Create a new success response with just a message
    pub fn with_message(message: impl Into<String>) -> Self {
        Self {
            success: true,
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            total: None,
            results: None,
            result: None,
            message: Some(message.into()),
        }
    }
}

/// Standard error response for JSON output.
///
/// All error JSON responses follow this structure for consistency.
#[derive(Debug, Clone, Serialize)]
// Public API: Used by command handlers for JSON error output
#[allow(dead_code)]
pub struct ErrorResponse {
    /// Always false for error responses
    pub success: bool,
    /// CLI version for compatibility tracking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Error message
    pub error: String,
    /// Error code for programmatic handling
    pub code: String,
    /// Optional hint for resolving the error
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Optional additional details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

// Public API: Builder methods for ErrorResponse
#[allow(dead_code)]
impl ErrorResponse {
    /// Create a new error response with CLI version included by default
    pub fn new(error: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            success: false,
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            error: error.into(),
            code: code.into(),
            hint: None,
            details: None,
        }
    }

    /// Add a hint to the error response
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Add details to the error response
    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }
}

/// Error codes used across all asset commands.
// Public API: Standard error codes for programmatic error handling
#[allow(dead_code)]
pub mod error_codes {
    /// Invalid command arguments
    pub const INVALID_ARG: &str = "INVALID_ARG";
    /// Asset not found
    pub const NOT_FOUND: &str = "NOT_FOUND";
    /// Provider error (API failure, etc.)
    pub const PROVIDER_ERROR: &str = "PROVIDER_ERROR";
    /// Network error
    pub const NETWORK_ERROR: &str = "NETWORK_ERROR";
    /// Missing external dependency
    pub const MISSING_DEP: &str = "MISSING_DEP";
    /// File system error
    pub const FS_ERROR: &str = "FS_ERROR";
    /// Parse error
    pub const PARSE_ERROR: &str = "PARSE_ERROR";
}

/// Common asset fields that should be consistent across icon, font, and media.
///
/// These field names are used in JSON output for consistency:
/// - `id`: Unique identifier for the asset
/// - `name`: Human-readable display name
/// - `provider`: Source provider (icon set prefix, font provider, media provider)
/// - `type`: Asset type (icon, font, image, video, etc.)
// Public API: Standard field names for JSON output consistency
#[allow(dead_code)]
pub mod field_names {
    /// Unique identifier field
    pub const ID: &str = "id";
    /// Display name field
    pub const NAME: &str = "name";
    /// Provider/source field
    pub const PROVIDER: &str = "provider";
    /// Asset type field
    pub const TYPE: &str = "type";
}

/// Print JSON output with proper formatting.
// Public API: Utility function for JSON output
#[allow(dead_code)]
pub fn print_json<T: Serialize>(value: &T) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

/// Print error in the requested format.
// Public API: Utility function for error output
#[allow(dead_code)]
pub fn print_error(error: &ErrorResponse, format: &OutputFormat) -> anyhow::Result<()> {
    match format {
        OutputFormat::Json => {
            print_json(error)?;
        }
        OutputFormat::Table | OutputFormat::Simple => {
            use console::style;
            println!("{} {}", style("✗").red(), error.error);
            if let Some(hint) = &error.hint {
                println!("  Hint: {}", hint);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_default() {
        let format = OutputFormat::default();
        assert_eq!(format, OutputFormat::Table);
    }

    #[test]
    fn test_success_response_with_results() {
        let response = SuccessResponse::with_results(vec!["a", "b", "c"], 3);
        assert!(response.success);
        assert!(response.version.is_some());
        assert_eq!(response.total, Some(3));
        assert!(response.results.is_some());
        assert!(response.result.is_none());
    }

    #[test]
    fn test_success_response_with_result() {
        let response = SuccessResponse::with_result("single");
        assert!(response.success);
        assert!(response.version.is_some());
        assert!(response.total.is_none());
        assert!(response.results.is_none());
        assert!(response.result.is_some());
    }

    #[test]
    fn test_error_response() {
        let error = ErrorResponse::new("Test error", "TEST_CODE").with_hint("Try this instead");
        assert!(!error.success);
        assert!(error.version.is_some());
        assert_eq!(error.error, "Test error");
        assert_eq!(error.code, "TEST_CODE");
        assert_eq!(error.hint, Some("Try this instead".to_string()));
    }

    #[test]
    fn test_json_serialization() {
        let response = SuccessResponse::with_results(vec!["test"], 1);
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"success\":true"));
        assert!(json.contains("\"version\":"));
        assert!(json.contains("\"total\":1"));
    }

    #[test]
    fn test_error_json_serialization() {
        let error = ErrorResponse::new("Not found", error_codes::NOT_FOUND);
        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("\"success\":false"));
        assert!(json.contains("\"version\":"));
        assert!(json.contains("\"error\":\"Not found\""));
        assert!(json.contains("\"code\":\"NOT_FOUND\""));
    }
}
