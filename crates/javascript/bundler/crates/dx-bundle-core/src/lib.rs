//! DX Bundle Core - High-performance JavaScript bundler infrastructure
//!
//! This crate provides the foundation for 3x faster bundling than Bun through:
//!
//! - **Arena allocator**: Zero-allocation transforms using thread-local arenas
//! - **Binary representations**: Core types optimized for memory efficiency
//! - **Parallel processing**: Thread-local arenas for lock-free parallel bundling
//! - **Watch mode**: File system watching with debouncing for development
//! - **Module resolution**: AST-based import/export parsing and Node.js resolution
//!
//! # Architecture
//!
//! The bundler uses a multi-phase architecture:
//!
//! 1. **Scanning**: Fast regex-based import detection
//! 2. **Parsing**: Full AST parsing with OXC
//! 3. **Resolution**: Node.js-compatible module resolution
//! 4. **Transformation**: Arena-allocated AST transforms
//! 5. **Code generation**: Optimized output generation
//!
//! # Examples
//!
//! ```no_run
//! use dx_bundle_core::{BundleConfig, ModuleFormat, Target};
//!
//! let config = BundleConfig {
//!     entries: vec!["src/index.ts".into()],
//!     out_dir: "dist".into(),
//!     format: ModuleFormat::ESM,
//!     target: Target::ES2020,
//!     minify: true,
//!     ..Default::default()
//! };
//! ```
//!
//! # Watch Mode
//!
//! ```no_run
//! use dx_bundle_core::{FileWatcher, WatchConfig};
//!
//! let mut watcher = FileWatcher::new(WatchConfig::default()).unwrap();
//! watcher.watch(std::path::Path::new("src")).unwrap();
//!
//! // Wait for changes
//! let changed_files = watcher.wait_for_changes();
//! println!("Changed: {:?}", changed_files);
//! ```

#![allow(unsafe_code)]

pub mod arena;
pub mod types;
pub mod error;
pub mod config;
pub mod hash;
pub mod watch;
pub mod resolve;
pub mod tree_shake;
pub mod code_split;
pub mod css;

pub use arena::{BundleArena, ArenaOutput, with_arena};
pub use types::*;
pub use error::BundleError;
pub use config::{BundleConfig, ModuleFormat, Target};
pub use hash::ContentHash;
pub use watch::{FileWatcher, WatchConfig, WatchError, HmrServer, HmrUpdate};
pub use resolve::{
    parse_module, ModuleParseResult, ParsedImport, ParsedExport, ImportedName,
    ModuleResolver, ResolveConditions, PackageJson,
};
pub use tree_shake::{TreeShaker, TreeShakeStats, TreeShakenModule, ModuleInfo};
pub use code_split::{CodeSplitter, CodeSplitStats, ChunkInfo, DynamicImportInfo};
pub use css::{CssBundler, CssBundleOutput, CssImport, CssModuleExport, AssetReference};
