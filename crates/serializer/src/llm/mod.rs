//! LLM and Human format serialization module
//!
//! This module provides support for multiple interconvertible formats:
//!
//! ## dx Format (Token-Efficient LLM Format)
//!
//! The world's most token-efficient serialization format for LLMs:
//! - **SPACE** separates items
//! - **EQUALS** binds key to value tightly: `key=value` (no spaces!)
//! - **QUOTES** only for strings with spaces
//! - **NO** commas, NO colons, NO indentation
//!
//! ## Human Format (Clean TOML-like)
//!
//! Clean, hand-editable format:
//! - `=` for single scalar values
//! - `:` + `-` lines for arrays
//! - `#` for comments
//! - Nested sections like `[stack.js]`
//!
//! ## Machine Format
//!
//! Binary format for runtime (0.70ns field access).
//!
//! The architecture follows a "hub and spoke" model where all formats convert through
//! a common internal representation (`DxDocument`), ensuring consistent round-trip behavior.

pub mod abbrev;
pub mod cache_generator;
pub mod convert;
pub mod dx_format;
pub mod dx_format_v2;
pub mod human_formatter;
pub mod human_parser;
pub mod human_v3_parser;
pub mod parser;
pub mod pretty_printer;
pub mod section_names;
pub mod serializer;
pub mod serializer_output;
pub mod table_wrapper;
pub mod tokens;
pub mod types;

#[cfg(test)]
mod abbrev_props;
#[cfg(test)]
mod convert_props;
#[cfg(test)]
mod human_props;
#[cfg(test)]
mod human_v3_props;
#[cfg(test)]
mod llm_props;
#[cfg(test)]
mod token_efficiency_props;

// Re-export main types
pub use abbrev::AbbrevDict;
pub use cache_generator::{CacheConfig, CacheError, CacheGenerator, CachePaths, CacheResult};
pub use convert::{
    document_to_human, document_to_llm, document_to_machine, human_to_document, human_to_llm,
    human_to_machine, is_llm_format, llm_to_document, llm_to_human, machine_to_document,
    machine_to_human, machine_to_llm, ConvertError, MachineFormat,
};
pub use human_formatter::{HumanFormatConfig, HumanFormatter};
pub use human_parser::{HumanParseError, HumanParser};
pub use human_v3_parser::{HumanV3ParseError, HumanV3Parser, SectionHeader};
pub use parser::{LlmParser, ParseError};
pub use pretty_printer::{PrettyPrintError, PrettyPrinter, PrettyPrinterConfig};
pub use section_names::SectionNameDict;
pub use serializer::LlmSerializer;
pub use serializer_output::{
    ManifestEntry, SerializerManifest, SerializerOutput, SerializerOutputConfig,
    SerializerOutputError, SerializerPaths, SerializerResult,
};
pub use table_wrapper::{TableWrapper, TableWrapperConfig};
pub use tokens::{ModelType, TokenCounter, TokenInfo};
pub use types::{DxDocument, DxLlmValue, DxSection};

// Re-export new dx format types
pub use dx_format::{
    DxError as DxFormatError, DxValue as DxFormatValue, FieldDef, Lexer as DxFormatLexer,
    Parser as DxFormatParser, Serializer as DxFormatSerializer, Token as DxFormatToken,
};

// Re-export dx format V2 types (LLM-optimized with commas and length prefixes)
pub use dx_format_v2::{
    DxV2Error, DxV2Value, FieldDefV2, LexerV2, ParserV2, SerializerV2, TokenV2,
    parse_v2, parse_object_v2, serialize_v2, serialize_object_v2, serialize_statements_v2, serialize_table_v2,
};
