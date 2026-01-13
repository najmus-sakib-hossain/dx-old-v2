//! Legacy DX Formats
//!
//! This module contains legacy serialization formats that are maintained for
//! backward compatibility but are not recommended for new projects.
//!
//! ## Recommended Formats
//!
//! For new projects, use the primary formats:
//! - **DX LLM Format** (`llm` module) - Token-efficient text format for humans & LLMs
//! - **DX Machine Format** (`zero` module) - Zero-copy binary format for runtime
//!
//! ## Legacy Formats
//!
//! These formats are available behind the `legacy` feature flag:
//! - **DX-Ultra** - Token-optimized format using Unicode characters
//! - **DX-Hyper** - Keyboard-only format with compression options
//! - **DX-Apex** - Binary format with aggressive compression (encoder only)
//!
//! ## Usage
//!
//! Enable the `legacy` feature in your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! dx-serializer = { version = "0.1", features = ["legacy"] }
//! ```
//!
//! Then import the legacy formats:
//!
//! ```rust,ignore
//! use serializer::legacy::{encode_ultra, decode_ultra};
//! use serializer::legacy::{encode_hyper, decode_hyper};
//! use serializer::legacy::{encode_apex, apex_to_text};
//! ```
//!
//! ## Migration Guide
//!
//! To migrate from legacy formats to the recommended formats:
//!
//! 1. **DX-Ultra → DX LLM Format**: Use `document_to_llm()` and `llm_to_document()`
//! 2. **DX-Hyper → DX LLM Format**: Use `document_to_llm()` with `HumanFormatConfig`
//! 3. **DX-Apex → DX Machine Format**: Use `zero::DxZeroBuilder` for binary encoding

pub mod dx_apex;
pub mod dx_hyper;
pub mod dx_ultra;

pub use dx_apex::{apex_text_equivalent, apex_to_text, encode_apex, DxApexEncoder};
pub use dx_hyper::{decode_hyper, encode_hyper, DxHyperDecoder, DxHyperEncoder};
pub use dx_ultra::{decode_ultra, encode_ultra, DxUltraDecoder, DxUltraEncoder};
