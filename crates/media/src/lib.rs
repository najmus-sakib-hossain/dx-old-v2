//! # DX Media
//!
//! **Universal Digital Asset Acquisition Engine**
//!
//! One command. Any media. From anywhere.
//!
//! DX Media provides a unified interface to search and download digital assets:
//! - **13 FREE providers** (no API keys) with 890M+ assets
//! - **6 PREMIUM providers** (optional API keys) with 113M+ additional assets
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use dx_media::{DxMedia, MediaType};
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let dx = DxMedia::new()?;
//!     
//!     // Search for images
//!     let results = dx.search("sunset")
//!         .media_type(MediaType::Image)
//!         .execute()
//!         .await?;
//!     println!("Found {} assets", results.total_count);
//!     
//!     // Download the first result
//!     if let Some(asset) = results.assets.first() {
//!         let path = dx.download(asset).await?;
//!         println!("Downloaded to: {:?}", path);
//!     }
//!     
//!     Ok(())
//! }
//! ```
//!
//! ## Features
//!
//! - **Universal Search**: One query syntax for all providers
//! - **Smart Downloads**: Async, parallel, with progress tracking
//! - **Rate Limiting**: Automatic throttling per provider
//! - **Dual Mode**: Use as CLI (`dx`) or Rust library
//! - **Graceful Degradation**: Premium providers work when keys are set, invisible otherwise
//! - **1B+ Assets**: Access to over 1 billion media assets

// Production-ready lint configuration
// Blanket suppressions removed per production-ready spec task 7.1
// Only essential suppressions kept with justification
#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
// JUSTIFICATION: module_name_repetitions - This crate uses descriptive module names
// that naturally repeat in type names (e.g., MediaAsset in media module). This is
// intentional for clarity and discoverability in a large crate with 30+ providers.
#![allow(clippy::module_name_repetitions)]
// JUSTIFICATION: similar_names - Variables like `url` and `urls`, `item` and `items`
// are semantically meaningful in media processing contexts. Renaming would reduce
// code clarity without improving safety.
#![allow(clippy::similar_names)]

// ═══════════════════════════════════════════════════════════════════════════════
// MODULE DECLARATIONS
// ═══════════════════════════════════════════════════════════════════════════════

pub mod binary;
pub mod config;
pub mod constants;
pub mod core;
pub mod deps;
pub mod engine;
pub mod error;
pub mod http;
pub mod providers;
pub mod scraping;
pub mod tools;
pub mod types;

// CLI module (not public - used by binary)
pub mod cli;

// ═══════════════════════════════════════════════════════════════════════════════
// PUBLIC RE-EXPORTS
// ═══════════════════════════════════════════════════════════════════════════════

pub use config::Config;
pub use engine::DxMedia;
pub use error::{DxError, Result};
pub use types::{
    HealthCheckResult, HealthReport, License, MediaAsset, MediaType, SearchMode, SearchQuery,
    SearchResult,
};

// Re-export engine components
pub use engine::{
    CircuitBreaker, CircuitState, Downloader, FileManager, ScrapeOptions, ScrapeResult, Scraper,
    SearchEngine,
};

// Re-export FREE providers (10 providers with 890M+ assets - NO API KEYS REQUIRED)
pub use providers::{
    ClevelandMuseumProvider,
    DplaProvider,
    EuropeanaProvider,
    LibraryOfCongressProvider,
    LoremPicsumProvider,
    MetMuseumProvider,
    NasaImagesProvider,
    // Tier 1: High-volume providers (700M+)
    OpenverseProvider,
    // Tier 3: 3D & Utility providers
    PolyHavenProvider,
    // Registry
    ProviderRegistry,
    // Tier 2: Museum providers
    RijksmuseumProvider,
    WikimediaCommonsProvider,
};

// Re-export PREMIUM providers (7 providers with 113M+ assets - OPTIONAL API KEYS)
// These gracefully degrade when API keys are not configured
pub use providers::{
    FreesoundProvider,   // 600K+ sound effects
    GiphyProvider,       // Millions of GIFs
    PexelsProvider,      // 3.5M+ photos & videos
    PixabayProvider,     // 4.2M+ images, videos, music
    SmithsonianProvider, // 4.5M+ CC0 images
    UnsplashProvider,    // 5M+ high-quality photos
};

// Re-export tools module for media processing
pub use tools::{
    ArchiveTools, AudioTools, DocumentTools, ImageTools, ToolOutput, UtilityTools, VideoTools,
};

// Re-export core infrastructure (Binary Dawn architecture)
pub use core::{
    ConversionCache, CoreConfig, CoreError, CoreResult, MediaBuffer, MediaPipeline, PipelineStage,
    ProgressTracker,
};

// Re-export binary format utilities
pub use binary::{BinaryCache, BinaryCacheConfig, BinaryFormat, FormatDetector};

// Re-export HTTP security utilities
pub use http::{sanitize_filename, validate_url, verify_content_type};

// Re-export dependency checking utilities
pub use deps::{
    check_all_dependencies, check_dependency, check_tool_dependency, find_dependency_for_tool,
    DependencyCheckResult, DependencyInfo, DependencyReport, DEPENDENCIES,
};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// User agent for API requests - honest identification for responsible API usage
pub const USER_AGENT: &str = concat!(
    "dx-media/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/paiml/dx)"
);
