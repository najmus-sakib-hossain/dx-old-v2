//! WebAssembly bindings for DX Markdown Context Compiler.
//!
//! This module provides WASM-compatible functions for use in browsers
//! and other JavaScript environments.
//!
//! # Example (JavaScript)
//!
//! ```javascript
//! import init, { optimize, optimize_with_stats, count_tokens } from 'dx-markdown';
//!
//! await init();
//!
//! // Simple optimization
//! const output = optimize(markdownInput, 'full');
//!
//! // With statistics
//! const result = optimize_with_stats(markdownInput, 'full');
//! console.log(`Saved ${result.savings_percent}% tokens`);
//!
//! // Count tokens
//! const tokens = count_tokens(markdownInput, 'cl100k');
//! ```

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::compiler::DxMarkdown;
#[cfg(target_arch = "wasm32")]
use crate::tokenizer::Tokenizer;
#[cfg(target_arch = "wasm32")]
use crate::types::{CompilerConfig, CompilerMode, TokenizerType};

/// Optimization result returned to JavaScript.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct WasmCompileResult {
    /// Optimized output
    output: String,
    /// Token count before optimization
    tokens_before: usize,
    /// Token count after optimization
    tokens_after: usize,
    /// Savings percentage
    savings_percent: f64,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl WasmCompileResult {
    /// Get the optimized output.
    #[wasm_bindgen(getter)]
    pub fn output(&self) -> String {
        self.output.clone()
    }

    /// Get the token count before optimization.
    #[wasm_bindgen(getter)]
    pub fn tokens_before(&self) -> usize {
        self.tokens_before
    }

    /// Get the token count after optimization.
    #[wasm_bindgen(getter)]
    pub fn tokens_after(&self) -> usize {
        self.tokens_after
    }

    /// Get the savings percentage.
    #[wasm_bindgen(getter)]
    pub fn savings_percent(&self) -> f64 {
        self.savings_percent
    }

    /// Get the number of tokens saved.
    #[wasm_bindgen(getter)]
    pub fn tokens_saved(&self) -> usize {
        self.tokens_before.saturating_sub(self.tokens_after)
    }
}

/// Optimize markdown input for LLM consumption.
///
/// # Arguments
/// * `input` - Markdown input string
/// * `mode` - Optimization mode: "full", "code", "docs", "data", or "aggressive"
///
/// # Returns
/// Optimized markdown string
///
/// # Example
/// ```javascript
/// const output = optimize("# Hello\n\n[Link](https://example.com)", "full");
/// ```
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn optimize(input: &str, mode: &str) -> Result<String, JsValue> {
    let mode = CompilerMode::from_str(mode).unwrap_or(CompilerMode::Full);
    let config = config_for_mode(mode);

    let compiler = DxMarkdown::new(config)
        .map_err(|e| JsValue::from_str(&format!("Failed to create compiler: {}", e)))?;

    let result = compiler
        .compile(input)
        .map_err(|e| JsValue::from_str(&format!("Compilation failed: {}", e)))?;

    Ok(result.output)
}

/// Optimize markdown input and return detailed statistics.
///
/// # Arguments
/// * `input` - Markdown input string
/// * `mode` - Optimization mode: "full", "code", "docs", "data", or "aggressive"
///
/// # Returns
/// WasmCompileResult with output and statistics
///
/// # Example
/// ```javascript
/// const result = optimize_with_stats("# Hello\n\n[Link](https://example.com)", "full");
/// console.log(`Output: ${result.output}`);
/// console.log(`Saved: ${result.savings_percent}%`);
/// ```
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn optimize_with_stats(input: &str, mode: &str) -> Result<WasmCompileResult, JsValue> {
    let mode = CompilerMode::from_str(mode).unwrap_or(CompilerMode::Full);
    let config = config_for_mode(mode);

    let compiler = DxMarkdown::new(config)
        .map_err(|e| JsValue::from_str(&format!("Failed to create compiler: {}", e)))?;

    let result = compiler
        .compile(input)
        .map_err(|e| JsValue::from_str(&format!("Compilation failed: {}", e)))?;

    Ok(WasmCompileResult {
        output: result.output,
        tokens_before: result.tokens_before,
        tokens_after: result.tokens_after,
        savings_percent: result.savings_percent(),
    })
}

/// Count tokens in the input string.
///
/// # Arguments
/// * `input` - Text to count tokens for
/// * `tokenizer` - Tokenizer type: "cl100k", "o200k", or "p50k"
///
/// # Returns
/// Number of tokens
///
/// # Example
/// ```javascript
/// const tokens = count_tokens("Hello, world!", "cl100k");
/// ```
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn count_tokens(input: &str, tokenizer: &str) -> Result<usize, JsValue> {
    let tokenizer_type = TokenizerType::from_str(tokenizer).unwrap_or(TokenizerType::Cl100k);

    let tok = Tokenizer::new(tokenizer_type)
        .map_err(|e| JsValue::from_str(&format!("Failed to create tokenizer: {}", e)))?;

    Ok(tok.count(input))
}

/// Optimize markdown with custom options.
///
/// # Arguments
/// * `input` - Markdown input string
/// * `strip_urls` - Whether to strip URLs from links
/// * `strip_images` - Whether to strip images
/// * `strip_badges` - Whether to strip badges
/// * `tables_to_tsv` - Whether to convert tables to TSV
/// * `dictionary` - Whether to enable semantic deduplication
/// * `minify_code` - Whether to minify code blocks
/// * `collapse_whitespace` - Whether to collapse whitespace
/// * `strip_filler` - Whether to strip filler phrases
///
/// # Returns
/// WasmCompileResult with output and statistics
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn optimize_custom(
    input: &str,
    strip_urls: bool,
    strip_images: bool,
    strip_badges: bool,
    tables_to_tsv: bool,
    dictionary: bool,
    minify_code: bool,
    collapse_whitespace: bool,
    strip_filler: bool,
) -> Result<WasmCompileResult, JsValue> {
    let config = CompilerConfig {
        mode: CompilerMode::Full,
        strip_urls,
        strip_images,
        strip_badges,
        tables_to_tsv,
        dictionary,
        minify_code,
        collapse_whitespace,
        strip_filler,
        tokenizer: TokenizerType::Cl100k,
    };

    let compiler = DxMarkdown::new(config)
        .map_err(|e| JsValue::from_str(&format!("Failed to create compiler: {}", e)))?;

    let result = compiler
        .compile(input)
        .map_err(|e| JsValue::from_str(&format!("Compilation failed: {}", e)))?;

    Ok(WasmCompileResult {
        output: result.output,
        tokens_before: result.tokens_before,
        tokens_after: result.tokens_after,
        savings_percent: result.savings_percent(),
    })
}

/// Get the version of the DX Markdown library.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Get available optimization modes.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn available_modes() -> Vec<JsValue> {
    vec![
        JsValue::from_str("full"),
        JsValue::from_str("code"),
        JsValue::from_str("docs"),
        JsValue::from_str("data"),
        JsValue::from_str("aggressive"),
    ]
}

/// Get available tokenizer types.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn available_tokenizers() -> Vec<JsValue> {
    vec![
        JsValue::from_str("cl100k"),
        JsValue::from_str("o200k"),
        JsValue::from_str("p50k"),
    ]
}

/// Create compiler config for a given mode.
#[cfg(target_arch = "wasm32")]
fn config_for_mode(mode: CompilerMode) -> CompilerConfig {
    match mode {
        CompilerMode::Full => CompilerConfig::default(),
        CompilerMode::Code => CompilerConfig::code(),
        CompilerMode::Docs => CompilerConfig::docs(),
        CompilerMode::Data => CompilerConfig::data(),
        CompilerMode::Aggressive => CompilerConfig::aggressive(),
    }
}

// =============================================================================
// Non-WASM stubs for testing and documentation
// =============================================================================

#[cfg(not(target_arch = "wasm32"))]
pub mod native {
    //! Native (non-WASM) versions of the WASM functions for testing.

    use crate::compiler::DxMarkdown;
    use crate::tokenizer::Tokenizer;
    use crate::types::{CompilerConfig, CompilerMode, CompileResult, TokenizerType};

    /// Optimize markdown input for LLM consumption (native version).
    pub fn optimize(input: &str, mode: &str) -> Result<String, String> {
        let mode = CompilerMode::from_str(mode).unwrap_or(CompilerMode::Full);
        let config = config_for_mode(mode);

        let compiler = DxMarkdown::new(config)
            .map_err(|e| format!("Failed to create compiler: {}", e))?;

        let result = compiler
            .compile(input)
            .map_err(|e| format!("Compilation failed: {}", e))?;

        Ok(result.output)
    }

    /// Optimize markdown input and return detailed statistics (native version).
    pub fn optimize_with_stats(input: &str, mode: &str) -> Result<CompileResult, String> {
        let mode = CompilerMode::from_str(mode).unwrap_or(CompilerMode::Full);
        let config = config_for_mode(mode);

        let compiler = DxMarkdown::new(config)
            .map_err(|e| format!("Failed to create compiler: {}", e))?;

        compiler
            .compile(input)
            .map_err(|e| format!("Compilation failed: {}", e))
    }

    /// Count tokens in the input string (native version).
    pub fn count_tokens(input: &str, tokenizer: &str) -> Result<usize, String> {
        let tokenizer_type = TokenizerType::from_str(tokenizer).unwrap_or(TokenizerType::Cl100k);

        let tok = Tokenizer::new(tokenizer_type)
            .map_err(|e| format!("Failed to create tokenizer: {}", e))?;

        Ok(tok.count(input))
    }

    /// Create compiler config for a given mode.
    fn config_for_mode(mode: CompilerMode) -> CompilerConfig {
        match mode {
            CompilerMode::Full => CompilerConfig::default(),
            CompilerMode::Code => CompilerConfig::code(),
            CompilerMode::Docs => CompilerConfig::docs(),
            CompilerMode::Data => CompilerConfig::data(),
            CompilerMode::Aggressive => CompilerConfig::aggressive(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::native::*;

    #[test]
    fn test_optimize_basic() {
        let input = "# Hello\n\nWorld";
        let result = optimize(input, "full").unwrap();
        assert!(result.contains("Hello"));
        assert!(result.contains("World"));
    }

    #[test]
    fn test_optimize_strips_urls() {
        let input = "Check [docs](https://example.com/very/long/url)";
        let result = optimize(input, "full").unwrap();
        assert!(result.contains("docs"));
        assert!(!result.contains("https://"));
    }

    #[test]
    fn test_optimize_with_stats() {
        let input = "# Hello\n\n[Link](https://example.com/path)";
        let result = optimize_with_stats(input, "full").unwrap();
        assert!(result.tokens_before > 0);
        assert!(result.output.contains("Hello"));
    }

    #[test]
    fn test_count_tokens() {
        let input = "Hello, world!";
        let count = count_tokens(input, "cl100k").unwrap();
        assert!(count > 0);
    }

    #[test]
    fn test_optimize_modes() {
        let input = "# Title\n\nSome text.\n\n```rust\nfn main() {}\n```";

        // All modes should produce valid output
        for mode in &["full", "code", "docs", "data", "aggressive"] {
            let result = optimize(input, mode).unwrap();
            assert!(!result.is_empty(), "Mode {} produced empty output", mode);
        }
    }

    #[test]
    fn test_invalid_mode_defaults_to_full() {
        let input = "# Hello";
        let result = optimize(input, "invalid_mode").unwrap();
        assert!(result.contains("Hello"));
    }

    #[test]
    fn test_invalid_tokenizer_defaults_to_cl100k() {
        let input = "Hello";
        let count = count_tokens(input, "invalid_tokenizer").unwrap();
        assert!(count > 0);
    }
}
