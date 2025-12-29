//! dx-crate-lint: Validation tool for DX ecosystem crate standards
//!
//! This crate provides validation and linting for Rust crates in the DX ecosystem,
//! ensuring consistent metadata, naming conventions, documentation, and structure.

pub mod fixer;
pub mod models;
pub mod report;
pub mod scanner;
pub mod validators;

pub use fixer::*;
pub use models::*;
pub use report::*;
pub use scanner::*;
pub use validators::*;
