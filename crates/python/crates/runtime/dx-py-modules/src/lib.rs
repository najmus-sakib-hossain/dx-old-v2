//! DX-Py Modules (DPM) - Binary Module Format and Import System
//!
//! This crate implements:
//! - Binary Module Format for pre-compiled Python modules with O(1) symbol lookup
//! - Python module import system with sys.path search, package imports, and relative imports

pub mod format;
pub mod export_table;
pub mod loader;
pub mod compiler;
pub mod importer;

pub use format::*;
pub use export_table::ExportTable;
pub use loader::DpmLoader;
pub use compiler::DpmCompiler;
pub use importer::{ImportSystem, ImportError, ModuleSpec, LoaderType, PyModule, ModuleValue};
