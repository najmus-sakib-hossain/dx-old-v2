//! Markdown Language Handler
//!
//! This module provides formatting and linting support for Markdown files.
//! It preserves original line endings and provides basic formatting.

use std::fs;
use std::path::Path;

use crate::languages::diagnostic::Diagnostic;
use crate::languages::{FileStatus, LanguageHandler};

/// Markdown file extensions
const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown"];

/// Line ending types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// Unix-style line endings (LF)
    Lf,
    /// Windows-style line endings (CRLF)
    Crlf,
    /// Old Mac-style line endings (CR)
    Cr,
}

impl LineEnding {
    /// Detect the line ending style from content
    pub fn detect(content: &str) -> Self {
        // Check for CRLF first (most specific)
        if content.contains("\r\n") {
            return LineEnding::Crlf;
        }
        // Check for CR (old Mac style)
        if content.contains('\r') {
            return LineEnding::Cr;
        }
        // Default to LF (Unix style)
        LineEnding::Lf
    }

    /// Get the line ending string
    pub fn as_str(&self) -> &'static str {
        match self {
            LineEnding::Lf => "\n",
            LineEnding::Crlf => "\r\n",
            LineEnding::Cr => "\r",
        }
    }

    /// Convert content to use this line ending style
    pub fn normalize(&self, content: &str) -> String {
        // First normalize all line endings to LF
        let normalized = content
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        
        // Then convert to the target line ending
        match self {
            LineEnding::Lf => normalized,
            LineEnding::Crlf => normalized.replace('\n', "\r\n"),
            LineEnding::Cr => normalized.replace('\n', "\r"),
        }
    }
}

/// Markdown language handler
///
/// Supports `.md` and `.markdown` file extensions.
/// Provides basic formatting and linting for Markdown files.
pub struct MarkdownHandler;

impl MarkdownHandler {
    /// Create a new Markdown handler
    pub fn new() -> Self {
        Self
    }

    /// Format Markdown content
    ///
    /// This performs basic formatting:
    /// - Normalizes line endings
    /// - Ensures file ends with a newline
    /// - Removes trailing whitespace from lines
    /// - Normalizes blank lines (max 2 consecutive)
    fn format_markdown(&self, content: &str) -> String {
        // Detect original line ending
        let line_ending = LineEnding::detect(content);
        
        // Normalize to LF for processing
        let normalized = content
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        
        let mut lines: Vec<String> = normalized
            .lines()
            .map(|line| line.trim_end().to_string())
            .collect();
        
        // Normalize consecutive blank lines (max 2)
        let mut result_lines: Vec<String> = Vec::new();
        let mut blank_count = 0;
        
        for line in lines.drain(..) {
            if line.is_empty() {
                blank_count += 1;
                if blank_count <= 2 {
                    result_lines.push(line);
                }
            } else {
                blank_count = 0;
                result_lines.push(line);
            }
        }
        
        // Remove trailing blank lines but ensure file ends with newline
        while result_lines.last().map(|s| s.is_empty()).unwrap_or(false) {
            result_lines.pop();
        }
        
        // Join with the original line ending and ensure trailing newline
        let mut result = result_lines.join(line_ending.as_str());
        if !result.is_empty() && !result.ends_with(line_ending.as_str()) {
            result.push_str(line_ending.as_str());
        }
        
        result
    }

    /// Lint Markdown content
    ///
    /// This performs basic linting:
    /// - Checks for trailing whitespace
    /// - Checks for multiple consecutive blank lines
    /// - Checks for missing final newline
    fn lint_markdown(&self, path: &Path, content: &str) -> Vec<Diagnostic> {
        let file_path_str = path.to_string_lossy().to_string();
        let mut diagnostics = Vec::new();
        
        // Normalize line endings for analysis
        let normalized = content
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        
        let lines: Vec<&str> = normalized.lines().collect();
        let mut blank_count = 0;
        
        for (i, line) in lines.iter().enumerate() {
            let line_num = i + 1;
            
            // Check for trailing whitespace
            if line.len() != line.trim_end().len() {
                diagnostics.push(
                    Diagnostic::warning(
                        &file_path_str,
                        "Trailing whitespace",
                        "lint/markdown",
                    )
                    .with_line(line_num)
                    .with_rule("MD009"),
                );
            }
            
            // Check for multiple consecutive blank lines
            if line.is_empty() {
                blank_count += 1;
                if blank_count > 2 {
                    diagnostics.push(
                        Diagnostic::warning(
                            &file_path_str,
                            "Multiple consecutive blank lines",
                            "lint/markdown",
                        )
                        .with_line(line_num)
                        .with_rule("MD012"),
                    );
                }
            } else {
                blank_count = 0;
            }
        }
        
        // Check for missing final newline
        if !content.is_empty() && !content.ends_with('\n') && !content.ends_with('\r') {
            diagnostics.push(
                Diagnostic::warning(
                    &file_path_str,
                    "File should end with a newline",
                    "lint/markdown",
                )
                .with_line(lines.len())
                .with_rule("MD047"),
            );
        }
        
        diagnostics
    }
}

impl Default for MarkdownHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageHandler for MarkdownHandler {
    fn extensions(&self) -> &[&str] {
        MARKDOWN_EXTENSIONS
    }

    fn format(&self, path: &Path, content: &str, write: bool) -> Result<FileStatus, Diagnostic> {
        let file_path_str = path.to_string_lossy().to_string();

        // Format the content
        let formatted = self.format_markdown(content);

        // Check if content changed
        if formatted == content {
            return Ok(FileStatus::Unchanged);
        }

        // Write if requested
        if write {
            fs::write(path, &formatted).map_err(|e| {
                Diagnostic::error(
                    &file_path_str,
                    format!("Failed to write formatted content: {}", e),
                    "io/markdown",
                )
            })?;
        }

        Ok(FileStatus::Changed)
    }

    fn lint(&self, path: &Path, content: &str) -> Result<Vec<Diagnostic>, Diagnostic> {
        let diagnostics = self.lint_markdown(path, content);
        Ok(diagnostics)
    }

    fn check(&self, path: &Path, content: &str, write: bool) -> Result<FileStatus, Diagnostic> {
        // First, lint the file (but don't fail on warnings)
        let _ = self.lint(path, content)?;

        // Then format
        self.format(path, content, write)
    }

    fn name(&self) -> &str {
        "markdown"
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_handler_extensions() {
        let handler = MarkdownHandler::new();
        let extensions = handler.extensions();
        assert!(extensions.contains(&"md"));
        assert!(extensions.contains(&"markdown"));
        assert_eq!(extensions.len(), 2);
    }

    #[test]
    fn test_markdown_handler_name() {
        let handler = MarkdownHandler::new();
        assert_eq!(handler.name(), "markdown");
    }

    #[test]
    fn test_line_ending_detect_lf() {
        let content = "line1\nline2\nline3\n";
        assert_eq!(LineEnding::detect(content), LineEnding::Lf);
    }

    #[test]
    fn test_line_ending_detect_crlf() {
        let content = "line1\r\nline2\r\nline3\r\n";
        assert_eq!(LineEnding::detect(content), LineEnding::Crlf);
    }

    #[test]
    fn test_line_ending_detect_cr() {
        let content = "line1\rline2\rline3\r";
        assert_eq!(LineEnding::detect(content), LineEnding::Cr);
    }

    #[test]
    fn test_line_ending_detect_empty() {
        let content = "";
        assert_eq!(LineEnding::detect(content), LineEnding::Lf);
    }

    #[test]
    fn test_line_ending_normalize_to_crlf() {
        let content = "line1\nline2\nline3\n";
        let normalized = LineEnding::Crlf.normalize(content);
        assert_eq!(normalized, "line1\r\nline2\r\nline3\r\n");
    }

    #[test]
    fn test_line_ending_normalize_to_lf() {
        let content = "line1\r\nline2\r\nline3\r\n";
        let normalized = LineEnding::Lf.normalize(content);
        assert_eq!(normalized, "line1\nline2\nline3\n");
    }

    #[test]
    fn test_format_removes_trailing_whitespace() {
        let handler = MarkdownHandler::new();
        let content = "line1   \nline2\t\nline3\n";
        let formatted = handler.format_markdown(content);
        assert_eq!(formatted, "line1\nline2\nline3\n");
    }

    #[test]
    fn test_format_normalizes_blank_lines() {
        let handler = MarkdownHandler::new();
        let content = "line1\n\n\n\n\nline2\n";
        let formatted = handler.format_markdown(content);
        assert_eq!(formatted, "line1\n\n\nline2\n");
    }

    #[test]
    fn test_format_ensures_trailing_newline() {
        let handler = MarkdownHandler::new();
        let content = "line1\nline2";
        let formatted = handler.format_markdown(content);
        assert!(formatted.ends_with('\n'));
    }

    #[test]
    fn test_format_preserves_line_endings() {
        let handler = MarkdownHandler::new();
        let content = "line1\r\nline2\r\n";
        let formatted = handler.format_markdown(content);
        assert!(formatted.contains("\r\n"));
    }

    #[test]
    fn test_lint_trailing_whitespace() {
        let handler = MarkdownHandler::new();
        let content = "line1   \nline2\n";
        let diagnostics = handler.lint_markdown(Path::new("test.md"), content);
        
        assert!(!diagnostics.is_empty());
        let diag = &diagnostics[0];
        assert_eq!(diag.line, Some(1));
        assert!(diag.message.contains("Trailing whitespace"));
        assert_eq!(diag.rule, Some("MD009".to_string()));
    }

    #[test]
    fn test_lint_multiple_blank_lines() {
        let handler = MarkdownHandler::new();
        let content = "line1\n\n\n\nline2\n";
        let diagnostics = handler.lint_markdown(Path::new("test.md"), content);
        
        assert!(!diagnostics.is_empty());
        let has_blank_line_warning = diagnostics.iter().any(|d| {
            d.message.contains("Multiple consecutive blank lines")
        });
        assert!(has_blank_line_warning);
    }

    #[test]
    fn test_lint_missing_final_newline() {
        let handler = MarkdownHandler::new();
        let content = "line1\nline2";
        let diagnostics = handler.lint_markdown(Path::new("test.md"), content);
        
        let has_newline_warning = diagnostics.iter().any(|d| {
            d.message.contains("File should end with a newline")
        });
        assert!(has_newline_warning);
    }

    #[test]
    fn test_lint_clean_file() {
        let handler = MarkdownHandler::new();
        let content = "# Heading\n\nParagraph text.\n";
        let diagnostics = handler.lint_markdown(Path::new("test.md"), content);
        assert!(diagnostics.is_empty());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    /// Generator for line ending types
    fn arb_line_ending() -> impl Strategy<Value = LineEnding> {
        prop_oneof![
            Just(LineEnding::Lf),
            Just(LineEnding::Crlf),
            Just(LineEnding::Cr),
        ]
    }

    /// Generator for simple markdown lines (no special characters)
    fn arb_markdown_line() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9 ]{0,50}".prop_map(String::from)
    }

    /// Generator for markdown content with specific line endings
    fn arb_markdown_content_with_ending(line_ending: LineEnding) -> impl Strategy<Value = String> {
        prop::collection::vec(arb_markdown_line(), 1..10)
            .prop_map(move |lines| {
                let mut content = lines.join(line_ending.as_str());
                content.push_str(line_ending.as_str());
                content
            })
    }

    /// Generator for valid markdown content
    fn arb_valid_markdown() -> impl Strategy<Value = String> {
        prop_oneof![
            // Simple paragraph
            arb_markdown_line().prop_map(|s| format!("{}\n", s)),
            // Heading and paragraph
            (arb_markdown_line(), arb_markdown_line()).prop_map(|(h, p)| {
                format!("# {}\n\n{}\n", h, p)
            }),
            // Multiple paragraphs
            prop::collection::vec(arb_markdown_line(), 2..5)
                .prop_map(|lines| lines.join("\n\n") + "\n"),
            // List
            prop::collection::vec(arb_markdown_line(), 2..5)
                .prop_map(|lines| {
                    lines.iter()
                        .map(|l| format!("- {}", l))
                        .collect::<Vec<_>>()
                        .join("\n") + "\n"
                }),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// **Feature: multi-language-formatter-linter, Property 8: Line Ending Preservation**
        /// *For any* Markdown file, the line ending style (LF, CRLF, or CR) in the formatted
        /// output SHALL match the line ending style of the original file.
        /// **Validates: Requirements 8.4**
        #[test]
        fn prop_line_ending_preservation(line_ending in arb_line_ending()) {
            let handler = MarkdownHandler::new();
            
            // Create content with specific line ending
            let lines = vec!["# Heading", "", "Paragraph text."];
            let content = lines.join(line_ending.as_str()) + line_ending.as_str();
            
            // Format the content
            let formatted = handler.format_markdown(&content);
            
            // Detect line ending in formatted output
            let detected = LineEnding::detect(&formatted);
            
            // Line ending should be preserved
            prop_assert_eq!(
                detected,
                line_ending,
                "Line ending should be preserved: expected {:?}, got {:?}",
                line_ending,
                detected
            );
        }

        /// **Feature: multi-language-formatter-linter, Property 2: Formatting Round-Trip Consistency (Markdown)**
        /// *For any* valid Markdown source file, formatting the file and then formatting the result
        /// again SHALL produce identical output (idempotence: format(format(x)) == format(x)).
        /// **Validates: Requirements 8.2**
        #[test]
        fn prop_markdown_formatting_idempotence(content in arb_valid_markdown()) {
            let handler = MarkdownHandler::new();
            
            // Format once
            let first_format = handler.format_markdown(&content);
            
            // Format again
            let second_format = handler.format_markdown(&first_format);
            
            // Idempotence: format(format(x)) == format(x)
            prop_assert_eq!(
                first_format,
                second_format,
                "Formatting should be idempotent: format(format(x)) == format(x)"
            );
        }

        /// **Feature: multi-language-formatter-linter, Property 8: Line Ending Preservation (Complex)**
        /// *For any* Markdown content with any line ending style, formatting SHALL preserve
        /// the original line ending style throughout the document.
        /// **Validates: Requirements 8.4**
        #[test]
        fn prop_line_ending_preservation_complex(
            lines in prop::collection::vec(arb_markdown_line(), 2..10),
            line_ending in arb_line_ending(),
        ) {
            let handler = MarkdownHandler::new();
            
            // Create content with specific line ending
            let content = lines.join(line_ending.as_str()) + line_ending.as_str();
            
            // Format the content
            let formatted = handler.format_markdown(&content);
            
            // Detect line ending in formatted output
            let detected = LineEnding::detect(&formatted);
            
            // Line ending should be preserved
            prop_assert_eq!(
                detected,
                line_ending,
                "Line ending should be preserved in complex content"
            );
            
            // Verify all line endings in the output match
            let expected_ending = line_ending.as_str();
            let normalized_for_check = formatted.replace("\r\n", "\n").replace('\r', "\n");
            let reconstructed = LineEnding::Lf.normalize(&normalized_for_check);
            let final_check = line_ending.normalize(&reconstructed);
            
            // The formatted content should only contain the expected line ending type
            match line_ending {
                LineEnding::Lf => {
                    prop_assert!(
                        !formatted.contains("\r\n") && !formatted.contains('\r') || formatted.is_empty(),
                        "LF content should not contain CR or CRLF"
                    );
                }
                LineEnding::Crlf => {
                    // CRLF content should have \r\n but no standalone \r
                    let without_crlf = formatted.replace("\r\n", "");
                    prop_assert!(
                        !without_crlf.contains('\r'),
                        "CRLF content should not contain standalone CR"
                    );
                }
                LineEnding::Cr => {
                    prop_assert!(
                        !formatted.contains('\n'),
                        "CR content should not contain LF"
                    );
                }
            }
        }
    }
}
