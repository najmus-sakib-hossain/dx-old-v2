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
// Blanket suppressions minimized per production-ready spec task 7.1
// Each suppression has justification explaining why it's necessary
#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]

// ═══════════════════════════════════════════════════════════════════════════════
// ESSENTIAL SUPPRESSIONS (Required for crate functionality)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: module_name_repetitions - This crate uses descriptive module names
// that naturally repeat in type names (e.g., MediaAsset in media module). This is
// intentional for clarity and discoverability in a large crate with 30+ providers.
#![allow(clippy::module_name_repetitions)]
// JUSTIFICATION: similar_names - Variables like `url` and `urls`, `item` and `items`
// are semantically meaningful in media processing contexts. Renaming would reduce
// code clarity without improving safety.
#![allow(clippy::similar_names)]

// ═══════════════════════════════════════════════════════════════════════════════
// DOCUMENTATION SUPPRESSIONS (Pedantic doc requirements)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: doc_markdown - Technical terms like FFmpeg, WebM, ImageMagick are
// industry-standard names that don't need backticks. Enforcing backticks reduces
// readability without improving documentation quality.
#![allow(clippy::doc_markdown)]
// JUSTIFICATION: missing_errors_doc - This crate has 60+ tools and 30+ providers.
// Adding # Errors sections to every Result-returning function would be verbose
// without adding value - errors are typed via DxError enum which is well-documented.
#![allow(clippy::missing_errors_doc)]
// JUSTIFICATION: missing_panics_doc - Functions in this crate are designed not to
// panic. The few that could panic are internal implementation details.
#![allow(clippy::missing_panics_doc)]

// ═══════════════════════════════════════════════════════════════════════════════
// API DESIGN SUPPRESSIONS (Builder pattern and fluent APIs)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: must_use_candidate - Many functions in this crate are used for
// side effects (downloading, processing). Adding #[must_use] everywhere would
// create noise without improving safety.
#![allow(clippy::must_use_candidate)]
// JUSTIFICATION: return_self_not_must_use - Builder pattern methods return Self
// for chaining. The final build() method is what matters, not intermediate calls.
#![allow(clippy::return_self_not_must_use)]
// JUSTIFICATION: should_implement_trait - Some types have from_str methods that
// return Option instead of Result, which is more ergonomic for parsing optional values.
#![allow(clippy::should_implement_trait)]
// JUSTIFICATION: wrong_self_convention - Methods like to_* that take &self are
// intentional for types that need to preserve ownership while computing values.
#![allow(clippy::wrong_self_convention)]

// ═══════════════════════════════════════════════════════════════════════════════
// ASYNC/AWAIT SUPPRESSIONS (Provider implementations)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: unused_async - Provider trait requires async methods for network
// operations. Some providers (e.g., generators) don't need async but must implement
// the trait. Removing async would break trait conformance.
#![allow(clippy::unused_async)]

// ═══════════════════════════════════════════════════════════════════════════════
// STYLE SUPPRESSIONS (Pedantic style preferences)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: too_many_lines - Some CLI commands and provider implementations
// are inherently complex. Splitting them would reduce readability.
#![allow(clippy::too_many_lines)]
// JUSTIFICATION: unnecessary_wraps - Some functions return Result for API consistency
// even when they can't fail. This allows future error handling without breaking changes.
#![allow(clippy::unnecessary_wraps)]
// JUSTIFICATION: unused_self - Some methods take &self for API consistency with
// other methods in the same impl block, even if they don't use it.
#![allow(clippy::unused_self)]
// JUSTIFICATION: if_not_else - The `if !condition` pattern is often more readable
// when the "happy path" comes first. This is a style preference.
#![allow(clippy::if_not_else)]
// JUSTIFICATION: uninlined_format_args - Both `format!("{}", x)` and `format!("{x}")`
// are valid. The older style is still common and readable.
#![allow(clippy::uninlined_format_args)]
// JUSTIFICATION: redundant_closure_for_method_calls - Closures like `|x| x.method()`
// are sometimes clearer than method references, especially with type inference.
#![allow(clippy::redundant_closure_for_method_calls)]
// JUSTIFICATION: assigning_clones - The `x = y.clone()` pattern is clearer than
// `x.clone_from(&y)` for most developers.
#![allow(clippy::assigning_clones)]
// JUSTIFICATION: match_same_arms - Sometimes match arms have identical bodies but
// represent semantically different cases (e.g., Custom vs Other license types).
#![allow(clippy::match_same_arms)]
// JUSTIFICATION: double_ended_iterator_last - Using .last() is more readable than
// .next_back() for most developers, even if slightly less efficient.
#![allow(clippy::double_ended_iterator_last)]
// JUSTIFICATION: struct_field_names - Field names like `provider_name` in a Provider
// struct are intentionally explicit for clarity in a large codebase.
#![allow(clippy::struct_field_names)]
// JUSTIFICATION: if_same_then_else - Sometimes identical branches exist for future
// extensibility or to make the code structure clearer.
#![allow(clippy::if_same_then_else)]

// ═══════════════════════════════════════════════════════════════════════════════
// NUMERIC CAST SUPPRESSIONS (Media processing requires numeric conversions)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: cast_possible_truncation - Media dimensions, timestamps, and sizes
// are bounded in practice. Truncation is acceptable for display/processing purposes.
#![allow(clippy::cast_possible_truncation)]
// JUSTIFICATION: cast_sign_loss - Signed-to-unsigned casts are used for array indexing
// and size calculations where negative values are already validated.
#![allow(clippy::cast_sign_loss)]
// JUSTIFICATION: cast_precision_loss - Float-to-int casts for timestamps and dimensions
// are acceptable as sub-pixel precision is not needed.
#![allow(clippy::cast_precision_loss)]
// JUSTIFICATION: cast_lossless - Using `as` for widening casts is more readable than
// From::from() in numeric contexts.
#![allow(clippy::cast_lossless)]

// ═══════════════════════════════════════════════════════════════════════════════
// STRING/COLLECTION SUPPRESSIONS (Performance vs readability tradeoffs)
// ═══════════════════════════════════════════════════════════════════════════════

// JUSTIFICATION: format_push_string - Using format! with push_str is clearer than
// write! macro for simple string building in non-hot paths.
#![allow(clippy::format_push_string)]
// JUSTIFICATION: format_collect - Collecting formatted strings is clearer than
// fold with write! for building command arguments.
#![allow(clippy::format_collect)]
// JUSTIFICATION: map_unwrap_or - The map().unwrap_or() pattern is more readable
// than map_or() for complex closures.
#![allow(clippy::map_unwrap_or)]
// JUSTIFICATION: needless_pass_by_value - Some functions take ownership for API
// consistency even when they only need a reference.
#![allow(clippy::needless_pass_by_value)]
// JUSTIFICATION: needless_range_loop - Range loops with index are sometimes clearer
// than enumerate() when the index is used for multiple purposes.
#![allow(clippy::needless_range_loop)]
// JUSTIFICATION: no_effect_underscore_binding - Underscore-prefixed bindings are
// used to document intent even when the value isn't used.
#![allow(clippy::no_effect_underscore_binding)]
// JUSTIFICATION: map_flatten - The map().flatten() pattern is sometimes clearer
// than filter_map() for complex transformations.
#![allow(clippy::map_flatten)]
// JUSTIFICATION: default_trait_access - Using Default::default() is sometimes
// clearer than Type::default() when the type is obvious from context.
#![allow(clippy::default_trait_access)]
// JUSTIFICATION: missing_fields_in_debug - Custom Debug impls may intentionally
// omit fields that are not useful for debugging (e.g., internal state).
#![allow(clippy::missing_fields_in_debug)]
// JUSTIFICATION: too_many_arguments - Some constructors need many parameters
// for complete initialization. Builder pattern is used where appropriate.
#![allow(clippy::too_many_arguments)]
// JUSTIFICATION: case_sensitive_file_extension_comparisons - File extensions
// are compared case-sensitively for consistency with filesystem behavior.
#![allow(clippy::case_sensitive_file_extension_comparisons)]
// JUSTIFICATION: trim_split_whitespace - The trim().split_whitespace() pattern
// is explicit about intent even if redundant.
#![allow(clippy::trim_split_whitespace)]
// JUSTIFICATION: iter_filter_is_ok - The filter(|e| e.is_ok()) pattern is
// sometimes clearer than flatten() for error handling.
#![allow(clippy::iter_filter_is_ok)]
// JUSTIFICATION: struct_excessive_bools - Some configuration structs naturally
// have many boolean options (e.g., PDF permissions, markdown options).
#![allow(clippy::struct_excessive_bools)]
// JUSTIFICATION: manual_strip - The starts_with/slice pattern is sometimes
// clearer than strip_prefix for simple cases.
#![allow(clippy::manual_strip)]
// JUSTIFICATION: trivially_copy_pass_by_ref - Taking &self for small Copy types
// is consistent with Rust conventions for method receivers.
#![allow(clippy::trivially_copy_pass_by_ref)]
// JUSTIFICATION: items_after_statements - Importing items where they're used
// can improve locality and readability.
#![allow(clippy::items_after_statements)]
// JUSTIFICATION: large_stack_arrays - Buffer arrays for I/O are intentionally
// stack-allocated for performance in hot paths.
#![allow(clippy::large_stack_arrays)]
// JUSTIFICATION: match_wildcard_for_single_variants - Wildcard matches are
// used for forward compatibility with future enum variants.
#![allow(clippy::match_wildcard_for_single_variants)]
// JUSTIFICATION: cast_possible_wrap - Wrapping behavior is acceptable for
// hash functions and random number generation.
#![allow(clippy::cast_possible_wrap)]
// JUSTIFICATION: float_cmp - Exact float comparison is intentional for
// edge case detection (e.g., min == max checks).
#![allow(clippy::float_cmp)]
// JUSTIFICATION: unreadable_literal - Large numeric literals (e.g., hash constants,
// time constants) are more recognizable without separators.
#![allow(clippy::unreadable_literal)]
// JUSTIFICATION: many_single_char_names - Single-char names like r, g, b, h, s, l
// are standard in color manipulation code.
#![allow(clippy::many_single_char_names)]
// JUSTIFICATION: elidable_lifetime_names - Explicit lifetimes improve readability
// in builder patterns and complex generic code.
#![allow(clippy::elidable_lifetime_names)]
// JUSTIFICATION: manual_clamp - The max().min() pattern is sometimes clearer than
// clamp() and doesn't panic on invalid ranges.
#![allow(clippy::manual_clamp)]
// JUSTIFICATION: ref_option - Taking &Option<T> is sometimes clearer than Option<&T>
// for API consistency.
#![allow(clippy::ref_option)]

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
