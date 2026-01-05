//! # DX Markdown (DXM)
//!
//! Next-generation documentation format optimized for AI, machines, and humans.
//!
//! DXM achieves 73% token reduction compared to standard Markdown while providing
//! sub-nanosecond field access through its binary format.
//!
//! ## Three Formats
//!
//! - **LLM Format**: Token-optimized text for AI consumption
//! - **Human Format**: Beautiful, readable format for editors
//! - **Machine Format**: Zero-copy binary for runtime performance
//!
//! ## Example
//!
//! ```rust,ignore
//! use dx_markdown::{DxmParser, LlmSerializer};
//!
//! let input = "1|Hello World\nThis is a paragraph.";
//! let doc = DxmParser::parse(input)?;
//! let output = LlmSerializer::default().serialize(&doc);
//! ```

// Core modules
pub mod analysis;
pub mod auto_formatter;
pub mod benchmark;
pub mod binary;
pub mod compiler;
pub mod convert;
pub mod dictionary;
pub mod error;
pub mod filler;
pub mod format_detector;
pub mod human_formatter;
pub mod human_parser;
pub mod markdown;
pub mod minify;
pub mod parser;
pub mod refs;
pub mod security;
pub mod serializer;
pub mod simd;
pub mod table;
pub mod table_renderer;
pub mod token;
pub mod tokenizer;
pub mod types;

// Git integration (Holographic Git)
pub mod git;

// WASM bindings
pub mod wasm;

// Re-export git repo processing
pub use git::{bundle_directory, process_directory, BundleResult, FileResult, RepoCompileResult};

#[cfg(test)]
mod round_trip_tests;

// Re-export main types for convenience
pub use analysis::{analyze, get_dictionary_candidates};
pub use auto_formatter::{AutoFormatter, FormatError};
pub use binary::{BinaryBuilder, BinaryReader};
pub use compiler::{strip_badges, strip_images, strip_urls, DxMarkdown};
pub use convert::{
    auto_parse, detect_format, doc_to_human, doc_to_llm, doc_to_machine, human_to_llm,
    human_to_machine, llm_to_human, llm_to_machine, machine_to_human, machine_to_llm, FormatType,
};
pub use dictionary::Dictionary;
pub use error::*;
pub use format_detector::{DxmFormat, FormatDetector, DXMB_MAGIC};
pub use human_formatter::{FormatterConfig, HumanFormatter};
pub use human_parser::HumanParser;
pub use markdown::{to_markdown, MarkdownParser};
pub use parser::DxmParser;
pub use refs::*;
pub use serializer::LlmSerializer;
#[allow(deprecated)]
pub use serializer::HumanSerializer;  // Deprecated: use HumanFormatter instead
pub use table::{table_to_csv, table_to_tsv, table_to_tsv_raw, parse_markdown_table};
pub use minify::minify_code;
pub use filler::{strip_filler, starts_with_filler, contains_filler};
pub use table_renderer::{box_chars, Alignment, TableRenderer, TableRendererConfig};
pub use benchmark::{
    BenchmarkRunner, BenchmarkReporter, BenchmarkSuiteResult, BenchmarkTokenizer,
    FileBenchmarkResult, FileCategory, TokenizerResult, TokenizerSummary, CategorySummary,
};
pub use token::{compare_efficiency, TokenCounter, TokenDistribution, TokenEfficiency};
pub use tokenizer::{LazyTokenizer, Tokenizer};
pub use types::*;
