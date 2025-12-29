//! Error types for dx-js-runtime
//!
//! This module provides comprehensive error types with detailed messages
//! to help developers debug issues effectively.

use thiserror::Error;

/// Result type for dx-js-runtime operations
pub type DxResult<T> = Result<T, DxError>;

/// Errors that can occur in dx-js-runtime
#[derive(Error, Debug)]
pub enum DxError {
    /// Parse error with location information
    #[error("Parse error in {file} at line {line}, column {column}: {message}")]
    ParseErrorWithLocation {
        file: String,
        line: usize,
        column: usize,
        message: String,
    },

    /// Simple parse error without location
    #[error("Parse error: {0}")]
    ParseError(String),

    /// Type error (e.g., calling non-function, accessing property on null)
    #[error("TypeError: {message}")]
    TypeError { message: String },

    /// Reference error (e.g., undefined variable)
    #[error("ReferenceError: {name} is not defined")]
    ReferenceError { name: String },

    /// Syntax error in JSON parsing
    #[error("SyntaxError: {message} at line {line}, column {column}")]
    SyntaxError {
        message: String,
        line: usize,
        column: usize,
    },

    /// Range error (e.g., invalid array length)
    #[error("RangeError: {0}")]
    RangeError(String),

    /// Compilation error
    #[error("Compilation error: {0}")]
    CompileError(String),

    /// Runtime error
    #[error("Runtime error: {0}")]
    RuntimeError(String),

    /// Cache error
    #[error("Cache error: {0}")]
    CacheError(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(String),

    /// Module not found with resolution details
    #[error("Module not found: '{specifier}' (imported from '{importer}')\n  Searched paths:\n{searched_paths}")]
    ModuleNotFoundDetailed {
        specifier: String,
        importer: String,
        searched_paths: String,
    },

    /// Simple module not found
    #[error("Module not found: {0}")]
    ModuleNotFound(String),

    /// Package installation error
    #[error("Package installation failed: {package}@{version}\n  Reason: {reason}\n  Suggestion: {suggestion}")]
    PackageInstallError {
        package: String,
        version: String,
        reason: String,
        suggestion: String,
    },

    /// Network error
    #[error("Network error: {message}\n  URL: {url}\n  Suggestion: Check your network connection and try again.")]
    NetworkError { message: String, url: String },

    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),
}

impl DxError {
    /// Create a TypeError for calling a non-function
    pub fn not_a_function(value_type: &str) -> Self {
        DxError::TypeError {
            message: format!("{} is not a function", value_type),
        }
    }

    /// Create a TypeError for accessing property on null/undefined
    pub fn cannot_read_property(property: &str, value_type: &str) -> Self {
        DxError::TypeError {
            message: format!("Cannot read property '{}' of {}", property, value_type),
        }
    }

    /// Create a TypeError for Object methods receiving non-objects
    pub fn object_method_non_object(method: &str, value_type: &str) -> Self {
        DxError::TypeError {
            message: format!("Object.{} called on non-object (received {})", method, value_type),
        }
    }

    /// Create a SyntaxError for JSON parsing
    pub fn json_parse_error(message: &str, line: usize, column: usize) -> Self {
        DxError::SyntaxError {
            message: message.to_string(),
            line,
            column,
        }
    }

    /// Create a module not found error with search details
    pub fn module_not_found_detailed(specifier: &str, importer: &str, searched: &[String]) -> Self {
        let searched_paths =
            searched.iter().map(|p| format!("    - {}", p)).collect::<Vec<_>>().join("\n");

        DxError::ModuleNotFoundDetailed {
            specifier: specifier.to_string(),
            importer: importer.to_string(),
            searched_paths,
        }
    }

    /// Create a package installation error
    pub fn package_install_failed(
        package: &str,
        version: &str,
        reason: &str,
        suggestion: &str,
    ) -> Self {
        DxError::PackageInstallError {
            package: package.to_string(),
            version: version.to_string(),
            reason: reason.to_string(),
            suggestion: suggestion.to_string(),
        }
    }

    /// Create a network error
    pub fn network_error(message: &str, url: &str) -> Self {
        DxError::NetworkError {
            message: message.to_string(),
            url: url.to_string(),
        }
    }

    /// Get a user-friendly error message with suggestions
    pub fn user_message(&self) -> String {
        match self {
            DxError::TypeError { message } => {
                format!(
                    "TypeError: {}\n\nThis error occurs when you try to use a value in a way that's not allowed for its type.\nCheck that you're calling functions correctly and accessing properties on valid objects.",
                    message
                )
            }
            DxError::ReferenceError { name } => {
                format!(
                    "ReferenceError: {} is not defined\n\nThis variable hasn't been declared. Check for:\n  - Typos in the variable name\n  - Missing imports\n  - Variable declared in a different scope",
                    name
                )
            }
            DxError::SyntaxError {
                message,
                line,
                column,
            } => {
                format!(
                    "SyntaxError at line {}, column {}: {}\n\nCheck your JSON syntax. Common issues:\n  - Missing quotes around strings\n  - Trailing commas\n  - Unescaped special characters",
                    line, column, message
                )
            }
            DxError::ModuleNotFoundDetailed {
                specifier,
                importer,
                searched_paths,
            } => {
                format!(
                    "Cannot find module '{}'\n\nImported from: {}\n\nSearched paths:\n{}\n\nSuggestions:\n  - Check if the package is installed: dx add {}\n  - Verify the import path is correct\n  - Check for typos in the module name",
                    specifier, importer, searched_paths, specifier
                )
            }
            _ => self.to_string(),
        }
    }
}

impl From<anyhow::Error> for DxError {
    fn from(err: anyhow::Error) -> Self {
        DxError::Internal(err.to_string())
    }
}

impl From<std::io::Error> for DxError {
    fn from(err: std::io::Error) -> Self {
        DxError::IoError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_error_not_a_function() {
        let err = DxError::not_a_function("undefined");
        assert!(err.to_string().contains("undefined is not a function"));
    }

    #[test]
    fn test_type_error_cannot_read_property() {
        let err = DxError::cannot_read_property("foo", "null");
        assert!(err.to_string().contains("Cannot read property 'foo' of null"));
    }

    #[test]
    fn test_json_parse_error() {
        let err = DxError::json_parse_error("Unexpected token", 5, 10);
        assert!(err.to_string().contains("line 5"));
        assert!(err.to_string().contains("column 10"));
    }

    #[test]
    fn test_module_not_found_detailed() {
        let err = DxError::module_not_found_detailed(
            "lodash",
            "./src/index.js",
            &[
                "./node_modules/lodash".to_string(),
                "../node_modules/lodash".to_string(),
            ],
        );
        let msg = err.to_string();
        assert!(msg.contains("lodash"));
        assert!(msg.contains("./src/index.js"));
    }
}
