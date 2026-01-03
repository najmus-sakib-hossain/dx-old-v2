//! Error types for dx-serializer LLM format V2

use thiserror::Error;

/// Errors that can occur during dx V2 format parsing or serialization
#[derive(Debug, Error)]
pub enum DxV2Error {
    /// Unexpected character in input
    #[error("Unexpected character '{char}' at position {pos}")]
    UnexpectedChar { char: char, pos: usize },

    /// Unterminated string literal
    #[error("Unterminated string starting at position {pos}")]
    UnterminatedString { pos: usize },

    /// Expected a specific token
    #[error("Expected {expected}, got {got} at position {pos}")]
    ExpectedToken {
        expected: String,
        got: String,
        pos: usize,
    },

    /// Schema mismatch in table row
    #[error("Row {row} has {got} values, expected {expected}")]
    SchemaMismatch {
        expected: usize,
        got: usize,
        row: usize,
    },

    /// Invalid length prefix
    #[error("Invalid length prefix: expected {expected} items, got {got}")]
    LengthMismatch { expected: usize, got: usize },

    /// Invalid number format
    #[error("Invalid number format: {value}")]
    InvalidNumber { value: String },

    /// Generic parse error
    #[error("Parse error: {message}")]
    ParseError { message: String },
}
