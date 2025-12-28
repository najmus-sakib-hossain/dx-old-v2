//! DX Icon Library - Production-ready icon system using DX Serializer.
//!
//! This crate provides access to 200+ icon sets containing ~300,000 icons from the
//! Iconify collection and SVGL brand logos. Icons are stored in optimized DX formats
//! for fast runtime access.
//!
//! # Quick Start
//!
//! ```
//! use dx_icon::{icons, Icon};
//!
//! // Get the icon reader
//! let mut reader = icons();
//!
//! // Get a specific icon
//! if let Some(icon) = reader.get("mdi", "home") {
//!     // Generate SVG
//!     let svg = icon.to_svg(24);
//!     assert!(svg.contains("<svg"));
//!     
//!     // Generate React component
//!     let react = icon.to_react("HomeIcon", true);
//!     assert!(react.contains("HomeIcon"));
//! }
//!
//! // Search for icons within a specific set (faster)
//! let results = reader.search_in_set("mdi", "arrow");
//! assert!(results.iter().all(|icon| icon.id.to_lowercase().contains("arrow")));
//! ```
//!
//! # Features
//!
//! - **Fast Access**: O(1) icon lookup using hash-based indexing
//! - **Compact Storage**: DX Machine format provides ~5% size reduction over JSON
//! - **Framework Support**: Generate components for React, Vue, Svelte, Solid, Qwik, Astro
//! - **Comprehensive**: 225 icon sets with 297,030 icons + 912 SVGL brand icons

// Public modules
pub mod components;
pub mod dx_format;
pub mod error;
pub mod model;
pub mod reader;
pub mod svgl_reader;

// Internal/legacy modules (kept for backward compatibility)
pub mod converters;
pub mod generated;
pub mod readers;

// Property-based test modules
#[cfg(test)]
mod model_props;
#[cfg(test)]
mod dx_format_props;
#[cfg(test)]
mod reader_props;
#[cfg(test)]
mod components_props;

// ============================================================================
// Primary API - New DX Serializer-based types
// ============================================================================

/// Re-export error types
pub use error::{IconError, Result};

/// Re-export data model types
pub use model::{
    Author, Icon, IconRegistry, IconSet, IconSetInfo, 
    License, RegistryEntry, SvglIcon
};

/// Re-export primary readers
pub use reader::IconReader;
pub use svgl_reader::SvglReader as SvglIconReader;

// ============================================================================
// DX Format Conversion Functions (for advanced use)
// ============================================================================

/// Re-export DX format conversion functions for IconSet
pub use dx_format::{
    iconset_to_document, iconset_to_llm, iconset_to_machine,
    document_to_iconset, llm_to_iconset, machine_to_iconset,
};

/// Re-export DX format conversion functions for IconRegistry
pub use dx_format::{
    registry_to_document, registry_to_llm, registry_to_machine,
    document_to_registry, llm_to_registry, machine_to_registry,
};

// ============================================================================
// Legacy API (for backward compatibility)
// ============================================================================

/// Re-export legacy reader types
pub use readers::{IconSetsReader, SvglReader};

// ============================================================================
// Convenience Functions
// ============================================================================

/// Initialize and get access to the icon library.
///
/// This is the primary entry point for accessing icons. Returns an `IconReader`
/// that provides O(1) lookup for icons across all 225 icon sets.
///
/// # Example
///
/// ```
/// use dx_icon::icons;
///
/// let mut reader = icons();
/// 
/// // Get total counts
/// println!("Total sets: {}", reader.total_sets());
/// println!("Total icons: {}", reader.total_icons());
///
/// // Get a specific icon
/// if let Some(icon) = reader.get("heroicons", "home") {
///     println!("Found: {}", icon.id);
/// }
/// ```
pub fn icons() -> IconReader {
    IconReader::new()
}

/// Initialize and get access to SVGL brand icons.
///
/// SVGL icons are full SVG files (brand logos, etc.) rather than icon paths.
///
/// # Example
///
/// ```
/// use dx_icon::svgl_icons;
///
/// let reader = svgl_icons();
/// 
/// // List available icons (limited to first 5 for brevity)
/// for id in reader.list_icons().iter().take(5) {
///     println!("SVGL icon: {}", id);
/// }
/// ```
pub fn svgl_icons() -> svgl_reader::SvglReader {
    svgl_reader::SvglReader::new()
}

/// Initialize and get access to icon-sets library (legacy API).
///
/// **Deprecated**: Use `icons()` instead for the new DX Serializer-based API.
#[deprecated(since = "0.2.0", note = "Use icons() instead")]
pub fn icon_sets() -> IconSetsReader {
    IconSetsReader::new()
}

/// Initialize and get access to svgl library (legacy API).
///
/// **Deprecated**: Use `svgl_icons()` instead for the new DX Serializer-based API.
#[deprecated(since = "0.2.0", note = "Use svgl_icons() instead")]
pub fn svgl() -> SvglReader {
    SvglReader::new()
}
