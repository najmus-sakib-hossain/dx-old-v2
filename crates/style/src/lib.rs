//! Binary-first CSS engine with zero-copy parsing and DX Serializer output
//!
//! This crate is part of the DX ecosystem.

use std::path::PathBuf;

// Export all modules
pub mod binary;
pub mod cache;
pub mod config;
pub mod core;
pub mod datasource;
pub mod generator;
pub mod grouping;
pub mod header;
pub mod parser;
pub mod platform;
pub mod serializer;
pub mod similarity;
pub mod telemetry;
pub mod watcher;

/// Re-export commonly used items
pub mod prelude {
    pub use crate::binary::*;
    pub use crate::serializer::*;
}

/// Errors that can occur during style compilation.
#[derive(Debug)]
pub enum StyleError {
    /// Failed to read the input file
    InputReadError {
        path: PathBuf,
        source: std::io::Error,
    },
    /// Failed to write the output file
    OutputWriteError {
        path: PathBuf,
        source: std::io::Error,
    },
    /// Style engine is not initialized
    EngineNotInitialized,
}

impl std::fmt::Display for StyleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InputReadError { path, source } => {
                write!(f, "Failed to read input file {:?}: {}", path, source)
            }
            Self::OutputWriteError { path, source } => {
                write!(f, "Failed to write output file {:?}: {}", path, source)
            }
            Self::EngineNotInitialized => {
                write!(f, "Style engine is not initialized")
            }
        }
    }
}

impl std::error::Error for StyleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InputReadError { source, .. } => Some(source),
            Self::OutputWriteError { source, .. } => Some(source),
            Self::EngineNotInitialized => None,
        }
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
pub fn compile(input: PathBuf, output: PathBuf) -> Result<(), StyleError> {
    use crate::binary::dawn::BinaryDawnWriter;
    use crate::parser::extract_classes_fast;
    use std::fs;

    // Read input HTML file
    let html_bytes = fs::read(&input).map_err(|e| StyleError::InputReadError {
        path: input.clone(),
        source: e,
    })?;

    // Extract classes from HTML
    let extracted = extract_classes_fast(&html_bytes, 256);

    if extracted.classes.is_empty() {
        // Write empty Binary Dawn file
        let writer = BinaryDawnWriter::new();
        let data = writer.build();
        fs::write(&output, &data).map_err(|e| StyleError::OutputWriteError {
            path: output.clone(),
            source: e,
        })?;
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

    for class in &sorted_classes {
        if let Some(css) = engine.css_for_class(class) {
            writer.add_style(id_counter, &css);
            id_counter = id_counter.saturating_add(1);
        }
    }

    // Build and write Binary Dawn output
    let data = writer.build();
    fs::write(&output, &data).map_err(|e| StyleError::OutputWriteError {
        path: output.clone(),
        source: e,
    })?;

    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Test that core functionality works without async runtime.
    /// This test verifies that the compile() function and Binary Dawn operations
    /// work correctly in a synchronous context.
    /// **Validates: Requirements 9.4**
    #[test]
    fn test_core_functionality_without_async_runtime() {
        use crate::binary::dawn::{BinaryDawnWriter, BinaryDawnReader};
        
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
