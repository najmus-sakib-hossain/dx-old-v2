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
// Removed blanket suppressions: dead_code, unused_variables, unused_assignments, missing_docs
// These are now handled at the item level where justified
#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::similar_names)]
#![allow(clippy::doc_markdown)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::map_unwrap_or)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::if_not_else)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::unused_self)]
#![allow(clippy::unnecessary_wraps)]
#![allow(clippy::unused_async)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::match_same_arms)]
#![allow(clippy::elidable_lifetime_names)]
#![allow(clippy::assigning_clones)]
#![allow(clippy::cast_lossless)]
#![allow(clippy::trim_split_whitespace)]
#![allow(clippy::double_ended_iterator_last)]
#![allow(clippy::return_self_not_must_use)]
#![allow(clippy::needless_pass_by_value)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::should_implement_trait)]
#![allow(clippy::wrong_self_convention)]
#![allow(clippy::no_effect_underscore_binding)]
#![allow(clippy::bool_to_int_with_if)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::manual_range_contains)]
#![allow(clippy::format_collect)]
#![allow(clippy::format_push_string)]
#![allow(clippy::single_char_pattern)]
#![allow(clippy::many_single_char_names)]
#![allow(clippy::redundant_else)]
#![allow(clippy::unnested_or_patterns)]
#![allow(clippy::default_trait_access)]
#![allow(clippy::case_sensitive_file_extension_comparisons)]
#![allow(clippy::unreadable_literal)]
#![allow(clippy::manual_strip)]
#![allow(clippy::flat_map_option)]
#![allow(clippy::trivially_copy_pass_by_ref)]
#![allow(clippy::items_after_statements)]
#![allow(clippy::float_cmp)]
#![allow(clippy::match_wildcard_for_single_variants)]
#![allow(clippy::struct_excessive_bools)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::large_stack_arrays)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::option_option)]
#![allow(clippy::ref_option)]
#![allow(clippy::struct_field_names)]
#![allow(clippy::manual_clamp)]
#![allow(clippy::missing_fields_in_debug)]
#![allow(clippy::iter_filter_is_ok)]
#![allow(clippy::inherent_to_string_shadow_display)]
#![allow(clippy::map_flatten)]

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

/// User agent for API requests - using browser-like UA to avoid blocks
pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
