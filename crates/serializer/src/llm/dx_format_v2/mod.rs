//! dx-serializer LLM Format V2
//!
//! Enhanced token-efficient serialization format for LLMs with:
//! - **COMMA** separates items (instead of space)
//! - **LENGTH PREFIX** with colon: `friends:3=sumon,saif,arko`
//! - **NO camelCase** - plain text since commas handle separation
//! - **QUOTES** only for strings with commas: `"Hello, World"`
//!
//! ## Format Examples
//!
//! ### Objects
//! ```text
//! config[host=localhost,port=8080,debug=true]
//! ```
//!
//! ### Arrays with Length Prefix
//! ```text
//! friends:3=sumon,saif,arko
//! ```
//!
//! ### Tabular Arrays
//! ```text
//! metrics(date,views,clicks)[
//! 2025-01-01,5200,180
//! 2025-01-02,6100,220]
//! ```
//!
//! ### Nested Objects
//! ```text
//! logs(timestamp,level,error(message,retryable))[
//! "2025-01-15T10:24:12Z",error,("Database timeout",true)]
//! ```

#![allow(clippy::unwrap_used)]

pub mod ast;
pub mod error;
pub mod lexer;
pub mod parser;
pub mod serializer;

#[cfg(test)]
mod tests;

pub use ast::{DxV2Value, FieldDefV2};
pub use error::DxV2Error;
pub use lexer::{LexerV2, TokenV2};
pub use parser::{parse_v2, parse_object_v2, ParserV2};
pub use serializer::{
    serialize_v2, serialize_object_v2, serialize_statements_v2, serialize_table_v2, SerializerV2,
};
