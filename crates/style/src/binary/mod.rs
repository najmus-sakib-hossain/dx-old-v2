//! Binary Style System
//!
//! This module implements the 5-level optimization strategy for ultra-fast CSS loading:
//!
//! - Level 1: Binary IDs → classList.add()
//! - Level 2: Direct cssText Injection (Skip classList)
//! - Level 3: Pre-Computed Style Combinations
//! - Level 4: Varint Encoding
//! - Level 5: Binary CSS Values (Nuclear Option)
//! - Level 6: Binary Dawn Format (Zero-copy CSS)
//!
//! The Binary Dawn format provides zero-copy deserialization for production deployments,
//! achieving sub-microsecond style lookups.

pub mod analyzer;
pub mod api;
pub mod combos;
pub mod csstext;
pub mod dawn;
pub mod hybrid;
pub mod ids;
pub mod values;
pub mod varint;

pub use analyzer::{StyleAnalyzer, StylePattern};
pub use api::{decode_and_generate, encode_for_transmission, generate_css_optimized, EncodingMode};
pub use combos::{get_combo_csstext, is_common_combo, try_apply_combo, ComboId, COMBO_DICT};
pub use csstext::apply_styles_direct;
pub use hybrid::{
    analyze_for_macros, decode_from_wire, decode_hybrid, encode_for_wire, encode_hybrid,
    get_macro_csstext, should_use_macro, MacroId, StyleOpcode, GROUPING_THRESHOLD,
};
pub use ids::{style_id_to_csstext, style_name_to_id, StyleId, STYLE_DICT};
pub use values::{
    apply_binary_css, encode_properties, AlignItemsValue, ColorValue, CssProperty, DisplayValue,
};
pub use varint::{decode_id_list, decode_varint, encode_id_list, encode_varint};

// Binary Dawn format exports
pub use dawn::{
    BinaryDawnEntry, BinaryDawnError, BinaryDawnHeader, BinaryDawnReader, BinaryDawnWriter,
};
