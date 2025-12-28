//! Test discovery engine using tree-sitter for zero-import scanning
//!
//! This crate provides Rust-based AST scanning of Python files to discover
//! test functions without importing them, achieving 100x faster discovery.

mod parser;
mod scanner;
mod index;
mod parametrize;
mod plugin;
mod asyncio_support;
mod coverage;

pub use parser::PythonParser;
pub use scanner::{TestScanner, DiscoveredTest};
pub use index::{TestIndex, TestIndexBuilder};
pub use parametrize::{ParametrizeExpander, ParameterSet, ExpandedTest};
pub use plugin::{PluginManager, ConftestFile, HookType, HookImplementation, KnownPlugin};
pub use asyncio_support::{AsyncTestDetector, AsyncioConfig, AsyncioMode, EventLoopScope};
pub use coverage::{CoverageConfig, CoverageArgs, CoverageData, FileCoverage, CoverageReportFormat};

#[cfg(test)]
mod tests;
