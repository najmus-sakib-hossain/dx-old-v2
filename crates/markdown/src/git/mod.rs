//! Git integration for DXM (Holographic Git).
//!
//! This module provides Git clean/smudge filters for seamless DXM workflows
//! where developers work with rich `.dxm` files locally while GitHub sees
//! standard `.md` files.
//!
//! ## Architecture
//!
//! - **Clean Filter**: Converts DXM → Markdown when staging files
//! - **Smudge Filter**: Converts Markdown → DXM on checkout
//! - **Format Detection**: Automatically detects input format
//! - **Repository Init**: Configures Git filters and attributes
//! - **Sync**: Regenerates shadow .md files from .dxm sources
//!
//! ## Usage
//!
//! ```bash
//! # Initialize DXM support in a repository
//! dx dxm init
//!
//! # Git will automatically use filters for .dxm files
//! git add README.dxm  # Clean filter converts to MD
//! git checkout        # Smudge filter converts back to DXM
//! ```

pub mod clean;
pub mod detect;
pub mod init;
pub mod repo;
pub mod smudge;
pub mod sync;

#[cfg(test)]
mod integration_tests;

// Re-export main types
pub use clean::{CleanFilter, FilterError};
pub use detect::{detect_format, DetectedFormat};
pub use init::{find_repo_root, InitError, InitResult, RepoInitializer};
pub use repo::{bundle_directory, process_directory, BundleResult, FileResult, RepoCompileResult};
pub use smudge::SmudgeFilter;
pub use sync::SyncManager;
