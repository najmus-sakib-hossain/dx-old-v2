//! Binary-first CSS engine with zero-copy parsing and DX Serializer output
//!
//! This crate is part of the DX ecosystem.

use std::path::PathBuf;

// Export all modules
pub mod binary;
pub mod cache;
pub mod config;
pub mod core;
pub mod datasource;
pub mod generator;
pub mod grouping;
pub mod header;
pub mod parser;
pub mod platform;
pub mod serializer;
pub mod similarity;
pub mod telemetry;
pub mod watcher;

/// Re-export commonly used items
pub mod prelude {
    pub use crate::binary::*;
    pub use crate::serializer::*;
}

/// Compile CSS from input to output (placeholder implementation)
pub fn compile(_input: PathBuf, _output: PathBuf) -> Result<(), String> {
    // TODO: Implement CSS compilation
    Err("CSS compilation not yet implemented".to_string())
}
