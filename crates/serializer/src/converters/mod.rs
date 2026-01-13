/// Converters from other formats to DX SINGULARITY format
///
/// Supports: JSON, YAML, TOON, TOML → DX
///
/// All converters apply optimization automatically:
/// - Abbreviated keys (name → n, version → v)
/// - Minimal prefixes (context → c, media → m)
/// - Inline chaining with ^
/// - Compact arrays with |
/// - 2-letter language codes
///
/// ## Legacy Formats
///
/// The legacy formats (DX-Ultra, DX-Hyper, DX-Apex) have been moved to the
/// `legacy` module and are available behind the `legacy` feature flag.
/// For new projects, use `document_to_llm()` and `llm_to_document()` instead.

// JSON, YAML, TOML converters require the converters feature (serde dependencies)
#[cfg(feature = "converters")]
pub mod json;
#[cfg(feature = "converters")]
pub mod toml;
#[cfg(feature = "converters")]
pub mod yaml;

// TOON converter has no external dependencies
pub mod toon;

// Legacy formats are now in the `legacy` module (behind feature flag)
// These re-exports are kept for backward compatibility but are deprecated
#[cfg(feature = "legacy")]
pub mod dx_apex;
#[cfg(feature = "legacy")]
pub mod dx_hyper;
#[cfg(feature = "legacy")]
pub mod dx_ultra;

#[cfg(test)]
mod converter_props;

// Re-export legacy formats for backward compatibility (deprecated)
#[cfg(feature = "legacy")]
#[deprecated(since = "0.1.0", note = "Use serializer::legacy::encode_apex instead")]
pub use dx_apex::{apex_text_equivalent, apex_to_text, encode_apex};
#[cfg(feature = "legacy")]
#[deprecated(
    since = "0.1.0",
    note = "Use serializer::legacy::{encode_hyper, decode_hyper} instead"
)]
pub use dx_hyper::{decode_hyper, encode_hyper};
#[cfg(feature = "legacy")]
#[deprecated(
    since = "0.1.0",
    note = "Use serializer::legacy::{encode_ultra, decode_ultra} instead"
)]
pub use dx_ultra::{decode_ultra, encode_ultra};

#[cfg(feature = "converters")]
pub use json::json_to_dx;
#[cfg(feature = "converters")]
pub use toml::toml_to_dx;
pub use toon::{dx_to_toon, toon_to_dx};
#[cfg(feature = "converters")]
pub use yaml::yaml_to_dx;

/// Common converter trait
pub trait ToDx {
    fn to_dx(&self) -> Result<String, String>;
}

/// Convert any supported format to DX
#[cfg(feature = "converters")]
pub fn convert_to_dx(input: &str, format: &str) -> Result<String, String> {
    match format.to_lowercase().as_str() {
        "json" => json_to_dx(input),
        "yaml" | "yml" => yaml_to_dx(input),
        "toon" => toon_to_dx(input),
        "toml" => toml_to_dx(input),
        _ => Err(format!("Unsupported format: {}", format)),
    }
}

/// Convert any supported format to DX (minimal version without converters feature)
#[cfg(not(feature = "converters"))]
pub fn convert_to_dx(input: &str, format: &str) -> Result<String, String> {
    match format.to_lowercase().as_str() {
        "toon" => toon_to_dx(input),
        _ => Err(format!(
            "Format '{}' requires the 'converters' feature. Only 'toon' is available without it.",
            format
        )),
    }
}
