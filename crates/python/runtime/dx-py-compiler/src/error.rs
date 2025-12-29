//! Compiler error types

use std::path::PathBuf;

/// Compilation error
#[derive(Debug, thiserror::Error)]
pub enum CompileError {
    /// Syntax error in source
    #[error("SyntaxError: {message} at {file}:{line}:{column}")]
    SyntaxError {
        message: String,
        file: PathBuf,
        line: u32,
        column: u32,
        source_line: String,
    },

    /// Name resolution error
    #[error("NameError: {message} at {file}:{line}")]
    NameError {
        message: String,
        name: String,
        file: PathBuf,
        line: u32,
    },

    /// Invalid bytecode generation
    #[error("CodeGenError: {message}")]
    CodeGenError { message: String },

    /// Symbol table error
    #[error("SymbolError: {0}")]
    SymbolError(#[from] crate::symbol_table::SymbolError),

    /// Parse error
    #[error("ParseError: {0}")]
    ParseError(#[from] dx_py_parser::ParseError),

    /// IO error
    #[error("IOError: {0}")]
    IoError(#[from] std::io::Error),
}

impl CompileError {
    /// Create a syntax error
    pub fn syntax_error(
        message: impl Into<String>,
        file: impl Into<PathBuf>,
        line: u32,
        column: u32,
        source_line: impl Into<String>,
    ) -> Self {
        Self::SyntaxError {
            message: message.into(),
            file: file.into(),
            line,
            column,
            source_line: source_line.into(),
        }
    }

    /// Create a name error
    pub fn name_error(
        message: impl Into<String>,
        name: impl Into<String>,
        file: impl Into<PathBuf>,
        line: u32,
    ) -> Self {
        Self::NameError {
            message: message.into(),
            name: name.into(),
            file: file.into(),
            line,
        }
    }

    /// Create a code generation error
    pub fn codegen_error(message: impl Into<String>) -> Self {
        Self::CodeGenError {
            message: message.into(),
        }
    }

    /// Format the error for display
    pub fn format(&self) -> String {
        match self {
            CompileError::SyntaxError {
                message,
                file,
                line,
                column,
                source_line,
            } => {
                let pointer = " ".repeat(*column as usize) + "^";
                format!(
                    "  File \"{}\", line {}\n    {}\n    {}\nSyntaxError: {}",
                    file.display(),
                    line,
                    source_line,
                    pointer,
                    message
                )
            }
            CompileError::NameError {
                message,
                name,
                file,
                line,
            } => {
                format!(
                    "  File \"{}\", line {}\nNameError: {} (name '{}')",
                    file.display(),
                    line,
                    message,
                    name
                )
            }
            CompileError::CodeGenError { message } => {
                format!("CodeGenError: {}", message)
            }
            CompileError::SymbolError(e) => format!("SymbolError: {}", e),
            CompileError::ParseError(e) => format!("ParseError: {}", e),
            CompileError::IoError(e) => format!("IOError: {}", e),
        }
    }

    /// Get the line number if available
    pub fn line(&self) -> Option<u32> {
        match self {
            CompileError::SyntaxError { line, .. } => Some(*line),
            CompileError::NameError { line, .. } => Some(*line),
            _ => None,
        }
    }
}

/// Result type for compilation operations
pub type CompileResult<T> = Result<T, CompileError>;
