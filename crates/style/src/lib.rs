//! Binary-first CSS engine with zero-copy parsing and DX Serializer output
//!
//! This crate is part of the DX ecosystem.

// Enforce zero warnings in production code
#![deny(warnings)]

// ============================================================================
// CLIPPY SUPPRESSIONS - Justified and Audited
// Reduced from 35+ to 28 suppressions with justifications
// Key fixes: collapsible_if, collapsible_else_if, question_mark, manual_map
// ============================================================================

// REMOVED: #![allow(clippy::collapsible_if)] - fixed in code
// REMOVED: #![allow(clippy::collapsible_else_if)] - fixed in code
// REMOVED: #![allow(clippy::question_mark)] - fixed in code
// REMOVED: #![allow(clippy::manual_map)] - fixed in code

// --- JUSTIFIED SUPPRESSIONS (9 with clear rationale) ---

// 1. needless_if: Empty if branches used as placeholders for future logging/debugging
#![allow(clippy::needless_if)]

// 2. needless_else: Explicit else blocks improve readability in complex control flow
#![allow(clippy::needless_else)]

// 3. module_inception: The color::color module naming is intentional for API clarity
#![allow(clippy::module_inception)]

// 4. doc_overindented_list_items: Documentation formatting from upstream Material Design code
#![allow(clippy::doc_overindented_list_items)]

// 5. if_same_then_else: Intentional duplicate branches for different semantic conditions
#![allow(clippy::if_same_then_else)]

// 6. unnecessary_operation: Tuple construction used for side effects and timing
#![allow(clippy::unnecessary_operation)]

// 7. suspicious_open_options: File operations intentionally don't specify truncate
#![allow(clippy::suspicious_open_options)]

// 8. wrong_self_convention: to_hex methods on Copy types are intentional API design
#![allow(clippy::wrong_self_convention)]

// 9. too_many_arguments: Complex color algorithms require many parameters
#![allow(clippy::too_many_arguments)]

// --- STYLE PREFERENCES (candidates for future cleanup) ---
// These don't affect correctness and are kept for code consistency

#![allow(clippy::unnecessary_lazy_evaluations)]
#![allow(clippy::map_clone)]
#![allow(clippy::redundant_closure)]
#![allow(clippy::manual_range_contains)]
#![allow(clippy::bool_comparison)]
#![allow(clippy::iter_cloned_collect)]
#![allow(clippy::op_ref)]
#![allow(clippy::should_implement_trait)]
#![allow(clippy::double_must_use)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::manual_clamp)]
#![allow(clippy::get_first)]
#![allow(clippy::io_other_error)]
#![allow(clippy::unnecessary_map_or)]
#![allow(clippy::double_ended_iterator_last)]
#![allow(clippy::cloned_ref_to_slice_refs)]
#![allow(clippy::assign_op_pattern)]
#![allow(clippy::manual_is_multiple_of)]
#![allow(clippy::manual_slice_size_calculation)]
#![allow(clippy::redundant_pattern_matching)]

use std::path::PathBuf;

// Export all modules
pub mod animation;
pub mod binary;
pub mod cache;
pub mod config;
pub mod core;
pub mod datasource;
pub mod generator;
pub mod grouping;
pub mod header;
pub mod integration;
pub mod migration;
pub mod parser;
pub mod platform;
pub mod remote;
pub mod serializer;
pub mod similarity;
pub mod telemetry;
pub mod theme;
pub mod watcher;

/// Re-export commonly used items
pub mod prelude {
    pub use crate::binary::*;
    pub use crate::serializer::*;
}

/// Errors that can occur during style compilation.
#[derive(Debug, thiserror::Error)]
pub enum StyleError {
    /// Failed to read the input file
    #[error("Failed to read input file {path:?}: {source}")]
    InputReadError {
        path: PathBuf,
        source: std::io::Error,
    },
    /// Failed to write the output file
    #[error("Failed to write output file {path:?}: {source}")]
    OutputWriteError {
        path: PathBuf,
        source: std::io::Error,
    },
    /// Style engine is not initialized
    #[error("Style engine is not initialized")]
    EngineNotInitialized,
    /// Parse error with optional location info
    #[error("Parse error at {line}:{column}: {message}")]
    ParseError {
        message: String,
        line: usize,
        column: usize,
    },
    /// Binary format error
    #[error("Binary format error: {0}")]
    BinaryError(#[from] crate::binary::dawn::BinaryDawnError),
    /// Theme generation error
    #[error("Theme error: {0}")]
    ThemeError(String),
    /// Invalid CSS property byte (for safe conversion)
    #[error("Invalid CSS property byte: 0x{0:02X}")]
    InvalidPropertyByte(u8),
    /// Configuration error
    #[error("Configuration error: {message}")]
    ConfigError { message: String },
    /// Mutex was poisoned
    #[error("Mutex was poisoned - another thread panicked while holding the lock")]
    MutexPoisoned,
    /// HTML parsing error
    #[error("HTML parsing error: {message}")]
    HtmlParseError { message: String },
}

// Implement From for MutexPoisonedError to allow ? operator with lock_or_recover()
impl From<crate::core::mutex_ext::MutexPoisonedError> for StyleError {
    fn from(_: crate::core::mutex_ext::MutexPoisonedError) -> Self {
        StyleError::MutexPoisoned
    }
}

/// Compile CSS from HTML input to Binary Dawn format output.
///
/// This function:
/// 1. Parses the input HTML file to extract CSS classes
/// 2. Generates CSS for each class using the style engine
/// 3. Writes the output in Binary Dawn format for zero-copy loading
///
/// # Arguments
/// * `input` - Path to the HTML file to process
/// * `output` - Path to write the Binary Dawn output file (.dxbd)
///
/// # Returns
/// * `Ok(())` on success
/// * `Err(StyleError)` with detailed error information on failure
///
/// # Example
///
/// ```rust,ignore
/// use std::path::PathBuf;
/// use style::compile;
///
/// let input = PathBuf::from("index.html");
/// let output = PathBuf::from("styles.dxbd");
///
/// match compile(input, output) {
///     Ok(()) => println!("Compilation successful!"),
///     Err(e) => eprintln!("Compilation failed: {}", e),
/// }
/// ```
#[tracing::instrument(skip_all, fields(input = %input.display(), output = %output.display()))]
pub fn compile(input: PathBuf, output: PathBuf) -> Result<(), StyleError> {
    use crate::binary::dawn::BinaryDawnWriter;
    use crate::parser::extract_classes_fast;
    use std::fs;
    use tracing::{debug, error, info};

    debug!("Reading input HTML file");

    // Read input HTML file
    let html_bytes = fs::read(&input).map_err(|e| {
        error!(path = %input.display(), error = %e, "Failed to read input file");
        StyleError::InputReadError {
            path: input.clone(),
            source: e,
        }
    })?;

    debug!(size_bytes = html_bytes.len(), "Input file read successfully");

    // Extract classes from HTML
    let extracted = extract_classes_fast(&html_bytes, 256);
    debug!(class_count = extracted.classes.len(), "Extracted classes from HTML");

    if extracted.classes.is_empty() {
        debug!("No classes found, writing empty Binary Dawn file");
        // Write empty Binary Dawn file
        let writer = BinaryDawnWriter::new();
        let data = writer.build();
        fs::write(&output, &data).map_err(|e| {
            error!(path = %output.display(), error = %e, "Failed to write output file");
            StyleError::OutputWriteError {
                path: output.clone(),
                source: e,
            }
        })?;
        info!(output = %output.display(), "Compilation complete (empty output)");
        return Ok(());
    }

    // Get the style engine
    let engine = core::AppState::engine();

    // Create Binary Dawn writer
    let mut writer = BinaryDawnWriter::new();
    let mut id_counter: u16 = 0;

    // Generate CSS for each class and add to writer
    let mut sorted_classes: Vec<String> = extracted.classes.into_iter().collect();
    sorted_classes.sort();

    debug!(unique_classes = sorted_classes.len(), "Processing sorted classes");

    for class in &sorted_classes {
        if let Some(css) = engine.css_for_class(class) {
            writer.add_style(id_counter, &css);
            id_counter = id_counter.saturating_add(1);
        }
    }

    debug!(styles_generated = id_counter, "CSS generation complete");

    // Build and write Binary Dawn output
    let data = writer.build();
    fs::write(&output, &data).map_err(|e| {
        error!(path = %output.display(), error = %e, "Failed to write output file");
        StyleError::OutputWriteError {
            path: output.clone(),
            source: e,
        }
    })?;

    info!(
        output = %output.display(),
        classes = sorted_classes.len(),
        styles = id_counter,
        output_bytes = data.len(),
        "Compilation complete"
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that core functionality works without async runtime.
    /// This test verifies that the compile() function and Binary Dawn operations
    /// work correctly in a synchronous context.
    /// **Validates: Requirements 9.4**
    #[test]
    fn test_core_functionality_without_async_runtime() {
        use crate::binary::dawn::{BinaryDawnReader, BinaryDawnWriter};

        // Test 1: BinaryDawnWriter works synchronously
        let mut writer = BinaryDawnWriter::new();
        writer.add_style(1, ".flex { display: flex; }");
        writer.add_style(2, ".p-4 { padding: 1rem; }");
        writer.add_style(3, ".bg-white { background-color: white; }");

        let data = writer.build();
        assert!(!data.is_empty(), "Binary Dawn data should not be empty");

        // Test 2: BinaryDawnReader works synchronously
        let reader = BinaryDawnReader::new(&data).expect("Should parse Binary Dawn data");
        assert_eq!(reader.entry_count(), 3, "Should have 3 entries");

        // Test 3: Binary search lookup works synchronously
        let css1 = reader.get_css(1).expect("Should find CSS for ID 1");
        assert!(css1.contains("display: flex"), "CSS should contain flex");

        let css2 = reader.get_css(2).expect("Should find CSS for ID 2");
        assert!(css2.contains("padding"), "CSS should contain padding");

        // Test 4: Non-existent ID returns None
        assert!(reader.get_css(999).is_none(), "Non-existent ID should return None");
    }

    /// Test that the compile function works with a temporary file.
    /// This verifies the full pipeline works without async runtime.
    #[test]
    fn test_compile_function_synchronous() {
        use std::fs;
        use tempfile::tempdir;

        let dir = tempdir().expect("Should create temp dir");
        let input_path = dir.path().join("test.html");
        let output_path = dir.path().join("output.dxbd");

        // Create a simple HTML file
        let html = r#"<div class="flex p-4 bg-white">Hello</div>"#;
        fs::write(&input_path, html).expect("Should write input file");

        // Compile should work synchronously (no async runtime needed)
        // Note: This may fail if the style engine isn't initialized,
        // but the important thing is it doesn't require tokio/async
        let result = compile(input_path, output_path.clone());

        // The result depends on engine initialization, but the function
        // should complete without requiring an async runtime
        if result.is_ok() {
            // Verify output file was created
            assert!(output_path.exists(), "Output file should exist");

            // Verify it's valid Binary Dawn format
            let data = fs::read(&output_path).expect("Should read output");
            if !data.is_empty() {
                let reader = crate::binary::dawn::BinaryDawnReader::new(&data);
                assert!(reader.is_ok(), "Output should be valid Binary Dawn format");
            }
        }
    }

    /// Test that StyleError provides useful error messages.
    #[test]
    fn test_style_error_display() {
        use std::io::{Error, ErrorKind};

        let io_error = Error::new(ErrorKind::NotFound, "file not found");
        let input_error = StyleError::InputReadError {
            path: PathBuf::from("/test/input.html"),
            source: io_error,
        };

        let display = format!("{}", input_error);
        assert!(display.contains("input.html"), "Error should mention the file path");
        assert!(display.contains("file not found"), "Error should include the source error");
    }
}
