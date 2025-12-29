//! Error types for dx-js-runtime
//!
//! This module provides comprehensive error types with detailed messages
//! to help developers debug issues effectively.
//!
//! # Core Types
//!
//! - [`JsException`]: Structured JavaScript error with full context including stack traces
//! - [`JsErrorType`]: All JavaScript error types (TypeError, SyntaxError, etc.)
//! - [`StackFrame`]: A single frame in the call stack
//! - [`SourceLocation`]: Source location for error reporting
//! - [`CodeSnippet`]: Code snippet for error context
//! - [`ErrorFormatter`]: Trait for formatting errors for display

use std::fmt;
use thiserror::Error;

// ============================================================================
// JavaScript Error Types (JsErrorType enum)
// ============================================================================

/// All JavaScript error types as defined in ECMAScript specification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JsErrorType {
    /// Generic Error
    Error,
    /// TypeError - value is not of expected type
    TypeError,
    /// SyntaxError - invalid JavaScript syntax
    SyntaxError,
    /// ReferenceError - invalid reference (undefined variable)
    ReferenceError,
    /// RangeError - value out of allowed range
    RangeError,
    /// URIError - invalid URI handling
    URIError,
    /// EvalError - error in eval() (deprecated but still exists)
    EvalError,
    /// AggregateError - multiple errors wrapped together
    AggregateError,
    /// InternalError - internal engine error (non-standard)
    InternalError,
}

impl JsErrorType {
    /// Get the JavaScript constructor name for this error type
    pub fn name(&self) -> &'static str {
        match self {
            JsErrorType::Error => "Error",
            JsErrorType::TypeError => "TypeError",
            JsErrorType::SyntaxError => "SyntaxError",
            JsErrorType::ReferenceError => "ReferenceError",
            JsErrorType::RangeError => "RangeError",
            JsErrorType::URIError => "URIError",
            JsErrorType::EvalError => "EvalError",
            JsErrorType::AggregateError => "AggregateError",
            JsErrorType::InternalError => "InternalError",
        }
    }
}

impl fmt::Display for JsErrorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

// ============================================================================
// Source Location
// ============================================================================

/// Source location for error reporting
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    /// Source file path
    pub file: String,
    /// Line number (1-indexed)
    pub line: u32,
    /// Column number (1-indexed)
    pub column: u32,
}

impl SourceLocation {
    /// Create a new source location
    pub fn new(file: impl Into<String>, line: u32, column: u32) -> Self {
        Self {
            file: file.into(),
            line,
            column,
        }
    }
}

impl fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.file, self.line, self.column)
    }
}

// ============================================================================
// Stack Frame
// ============================================================================

/// A single frame in the call stack
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackFrame {
    /// Function name (or "<anonymous>" for anonymous functions)
    pub function_name: String,
    /// Source file path
    pub file: String,
    /// Line number (1-indexed)
    pub line: u32,
    /// Column number (1-indexed)
    pub column: u32,
    /// Whether this is a native (Rust) frame
    pub is_native: bool,
}

impl StackFrame {
    /// Create a new JavaScript stack frame
    pub fn new(function_name: impl Into<String>, file: impl Into<String>, line: u32, column: u32) -> Self {
        Self {
            function_name: function_name.into(),
            file: file.into(),
            line,
            column,
            is_native: false,
        }
    }

    /// Create a native (Rust built-in) stack frame
    pub fn native(function_name: impl Into<String>) -> Self {
        Self {
            function_name: function_name.into(),
            file: "<native>".to_string(),
            line: 0,
            column: 0,
            is_native: true,
        }
    }

    /// Format as V8-style stack trace line
    pub fn format_v8_style(&self) -> String {
        if self.is_native {
            format!("    at {} (<native>)", self.function_name)
        } else if self.function_name.is_empty() || self.function_name == "<anonymous>" {
            format!("    at {}:{}:{}", self.file, self.line, self.column)
        } else {
            format!("    at {} ({}:{}:{})", self.function_name, self.file, self.line, self.column)
        }
    }
}

impl fmt::Display for StackFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.format_v8_style())
    }
}

// ============================================================================
// Code Snippet
// ============================================================================

/// Code snippet for error context
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSnippet {
    /// Lines of code around the error (line_number, line_content)
    pub lines: Vec<(u32, String)>,
    /// The line number with the error
    pub error_line: u32,
    /// Column range to highlight (start, end)
    pub highlight_range: (u32, u32),
}

impl CodeSnippet {
    /// Create a new code snippet
    pub fn new(lines: Vec<(u32, String)>, error_line: u32, highlight_start: u32, highlight_end: u32) -> Self {
        Self {
            lines,
            error_line,
            highlight_range: (highlight_start, highlight_end),
        }
    }

    /// Create a code snippet from source code around a specific line
    pub fn from_source(source: &str, error_line: u32, error_column: u32, context_lines: u32) -> Self {
        let lines: Vec<&str> = source.lines().collect();
        let error_line_idx = error_line.saturating_sub(1) as usize;
        
        let start_line = error_line.saturating_sub(context_lines);
        let end_line = (error_line + context_lines).min(lines.len() as u32);
        
        let snippet_lines: Vec<(u32, String)> = (start_line..=end_line)
            .filter_map(|line_num| {
                let idx = line_num.saturating_sub(1) as usize;
                lines.get(idx).map(|&content| (line_num, content.to_string()))
            })
            .collect();

        // Determine highlight range (highlight the token at error_column)
        let highlight_end = if let Some(line_content) = lines.get(error_line_idx) {
            let col_idx = error_column.saturating_sub(1) as usize;
            let remaining = &line_content[col_idx.min(line_content.len())..];
            let token_len = remaining
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .count()
                .max(1);
            error_column + token_len as u32
        } else {
            error_column + 1
        };

        Self {
            lines: snippet_lines,
            error_line,
            highlight_range: (error_column, highlight_end),
        }
    }

    /// Format the snippet with line numbers and error indicator
    pub fn format(&self) -> String {
        let mut output = String::new();
        let max_line_num = self.lines.iter().map(|(n, _)| *n).max().unwrap_or(0);
        let line_num_width = max_line_num.to_string().len();

        for (line_num, content) in &self.lines {
            let prefix = if *line_num == self.error_line { ">" } else { " " };
            output.push_str(&format!(
                "{} {:>width$} | {}\n",
                prefix,
                line_num,
                content,
                width = line_num_width
            ));

            // Add error indicator line
            if *line_num == self.error_line {
                let (start, end) = self.highlight_range;
                let padding = " ".repeat(line_num_width + 4 + start.saturating_sub(1) as usize);
                let indicator = "^".repeat((end - start).max(1) as usize);
                output.push_str(&format!("{}{}\n", padding, indicator));
            }
        }

        output
    }
}

// ============================================================================
// JsException - Structured JavaScript Error
// ============================================================================

/// Structured JavaScript error with full context
#[derive(Debug, Clone)]
pub struct JsException {
    /// Error type (TypeError, SyntaxError, etc.)
    pub error_type: JsErrorType,
    /// Error message
    pub message: String,
    /// Stack frames from innermost to outermost
    pub stack: Vec<StackFrame>,
    /// Original source location where error was thrown
    pub location: Option<SourceLocation>,
    /// Code snippet around the error
    pub snippet: Option<CodeSnippet>,
    /// Expected type (for type errors)
    pub expected_type: Option<String>,
    /// Received type (for type errors)
    pub received_type: Option<String>,
}

impl JsException {
    /// Create a new JavaScript exception
    pub fn new(error_type: JsErrorType, message: impl Into<String>) -> Self {
        Self {
            error_type,
            message: message.into(),
            stack: Vec::new(),
            location: None,
            snippet: None,
            expected_type: None,
            received_type: None,
        }
    }

    /// Create a new exception with location
    pub fn with_location(
        error_type: JsErrorType,
        message: impl Into<String>,
        file: impl Into<String>,
        line: u32,
        column: u32,
    ) -> Self {
        Self {
            error_type,
            message: message.into(),
            stack: Vec::new(),
            location: Some(SourceLocation::new(file, line, column)),
            snippet: None,
            expected_type: None,
            received_type: None,
        }
    }

    /// Get the error type name
    pub fn error_type_name(&self) -> &'static str {
        self.error_type.name()
    }

    /// Add a stack frame
    pub fn push_frame(&mut self, frame: StackFrame) {
        self.stack.push(frame);
    }

    /// Set the code snippet
    pub fn with_snippet(mut self, snippet: CodeSnippet) -> Self {
        self.snippet = Some(snippet);
        self
    }

    /// Set type information for type errors
    pub fn with_type_info(mut self, expected: impl Into<String>, received: impl Into<String>) -> Self {
        self.expected_type = Some(expected.into());
        self.received_type = Some(received.into());
        self
    }

    /// Add source location
    pub fn at_location(mut self, file: impl Into<String>, line: u32, column: u32) -> Self {
        self.location = Some(SourceLocation::new(file, line, column));
        self
    }

    /// Format the stack trace in V8 style
    pub fn format_stack_trace(&self) -> String {
        if self.stack.is_empty() {
            return String::new();
        }
        self.stack.iter().map(|f| f.format_v8_style()).collect::<Vec<_>>().join("\n")
    }

    /// Create a TypeError
    pub fn type_error(message: impl Into<String>) -> Self {
        Self::new(JsErrorType::TypeError, message)
    }

    /// Create a SyntaxError
    pub fn syntax_error(message: impl Into<String>) -> Self {
        Self::new(JsErrorType::SyntaxError, message)
    }

    /// Create a ReferenceError
    pub fn reference_error(message: impl Into<String>) -> Self {
        Self::new(JsErrorType::ReferenceError, message)
    }

    /// Create a RangeError
    pub fn range_error(message: impl Into<String>) -> Self {
        Self::new(JsErrorType::RangeError, message)
    }

    /// Create an out-of-memory RangeError
    pub fn out_of_memory() -> Self {
        Self::new(JsErrorType::RangeError, "JavaScript heap out of memory")
    }
}

impl fmt::Display for JsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Format: ErrorType: message
        write!(f, "{}: {}", self.error_type, self.message)?;

        // Add type info if present
        if let (Some(expected), Some(received)) = (&self.expected_type, &self.received_type) {
            write!(f, " (expected {}, got {})", expected, received)?;
        }

        // Add location if present
        if let Some(loc) = &self.location {
            write!(f, "\n    at {}", loc)?;
        }

        // Add stack trace if present
        if !self.stack.is_empty() {
            write!(f, "\n{}", self.format_stack_trace())?;
        }

        Ok(())
    }
}

impl std::error::Error for JsException {}

// ============================================================================
// Error Formatter Trait
// ============================================================================

/// Error formatter for human-readable output
pub trait ErrorFormatter {
    /// Format error as plain text
    fn format(&self, error: &JsException) -> String;
    
    /// Format error with ANSI colors
    fn format_colored(&self, error: &JsException) -> String;
}

/// Default error formatter implementation
#[derive(Debug, Default)]
pub struct DefaultErrorFormatter;

impl ErrorFormatter for DefaultErrorFormatter {
    fn format(&self, error: &JsException) -> String {
        let mut output = String::new();

        // Error header
        output.push_str(&format!("{}: {}\n", error.error_type, error.message));

        // Type info for type errors
        if let (Some(expected), Some(received)) = (&error.expected_type, &error.received_type) {
            output.push_str(&format!("  Expected: {}\n  Received: {}\n", expected, received));
        }

        // Location
        if let Some(loc) = &error.location {
            output.push_str(&format!("\n  at {}\n", loc));
        }

        // Code snippet
        if let Some(snippet) = &error.snippet {
            output.push_str("\n");
            output.push_str(&snippet.format());
        }

        // Stack trace
        if !error.stack.is_empty() {
            output.push_str("\nStack trace:\n");
            output.push_str(&error.format_stack_trace());
            output.push('\n');
        }

        output
    }

    fn format_colored(&self, error: &JsException) -> String {
        let mut output = String::new();

        // Error header in red
        output.push_str(&format!(
            "\x1b[31m{}: {}\x1b[0m\n",
            error.error_type, error.message
        ));

        // Type info in yellow
        if let (Some(expected), Some(received)) = (&error.expected_type, &error.received_type) {
            output.push_str(&format!(
                "  \x1b[33mExpected:\x1b[0m {}\n  \x1b[33mReceived:\x1b[0m {}\n",
                expected, received
            ));
        }

        // Location in cyan
        if let Some(loc) = &error.location {
            output.push_str(&format!("\n  \x1b[36mat {}\x1b[0m\n", loc));
        }

        // Code snippet with highlighting
        if let Some(snippet) = &error.snippet {
            output.push_str("\n");
            for (line_num, content) in &snippet.lines {
                if *line_num == snippet.error_line {
                    output.push_str(&format!(
                        "\x1b[31m>\x1b[0m {:>4} | {}\n",
                        line_num, content
                    ));
                    // Error indicator in red
                    let (start, end) = snippet.highlight_range;
                    let padding = " ".repeat(7 + start.saturating_sub(1) as usize);
                    let indicator = "^".repeat((end - start).max(1) as usize);
                    output.push_str(&format!("{}\x1b[31m{}\x1b[0m\n", padding, indicator));
                } else {
                    output.push_str(&format!("  {:>4} | {}\n", line_num, content));
                }
            }
        }

        // Stack trace in dim
        if !error.stack.is_empty() {
            output.push_str("\n\x1b[2mStack trace:\x1b[0m\n");
            for frame in &error.stack {
                output.push_str(&format!("\x1b[2m{}\x1b[0m\n", frame.format_v8_style()));
            }
        }

        output
    }
}

// ============================================================================
// DxError - Internal Error Type (existing)
// ============================================================================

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

    // ========================================================================
    // JsErrorType Tests
    // ========================================================================

    #[test]
    fn test_js_error_type_names() {
        assert_eq!(JsErrorType::Error.name(), "Error");
        assert_eq!(JsErrorType::TypeError.name(), "TypeError");
        assert_eq!(JsErrorType::SyntaxError.name(), "SyntaxError");
        assert_eq!(JsErrorType::ReferenceError.name(), "ReferenceError");
        assert_eq!(JsErrorType::RangeError.name(), "RangeError");
        assert_eq!(JsErrorType::URIError.name(), "URIError");
        assert_eq!(JsErrorType::EvalError.name(), "EvalError");
        assert_eq!(JsErrorType::AggregateError.name(), "AggregateError");
        assert_eq!(JsErrorType::InternalError.name(), "InternalError");
    }

    #[test]
    fn test_js_error_type_display() {
        assert_eq!(format!("{}", JsErrorType::TypeError), "TypeError");
        assert_eq!(format!("{}", JsErrorType::SyntaxError), "SyntaxError");
    }

    // ========================================================================
    // SourceLocation Tests
    // ========================================================================

    #[test]
    fn test_source_location_new() {
        let loc = SourceLocation::new("test.js", 10, 5);
        assert_eq!(loc.file, "test.js");
        assert_eq!(loc.line, 10);
        assert_eq!(loc.column, 5);
    }

    #[test]
    fn test_source_location_display() {
        let loc = SourceLocation::new("src/index.js", 42, 15);
        assert_eq!(format!("{}", loc), "src/index.js:42:15");
    }

    // ========================================================================
    // StackFrame Tests
    // ========================================================================

    #[test]
    fn test_stack_frame_new() {
        let frame = StackFrame::new("myFunction", "test.js", 10, 5);
        assert_eq!(frame.function_name, "myFunction");
        assert_eq!(frame.file, "test.js");
        assert_eq!(frame.line, 10);
        assert_eq!(frame.column, 5);
        assert!(!frame.is_native);
    }

    #[test]
    fn test_stack_frame_native() {
        let frame = StackFrame::native("Array.prototype.map");
        assert_eq!(frame.function_name, "Array.prototype.map");
        assert_eq!(frame.file, "<native>");
        assert!(frame.is_native);
    }

    #[test]
    fn test_stack_frame_format_v8_style() {
        let frame = StackFrame::new("myFunction", "test.js", 10, 5);
        assert_eq!(frame.format_v8_style(), "    at myFunction (test.js:10:5)");

        let native_frame = StackFrame::native("console.log");
        assert_eq!(native_frame.format_v8_style(), "    at console.log (<native>)");

        let anon_frame = StackFrame::new("<anonymous>", "test.js", 5, 1);
        assert_eq!(anon_frame.format_v8_style(), "    at test.js:5:1");
    }

    // ========================================================================
    // CodeSnippet Tests
    // ========================================================================

    #[test]
    fn test_code_snippet_from_source() {
        let source = "function foo() {\n  let x = 1;\n  return x + y;\n}\n";
        let snippet = CodeSnippet::from_source(source, 3, 14, 1);
        
        assert_eq!(snippet.error_line, 3);
        assert!(!snippet.lines.is_empty());
        assert!(snippet.lines.iter().any(|(n, _)| *n == 3));
    }

    #[test]
    fn test_code_snippet_format() {
        let snippet = CodeSnippet::new(
            vec![
                (1, "function foo() {".to_string()),
                (2, "  return x + y;".to_string()),
                (3, "}".to_string()),
            ],
            2,
            10,
            11,
        );
        
        let formatted = snippet.format();
        assert!(formatted.contains("> 2 |"));
        assert!(formatted.contains("^"));
    }

    // ========================================================================
    // JsException Tests
    // ========================================================================

    #[test]
    fn test_js_exception_new() {
        let err = JsException::new(JsErrorType::TypeError, "undefined is not a function");
        assert_eq!(err.error_type, JsErrorType::TypeError);
        assert_eq!(err.message, "undefined is not a function");
        assert!(err.stack.is_empty());
        assert!(err.location.is_none());
    }

    #[test]
    fn test_js_exception_with_location() {
        let err = JsException::with_location(
            JsErrorType::SyntaxError,
            "Unexpected token",
            "test.js",
            10,
            5,
        );
        
        assert_eq!(err.error_type, JsErrorType::SyntaxError);
        assert!(err.location.is_some());
        let loc = err.location.unwrap();
        assert_eq!(loc.file, "test.js");
        assert_eq!(loc.line, 10);
        assert_eq!(loc.column, 5);
    }

    #[test]
    fn test_js_exception_with_type_info() {
        let err = JsException::type_error("Cannot call non-function")
            .with_type_info("function", "undefined");
        
        assert_eq!(err.expected_type, Some("function".to_string()));
        assert_eq!(err.received_type, Some("undefined".to_string()));
    }

    #[test]
    fn test_js_exception_push_frame() {
        let mut err = JsException::type_error("test error");
        err.push_frame(StackFrame::new("inner", "test.js", 10, 1));
        err.push_frame(StackFrame::new("outer", "test.js", 20, 1));
        
        assert_eq!(err.stack.len(), 2);
        assert_eq!(err.stack[0].function_name, "inner");
        assert_eq!(err.stack[1].function_name, "outer");
    }

    #[test]
    fn test_js_exception_display() {
        let err = JsException::with_location(
            JsErrorType::TypeError,
            "undefined is not a function",
            "test.js",
            10,
            5,
        );
        
        let display = format!("{}", err);
        assert!(display.contains("TypeError"));
        assert!(display.contains("undefined is not a function"));
        assert!(display.contains("test.js:10:5"));
    }

    #[test]
    fn test_js_exception_format_stack_trace() {
        let mut err = JsException::type_error("test");
        err.push_frame(StackFrame::new("foo", "a.js", 1, 1));
        err.push_frame(StackFrame::new("bar", "b.js", 2, 1));
        
        let trace = err.format_stack_trace();
        assert!(trace.contains("at foo (a.js:1:1)"));
        assert!(trace.contains("at bar (b.js:2:1)"));
    }

    #[test]
    fn test_js_exception_out_of_memory() {
        let err = JsException::out_of_memory();
        assert_eq!(err.error_type, JsErrorType::RangeError);
        assert!(err.message.contains("heap out of memory"));
    }

    // ========================================================================
    // ErrorFormatter Tests
    // ========================================================================

    #[test]
    fn test_default_error_formatter() {
        let formatter = DefaultErrorFormatter;
        let err = JsException::with_location(
            JsErrorType::TypeError,
            "Cannot read property 'foo' of undefined",
            "test.js",
            10,
            5,
        );
        
        let output = formatter.format(&err);
        assert!(output.contains("TypeError"));
        assert!(output.contains("Cannot read property"));
        assert!(output.contains("test.js:10:5"));
    }

    #[test]
    fn test_error_formatter_with_type_info() {
        let formatter = DefaultErrorFormatter;
        let err = JsException::type_error("Type mismatch")
            .with_type_info("number", "string");
        
        let output = formatter.format(&err);
        assert!(output.contains("Expected: number"));
        assert!(output.contains("Received: string"));
    }

    // ========================================================================
    // DxError Tests (existing)
    // ========================================================================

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
