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
pub mod types;
pub mod error;
pub mod refs;
pub mod parser;
pub mod serializer;
pub mod human_parser;
pub mod binary;
pub mod markdown;
pub mod convert;
pub mod token;
pub mod simd;
pub mod table_renderer;
pub mod human_formatter;
pub mod format_detector;
pub mod auto_formatter;

// Git integration (Holographic Git)
pub mod git;

#[cfg(test)]
mod round_trip_tests;

// Re-export main types for convenience
pub use types::*;
pub use error::*;
pub use refs::*;
pub use parser::DxmParser;
pub use serializer::{LlmSerializer, HumanSerializer};
pub use human_parser::HumanParser;
pub use binary::{BinaryBuilder, BinaryReader};
pub use markdown::{MarkdownParser, to_markdown};
pub use convert::{
    llm_to_human, human_to_llm,
    llm_to_machine, machine_to_llm,
    human_to_machine, machine_to_human,
    doc_to_llm, doc_to_human, doc_to_machine,
    detect_format, auto_parse, FormatType,
};
pub use token::{TokenCounter, TokenEfficiency, TokenDistribution, compare_efficiency};
pub use table_renderer::{TableRenderer, TableRendererConfig, Alignment, box_chars};
pub use human_formatter::{HumanFormatter, FormatterConfig};
pub use format_detector::{FormatDetector, DxmFormat, DXMB_MAGIC};
pub use auto_formatter::{AutoFormatter, FormatError};
