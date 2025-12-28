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
/// * `Err(String)` with error message on failure
pub fn compile(input: PathBuf, output: PathBuf) -> Result<(), String> {
    use crate::binary::dawn::BinaryDawnWriter;
    use crate::parser::extract_classes_fast;
    use std::fs;

    // Read input HTML file
    let html_bytes = fs::read(&input)
        .map_err(|e| format!("Failed to read input file {:?}: {}", input, e))?;

    // Extract classes from HTML
    let extracted = extract_classes_fast(&html_bytes, 256);
    
    if extracted.classes.is_empty() {
        // Write empty Binary Dawn file
        let writer = BinaryDawnWriter::new();
        let data = writer.build();
        fs::write(&output, &data)
            .map_err(|e| format!("Failed to write output file {:?}: {}", output, e))?;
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
    fs::write(&output, &data)
        .map_err(|e| format!("Failed to write output file {:?}: {}", output, e))?;

    Ok(())
}
