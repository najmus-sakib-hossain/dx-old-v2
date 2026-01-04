//! Main compiler for the DX Markdown Context Compiler.
//!
//! This module implements the core compilation logic that transforms
//! standard Markdown into token-optimized output.

use crate::analysis::{analyze, get_dictionary_candidates};
use crate::error::CompileError;
use crate::table::{should_keep_inline, table_to_inline, table_to_tsv};
use crate::tokenizer::Tokenizer;
use crate::types::{CompileResult, CompilerConfig, CompilerMode, SavingsBreakdown};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// Maximum input size (100MB).
const MAX_INPUT_SIZE: usize = 100 * 1024 * 1024;

/// The main DX Markdown compiler.
pub struct DxMarkdown {
    config: CompilerConfig,
    tokenizer: Tokenizer,
}

impl DxMarkdown {
    /// Create a new compiler with the given configuration.
    pub fn new(config: CompilerConfig) -> Result<Self, CompileError> {
        let tokenizer = Tokenizer::new(config.tokenizer)?;
        Ok(Self { config, tokenizer })
    }

    /// Create a compiler with default configuration.
    pub fn default_compiler() -> Result<Self, CompileError> {
        Self::new(CompilerConfig::default())
    }

    /// Compile markdown to optimized output.
    pub fn compile(&self, input: &str) -> Result<CompileResult, CompileError> {
        // Check input size
        if input.len() > MAX_INPUT_SIZE {
            return Err(CompileError::input_too_large(input.len(), MAX_INPUT_SIZE));
        }

        // Count tokens before
        let tokens_before = self.tokenizer.count(input);

        // Analyze input
        let analysis = analyze(input, self.config.tokenizer)?;

        // Build dictionary if enabled
        let dictionary = if self.config.dictionary {
            get_dictionary_candidates(&analysis, &self.tokenizer)
        } else {
            Vec::new()
        };

        // Compile
        let (output, breakdown) = self.compile_internal(input, &dictionary)?;

        // Count tokens after
        let tokens_after = self.tokenizer.count(&output);

        Ok(CompileResult {
            output,
            tokens_before,
            tokens_after,
            breakdown,
        })
    }

    /// Internal compilation logic.
    fn compile_internal(
        &self,
        input: &str,
        _dictionary: &[(String, usize)],
    ) -> Result<(String, SavingsBreakdown), CompileError> {
        let mut output = String::with_capacity(input.len());
        let mut breakdown = SavingsBreakdown::default();

        let options = Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS;
        let parser = Parser::new_ext(input, options);

        let mut skip_until_end: Option<TagEnd> = None;
        let mut in_link = false;
        let mut link_text = String::new();
        let mut in_image = false;
        let mut in_table = false;
        let mut table_content = String::new();
        let mut in_code_block = false;

        for event in parser {
            // Skip events until we reach the end tag we're waiting for
            if let Some(ref end_tag) = skip_until_end {
                if let Event::End(tag) = &event {
                    if tag == end_tag {
                        skip_until_end = None;
                    }
                }
                continue;
            }

            match event {
                // Handle links
                Event::Start(Tag::Link { .. }) => {
                    if self.config.strip_urls {
                        in_link = true;
                        link_text.clear();
                    } else {
                        // Keep the link as-is (would need to reconstruct)
                        in_link = true;
                        link_text.clear();
                    }
                }
                Event::End(TagEnd::Link) => {
                    if in_link {
                        // Output just the link text
                        output.push_str(&link_text);
                        in_link = false;
                        link_text.clear();
                    }
                }

                // Handle images
                Event::Start(Tag::Image { dest_url, .. }) => {
                    if self.config.strip_images {
                        // Check if it's a badge
                        let url = dest_url.to_string();
                        let is_badge = url.contains("badge")
                            || url.contains("shields.io")
                            || url.contains("img.shields.io");

                        if is_badge && self.config.strip_badges {
                            // Skip entirely
                            in_image = true;
                            skip_until_end = Some(TagEnd::Image);
                        } else if self.config.strip_images {
                            // Skip entirely
                            in_image = true;
                            skip_until_end = Some(TagEnd::Image);
                        }
                    }
                }
                Event::End(TagEnd::Image) => {
                    in_image = false;
                }

                // Handle tables
                Event::Start(Tag::Table(_)) => {
                    if self.config.tables_to_tsv {
                        in_table = true;
                        table_content.clear();
                    }
                }
                Event::End(TagEnd::Table) => {
                    if in_table {
                        // Parse and convert the table
                        if let Some(table_info) = crate::table::parse_markdown_table(&table_content) {
                            if should_keep_inline(&table_info) {
                                output.push_str(&table_to_inline(&table_info));
                            } else {
                                output.push_str(&table_to_tsv(&table_info));
                            }
                        }
                        in_table = false;
                        table_content.clear();
                    }
                }

                // Handle code blocks
                Event::Start(Tag::CodeBlock(kind)) => {
                    in_code_block = true;
                    // Keep code block markers
                    output.push_str("```");
                    if let pulldown_cmark::CodeBlockKind::Fenced(lang) = kind {
                        output.push_str(&lang);
                    }
                    output.push('\n');
                }
                Event::End(TagEnd::CodeBlock) => {
                    in_code_block = false;
                    output.push_str("```\n");
                }

                // Handle headers
                Event::Start(Tag::Heading { level, .. }) => {
                    let hashes = "#".repeat(level as usize);
                    output.push_str(&hashes);
                    output.push(' ');
                }
                Event::End(TagEnd::Heading(_)) => {
                    output.push('\n');
                }

                // Handle paragraphs
                Event::Start(Tag::Paragraph) => {}
                Event::End(TagEnd::Paragraph) => {
                    output.push_str("\n\n");
                }

                // Handle text
                Event::Text(text) => {
                    if in_link {
                        link_text.push_str(&text);
                    } else if in_table {
                        table_content.push_str(&text);
                    } else if !in_image {
                        let text_str = if self.config.collapse_whitespace && !in_code_block {
                            collapse_whitespace(&text)
                        } else {
                            text.to_string()
                        };
                        output.push_str(&text_str);
                    }
                }

                Event::Code(code) => {
                    if in_link {
                        link_text.push('`');
                        link_text.push_str(&code);
                        link_text.push('`');
                    } else if in_table {
                        table_content.push('`');
                        table_content.push_str(&code);
                        table_content.push('`');
                    } else {
                        output.push('`');
                        output.push_str(&code);
                        output.push('`');
                    }
                }

                Event::SoftBreak => {
                    if in_link {
                        link_text.push(' ');
                    } else if in_table {
                        table_content.push(' ');
                    } else if !in_image {
                        output.push(' ');
                    }
                }

                Event::HardBreak => {
                    if !in_image {
                        output.push('\n');
                    }
                }

                // Handle lists
                Event::Start(Tag::List(ordered)) => {
                    if ordered.is_some() {
                        // Ordered list - we'll handle numbering in items
                    }
                }
                Event::End(TagEnd::List(_)) => {
                    output.push('\n');
                }

                Event::Start(Tag::Item) => {
                    output.push_str("- ");
                }
                Event::End(TagEnd::Item) => {
                    output.push('\n');
                }

                // Handle other events
                Event::Rule => {
                    if !self.config.collapse_whitespace {
                        output.push_str("---\n");
                    }
                    // If collapsing whitespace, skip horizontal rules
                }

                _ => {}
            }
        }

        // Clean up output
        let output = if self.config.collapse_whitespace {
            collapse_multiple_newlines(&output)
        } else {
            output
        };

        Ok((output.trim().to_string(), breakdown))
    }
}

/// Collapse multiple consecutive whitespace characters to single space.
fn collapse_whitespace(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut prev_was_space = false;

    for c in text.chars() {
        if c.is_whitespace() {
            if !prev_was_space {
                result.push(' ');
                prev_was_space = true;
            }
        } else {
            result.push(c);
            prev_was_space = false;
        }
    }

    result
}

/// Collapse multiple consecutive newlines to at most two.
fn collapse_multiple_newlines(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut newline_count = 0;

    for c in text.chars() {
        if c == '\n' {
            newline_count += 1;
            if newline_count <= 2 {
                result.push(c);
            }
        } else {
            newline_count = 0;
            result.push(c);
        }
    }

    result
}

/// Strip URLs from markdown links, keeping only the link text.
pub fn strip_urls(input: &str) -> String {
    let config = CompilerConfig {
        strip_urls: true,
        strip_images: false,
        strip_badges: false,
        tables_to_tsv: false,
        dictionary: false,
        minify_code: false,
        collapse_whitespace: false,
        strip_filler: false,
        ..Default::default()
    };

    if let Ok(compiler) = DxMarkdown::new(config) {
        if let Ok(result) = compiler.compile(input) {
            return result.output;
        }
    }

    input.to_string()
}

/// Strip images from markdown.
pub fn strip_images(input: &str) -> String {
    let config = CompilerConfig {
        strip_urls: false,
        strip_images: true,
        strip_badges: true,
        tables_to_tsv: false,
        dictionary: false,
        minify_code: false,
        collapse_whitespace: false,
        strip_filler: false,
        ..Default::default()
    };

    if let Ok(compiler) = DxMarkdown::new(config) {
        if let Ok(result) = compiler.compile(input) {
            return result.output;
        }
    }

    input.to_string()
}

/// Strip badges from markdown.
pub fn strip_badges(input: &str) -> String {
    let config = CompilerConfig {
        strip_urls: false,
        strip_images: false,
        strip_badges: true,
        tables_to_tsv: false,
        dictionary: false,
        minify_code: false,
        collapse_whitespace: false,
        strip_filler: false,
        ..Default::default()
    };

    if let Ok(compiler) = DxMarkdown::new(config) {
        if let Ok(result) = compiler.compile(input) {
            return result.output;
        }
    }

    input.to_string()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_urls_simple() {
        let input = "Check the [documentation](https://example.com/docs) for details.";
        let output = strip_urls(input);
        assert!(output.contains("documentation"));
        assert!(!output.contains("https://example.com"));
    }

    #[test]
    fn test_strip_urls_multiple() {
        let input = "See [link1](http://a.com) and [link2](http://b.com).";
        let output = strip_urls(input);
        assert!(output.contains("link1"));
        assert!(output.contains("link2"));
        assert!(!output.contains("http://"));
    }

    #[test]
    fn test_strip_images() {
        let input = "Here is an image: ![Logo](https://example.com/logo.png)";
        let output = strip_images(input);
        assert!(!output.contains("Logo"));
        assert!(!output.contains("https://example.com"));
    }

    #[test]
    fn test_strip_badges() {
        let input = "![Build](https://img.shields.io/badge/build-passing-green)";
        let output = strip_badges(input);
        assert!(!output.contains("shields.io"));
    }

    #[test]
    fn test_compiler_basic() {
        let compiler = DxMarkdown::default_compiler().unwrap();
        let input = "# Hello\n\nWorld";
        let result = compiler.compile(input).unwrap();
        assert!(result.tokens_before > 0);
        assert!(result.output.contains("Hello"));
        assert!(result.output.contains("World"));
    }

    #[test]
    fn test_compiler_with_links() {
        let config = CompilerConfig {
            strip_urls: true,
            ..Default::default()
        };
        let compiler = DxMarkdown::new(config).unwrap();
        let input = "Check [docs](https://example.com/very/long/url/path)";
        let result = compiler.compile(input).unwrap();
        assert!(result.output.contains("docs"));
        assert!(!result.output.contains("https://"));
    }

    #[test]
    fn test_compiler_preserves_code() {
        let compiler = DxMarkdown::default_compiler().unwrap();
        let input = "```rust\nfn main() {}\n```";
        let result = compiler.compile(input).unwrap();
        assert!(result.output.contains("fn main()"));
        assert!(result.output.contains("```rust"));
    }

    #[test]
    fn test_collapse_whitespace() {
        let result = collapse_whitespace("hello   world");
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_collapse_multiple_newlines() {
        let result = collapse_multiple_newlines("a\n\n\n\nb");
        assert_eq!(result, "a\n\nb");
    }

    #[test]
    fn test_compiler_mode_full() {
        let config = CompilerConfig::default();
        assert_eq!(config.mode, CompilerMode::Full);
        assert!(config.strip_urls);
        assert!(config.strip_images);
    }

    #[test]
    fn test_input_too_large() {
        let compiler = DxMarkdown::default_compiler().unwrap();
        let large_input = "x".repeat(MAX_INPUT_SIZE + 1);
        let result = compiler.compile(&large_input);
        assert!(matches!(result, Err(CompileError::InputTooLarge { .. })));
    }
}
