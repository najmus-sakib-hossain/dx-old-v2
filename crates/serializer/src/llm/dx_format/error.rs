//! Error types for dx-serializer LLM format

use std::fmt;

/// Error types for dx format parsing and serialization
#[derive(Debug, Clone, PartialEq)]
pub enum DxError {
    /// Unexpected character encountered
    UnexpectedChar { char: char, pos: usize },
    /// Unterminated string literal
    UnterminatedString { pos: usize },
    /// Expected a specific token
    ExpectedToken {
        expected: String,
        got: String,
        pos: usize,
    },
    /// Invalid number format
    InvalidNumber { value: String, pos: usize },
    /// Schema mismatch in table row
    SchemaMismatch {
        expected: usize,
        got: usize,
        row: usize,
    },
    /// Invalid identifier
    InvalidIdentifier { value: String, pos: usize },
    /// Unexpected end of input
    UnexpectedEof { expected: String },
    /// Missing closing bracket
    MissingClosingBracket { bracket: char, pos: usize },
    /// Invalid nested structure
    InvalidNesting { msg: String, pos: usize },
    /// Recursion limit exceeded
    RecursionLimitExceeded { depth: usize, max: usize },
}

impl fmt::Display for DxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DxError::UnexpectedChar { char, pos } => {
                write!(f, "unexpected character '{}' at position {}", char, pos)
            }
            DxError::UnterminatedString { pos } => {
                write!(f, "unterminated string starting at position {}", pos)
            }
            DxError::ExpectedToken { expected, got, pos } => {
                write!(f, "expected {} but got '{}' at position {}", expected, got, pos)
            }
            DxError::InvalidNumber { value, pos } => {
                write!(f, "invalid number '{}' at position {}", value, pos)
            }
            DxError::SchemaMismatch { expected, got, row } => {
                write!(
                    f,
                    "schema mismatch at row {}: expected {} columns, got {}",
                    row, expected, got
                )
            }
            DxError::InvalidIdentifier { value, pos } => {
                write!(f, "invalid identifier '{}' at position {}", value, pos)
            }
            DxError::UnexpectedEof { expected } => {
                write!(f, "unexpected end of input, expected {}", expected)
            }
            DxError::MissingClosingBracket { bracket, pos } => {
                write!(f, "missing closing bracket '{}' for opening at position {}", bracket, pos)
            }
            DxError::InvalidNesting { msg, pos } => {
                write!(f, "invalid nesting at position {}: {}", pos, msg)
            }
            DxError::RecursionLimitExceeded { depth, max } => {
                write!(f, "recursion limit exceeded: depth {} exceeds maximum of {}", depth, max)
            }
        }
    }
}

impl std::error::Error for DxError {}
