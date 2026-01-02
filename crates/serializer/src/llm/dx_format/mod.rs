//! dx-serializer LLM Format
//!
//! The world's most token-efficient serialization format for LLMs.
//!
//! ## Core Principles
//!
//! - **SPACE** separates items
//! - **EQUALS** binds key to value tightly: `key=value` (no spaces!)
//! - **QUOTES** only for strings with spaces: `"Hello World"`
//! - **NO** commas, NO colons, NO indentation
//!
//! ## Format Examples
//!
//! ### Objects
//! ```text
//! config[host=localhost port=8080 debug=true]
//! ```
//!
//! ### Tabular Arrays
//! ```text
//! metrics(date views clicks)[
//! 2025-01-01 5200 180
//! 2025-01-02 6100 220]
//! ```
//!
//! ### Nested Objects
//! ```text
//! logs(timestamp level error(message retryable))[
//! "2025-01-15T10:24:12Z" error ("Database timeout" true)]
//! ```

// Allow unwrap in this module where safety is ensured by prior checks
#![allow(clippy::unwrap_used)]

pub mod ast;
pub mod error;
pub mod lexer;
pub mod parser;
pub mod serializer;

#[cfg(test)]
mod tests;

pub use ast::{DxValue, FieldDef};
pub use error::DxError;
pub use lexer::{Lexer, Token};
pub use parser::{parse, parse_object, Parser};
pub use serializer::{
    serialize, serialize_object, serialize_statements, serialize_table, Serializer,
};
