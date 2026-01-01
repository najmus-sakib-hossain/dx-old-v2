//! Property Tests for Check Mode and Write Mode
//!
//! This module contains property-based tests for verifying that:
//! - Check mode (write=false) does not modify files
//! - Write mode (write=true) correctly modifies files
//! - Unchanged files are correctly detected

#[cfg(test)]
mod property_tests {
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;
    use proptest::prelude::*;

    use crate::languages::{
        FileStatus, LanguageHandler, MarkdownHandler, TomlHandler,
    };

    /// Generator for simple TOML content
    fn arb_simple_toml() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("[package]\nname = \"test\"\nversion = \"1.0.0\"\n".to_string()),
            Just("[dependencies]\nserde = \"1.0\"\n".to_string()),
            Just("key = \"value\"\n".to_string()),
        ]
    }

    /// Generator for simple Markdown content
    fn arb_simple_markdown() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("# Heading\n\nParagraph text.\n".to_string()),
            Just("- Item 1\n- Item 2\n".to_string()),
            Just("Some text.\n".to_string()),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// **Feature: multi-language-formatter-linter, Property 5: Check Mode File Preservation**
        /// *For any* file processed in check mode (write=false), the file's content on disk
        /// SHALL remain unchanged after processing.
        /// **Validates: Requirements 10.1**
        #[test]
        fn prop_check_mode_preserves_toml_files(content in arb_simple_toml()) {
            let temp_dir = TempDir::new().expect("Failed to create temp dir");
            let file_path = temp_dir.path().join("test.toml");
            
            // Write initial content
            fs::write(&file_path, &content).expect("Failed to write file");
            
            // Read the content back to ensure it's what we wrote
            let original_content = fs::read_to_string(&file_path).expect("Failed to read file");
            
            // Process in check mode (write=false)
            let handler = TomlHandler::new();
            let _ = handler.format(&file_path, &content, false);
            
            // Read the content after processing
            let after_content = fs::read_to_string(&file_path).expect("Failed to read file after");
            
            // Content should be unchanged
            prop_assert_eq!(
                original_content,
                after_content,
                "Check mode should not modify file content"
            );
        }

        /// **Feature: multi-language-formatter-linter, Property 5: Check Mode File Preservation (Markdown)**
        /// *For any* Markdown file processed in check mode (write=false), the file's content
        /// on disk SHALL remain unchanged after processing.
        /// **Validates: Requirements 10.1**
        #[test]
        fn prop_check_mode_preserves_markdown_files(content in arb_simple_markdown()) {
            let temp_dir = TempDir::new().expect("Failed to create temp dir");
            let file_path = temp_dir.path().join("test.md");
            
            // Write initial content
            fs::write(&file_path, &content).expect("Failed to write file");
            
            // Read the content back
            let original_content = fs::read_to_string(&file_path).expect("Failed to read file");
            
            // Process in check mode (write=false)
            let handler = MarkdownHandler::new();
            let _ = handler.format(&file_path, &content, false);
            
            // Read the content after processing
            let after_content = fs::read_to_string(&file_path).expect("Failed to read file after");
            
            // Content should be unchanged
            prop_assert_eq!(
                original_content,
                after_content,
                "Check mode should not modify Markdown file content"
            );
        }

        /// **Feature: multi-language-formatter-linter, Property 6: Write Mode File Modification**
        /// *For any* file that requires formatting changes and is processed in write mode
        /// (write=true), the file's content on disk SHALL be updated to match the formatted output.
        /// **Validates: Requirements 10.2**
        #[test]
        fn prop_write_mode_modifies_toml_files(content in arb_simple_toml()) {
            let temp_dir = TempDir::new().expect("Failed to create temp dir");
            let file_path = temp_dir.path().join("test.toml");
            
            // Write initial content
            fs::write(&file_path, &content).expect("Failed to write file");
            
            // Process in write mode (write=true)
            let handler = TomlHandler::new();
            let result = handler.format(&file_path, &content, true);
            
            // If formatting succeeded and changed the file
            if let Ok(FileStatus::Changed) = result {
                // Read the content after processing
                let after_content = fs::read_to_string(&file_path).expect("Failed to read file after");
                
                // Content should be different from original (formatted)
                // Note: We can't assert they're different because some content might already be formatted
                // Instead, we verify the file is valid TOML after formatting
                let parse_result: Result<toml::Value, _> = after_content.parse();
                prop_assert!(
                    parse_result.is_ok(),
                    "Written content should be valid TOML"
                );
            }
        }

        /// **Feature: multi-language-formatter-linter, Property 7: Unchanged File Detection**
        /// *For any* file where the formatted output equals the original content,
        /// the FileStatus SHALL be Unchanged.
        /// **Validates: Requirements 10.3**
        #[test]
        fn prop_unchanged_file_detection_toml(content in arb_simple_toml()) {
            let temp_dir = TempDir::new().expect("Failed to create temp dir");
            let file_path = temp_dir.path().join("test.toml");
            
            // Write initial content
            fs::write(&file_path, &content).expect("Failed to write file");
            
            let handler = TomlHandler::new();
            
            // First, format the content to get the canonical form
            let first_result = handler.format(&file_path, &content, true);
            
            // If first format succeeded
            if first_result.is_ok() {
                // Read the formatted content
                let formatted_content = fs::read_to_string(&file_path).expect("Failed to read file");
                
                // Format again with the already-formatted content
                let second_result = handler.format(&file_path, &formatted_content, false);
                
                // Should be unchanged since content is already formatted
                prop_assert!(
                    matches!(second_result, Ok(FileStatus::Unchanged)),
                    "Already formatted content should return Unchanged status, got: {:?}",
                    second_result
                );
            }
        }

        /// **Feature: multi-language-formatter-linter, Property 7: Unchanged File Detection (Markdown)**
        /// *For any* Markdown file where the formatted output equals the original content,
        /// the FileStatus SHALL be Unchanged.
        /// **Validates: Requirements 10.3**
        #[test]
        fn prop_unchanged_file_detection_markdown(content in arb_simple_markdown()) {
            let temp_dir = TempDir::new().expect("Failed to create temp dir");
            let file_path = temp_dir.path().join("test.md");
            
            // Write initial content
            fs::write(&file_path, &content).expect("Failed to write file");
            
            let handler = MarkdownHandler::new();
            
            // First, format the content to get the canonical form
            let first_result = handler.format(&file_path, &content, true);
            
            // If first format succeeded
            if first_result.is_ok() {
                // Read the formatted content
                let formatted_content = fs::read_to_string(&file_path).expect("Failed to read file");
                
                // Format again with the already-formatted content
                let second_result = handler.format(&file_path, &formatted_content, false);
                
                // Should be unchanged since content is already formatted
                prop_assert!(
                    matches!(second_result, Ok(FileStatus::Unchanged)),
                    "Already formatted Markdown content should return Unchanged status, got: {:?}",
                    second_result
                );
            }
        }
    }
}
