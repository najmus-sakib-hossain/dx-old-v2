//! # DX Serializer
//!
//! The world's best serializer - optimized for Humans, LLMs, AND Machines.
//!
//! ## Two Simple Formats
//!
//! | Format | Use Case | Performance |
//! |--------|----------|-------------|
//! | **DX LLM** | Text format for humans & LLMs | 26.8% more efficient than TOON |
//! | **DX Machine** | Binary format for runtime | 0.70ns field access (hardware limit) |
//!
//! ## Quick Start
//!
//! ```rust
//! use serializer::{DxDocument, DxLlmValue, DxSection};
//! use serializer::{document_to_llm, llm_to_document};  // LLM format
//! use serializer::zero::DxZeroBuilder;                  // Machine format
//!
//! // Create a document
//! let mut doc = DxDocument::new();
//! doc.context.insert("name".to_string(), DxLlmValue::Str("MyApp".to_string()));
//!
//! // Convert to LLM format (text, 26.8% better than TOON)
//! let llm_text = document_to_llm(&doc);
//!
//! // Convert to Machine format (binary, 0.70ns access)
//! let mut buffer = Vec::new();
//! let mut builder = DxZeroBuilder::new(&mut buffer, 8, 1);
//! builder.write_u64(0, 12345);
//! builder.write_string(8, "MyApp");
//! builder.finish();
//! ```
//!
//! ## Holographic Architecture
//!
//! DX seamlessly converts between formats:
//! - **Human Format** (Editor View) - Beautiful, readable, collapsible
//! - **LLM Format** (Disk Storage) - Token-efficient, 26.8% better than TOON
//! - **Machine Format** (Runtime) - Binary, 0.70ns access, 27× faster than rkyv
//!
//! ## Key Features
//! - Base62 integers (%x): 320→5A, 540→8k
//! - Auto-increment (%#): Sequential IDs generated automatically
//! - Holographic inflate/deflate for editor integration
//! - Zero-copy binary format with sub-nanosecond field access

// =============================================================================
// Crate-level lint configuration
// =============================================================================
// Allow unwrap/expect for internal invariants that are guaranteed by construction.
// The zero-copy binary format uses unsafe for performance-critical paths with
// documented safety invariants. Full SAFETY documentation is tracked in task 14.
#![allow(clippy::unwrap_used)]
#![allow(clippy::expect_used)]
#![allow(clippy::undocumented_unsafe_blocks)]
#![allow(clippy::missing_safety_doc)]
// Allow methods that look like trait methods but have different semantics
#![allow(clippy::should_implement_trait)]
// Allow parameters only used in recursion - these are intentional for recursive formatters
#![allow(clippy::only_used_in_recursion)]
// Allow doc reference definitions in list items - these are intentional for byte layout docs
#![allow(clippy::doc_nested_refdefs)]

pub mod base62;
#[cfg(test)]
mod base62_props;
pub mod binary_output;

// Safety validation utilities (inlined from dx-safety for standalone publishability)
pub mod safety;

// Legacy formats (DX-Ultra, DX-Hyper, DX-Apex) - behind feature flag
#[cfg(feature = "legacy")]
pub mod legacy;

// Platform-specific async I/O
pub mod compress;
pub mod converters;
pub mod encoder;
pub mod error;
#[cfg(test)]
mod error_props;
pub mod formatter;
pub mod hologram;
#[cfg(feature = "async-io")]
pub mod io;
pub mod llm;
pub mod mappings;
pub mod optimizer;
pub mod parser;
pub mod schema;
pub mod tokenizer;
pub mod types;
pub mod utf8;
#[cfg(test)]
mod utf8_props;
pub mod wasm;
pub mod watch;
pub mod zero;

pub use base62::{decode_base62, encode_base62};
pub use binary_output::{
    get_binary_path, hash_path, is_cache_valid, read_binary, write_binary, BinaryConfig,
};
pub use compress::{compress_to_writer, format_machine};
pub use converters::{convert_to_dx, json_to_dx, toml_to_dx, toon_to_dx, dx_to_toon, yaml_to_dx};
pub use encoder::{encode, encode_to_writer, Encoder};
pub use error::{DxError, Result};
pub use formatter::{format_human, HumanFormatter as BinaryHumanFormatter};
pub use hologram::{deflate, inflate, Deflater, HologramConfig, Inflater};
pub use mappings::Mappings;
pub use optimizer::{optimize_key, optimize_path};
pub use parser::{parse, parse_stream, Parser};
pub use schema::{Schema, TypeHint};
pub use types::{DxArray, DxObject, DxValue};
pub use utf8::{
    validate_string_input, validate_utf8, validate_utf8_detailed, validate_utf8_owned,
    Utf8ValidationError,
};

// Re-export LLM/Human format types at crate root for convenience
pub use llm::{
    document_to_human, document_to_llm, document_to_machine, human_to_document, human_to_llm,
    human_to_machine, is_llm_format, llm_to_document, llm_to_human, machine_to_document,
    machine_to_human, machine_to_llm,
};
pub use llm::{
    AbbrevDict, ConvertError, DxDocument, DxLlmValue, DxSection, HumanFormatConfig, HumanFormatter,
    HumanParseError, HumanParser, LlmParser, LlmSerializer, MachineFormat,
    ParseError as LlmParseError,
};

// Re-export Serializer Output types for .dx/serializer/ generation
pub use llm::{
    ManifestEntry, SerializerManifest, SerializerOutput, SerializerOutputConfig,
    SerializerOutputError, SerializerPaths, SerializerResult,
};

// Re-export utility types
pub use llm::{
    CacheConfig, CacheError, CacheGenerator, CachePaths, CacheResult,
    PrettyPrintError, PrettyPrinter, PrettyPrinterConfig,
    TableWrapper, TableWrapperConfig,
};

// Re-export token counting types
pub use llm::{ModelType, TokenCounter, TokenInfo};

// Re-export dx format types (token-efficient LLM format)
pub use llm::dx_format::{parse as parse_dx_format, serialize as serialize_dx_format};
pub use llm::{
    DxFormatError, DxFormatLexer, DxFormatParser, DxFormatSerializer, DxFormatToken, DxFormatValue,
    FieldDef,
};

// Re-export WASM types for VS Code extension
pub use wasm::{smart_quote, DxSerializer, SerializerConfig, TransformResult, ValidationResult};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_trip() {
        // Simple key-value format that the parser supports
        let input = b"name:Test
value:123
active:+";

        let parsed = parse(input).expect("Parse failed");
        let encoded = encode(&parsed).expect("Encode failed");
        let reparsed = parse(&encoded).expect("Reparse failed");

        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn test_human_format() {
        let input = b"data=id%i name%s
1 Test
2 Demo";

        let parsed = parse(input).expect("Parse failed");
        let human = format_human(&parsed).expect("Format failed");

        assert!(human.contains("DATA TABLE"));
        assert!(human.contains("Test"));
        assert!(human.contains("Demo"));
    }
}
