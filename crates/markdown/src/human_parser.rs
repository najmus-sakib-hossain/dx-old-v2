//! Human format parser for DXM documents.
//!
//! Parses the human-readable DXM format (with TOML-like sections,
//! Markdown-style headers, and Unicode tables) into a `DxmDocument` AST.

use std::collections::HashMap;

use crate::error::{ParseError, ParseErrorKind, ParseResult};
use crate::types::*;

/// Maximum input size (100MB)
const MAX_INPUT_SIZE: usize = 100 * 1024 * 1024;

/// Human format parser.
///
/// Parses the human-readable DXM format which includes:
/// - TOML-like sections ([meta], [refs])
/// - Markdown-style headers (# Title)
/// - Unicode box-drawing tables
/// - Semantic blocks (> [!WARNING])
pub struct HumanParser<'a> {
    /// Input string
    input: &'a str,
    /// Current position in input (byte offset)
    pos: usize,
    /// Current line number (1-indexed)
    line: usize,
    /// Current column number (1-indexed)
    col: usize,
    /// Collected errors
    errors: Vec<ParseError>,
}

impl<'a> HumanParser<'a> {
    /// Create a new human format parser.
    pub fn new(input: &'a str) -> ParseResult<Self> {
        if input.len() > MAX_INPUT_SIZE {
            return Err(ParseErrorKind::InputTooLarge {
                size: input.len(),
                max: MAX_INPUT_SIZE,
            }
            .into_parse_error());
        }

        Ok(Self {
            input,
            pos: 0,
            line: 1,
            col: 1,
            errors: Vec::new(),
        })
    }

    /// Parse the input into a DxmDocument.
    pub fn parse(input: &str) -> ParseResult<DxmDocument> {
        let mut parser = Self::new(input)?;
        parser.parse_document()
    }


    /// Parse the entire document.
    fn parse_document(&mut self) -> ParseResult<DxmDocument> {
        let mut doc = DxmDocument::default();
        doc.meta.version = "1.0".to_string();

        self.skip_whitespace();

        // Parse sections and content
        while !self.is_eof() {
            self.skip_whitespace();

            if self.is_eof() {
                break;
            }

            // Check for section headers
            if self.peek_str("[meta]") {
                self.parse_meta_section(&mut doc)?;
            } else if self.peek_str("[refs]") {
                self.parse_refs_section(&mut doc)?;
            } else if let Some(node) = self.parse_block()? {
                doc.nodes.push(node);
            }
        }

        if !self.errors.is_empty() {
            return Err(self.errors.remove(0));
        }

        Ok(doc)
    }

    /// Parse the [meta] section.
    fn parse_meta_section(&mut self, doc: &mut DxmDocument) -> ParseResult<()> {
        self.skip_line(); // Skip [meta]

        while !self.is_eof() && !self.peek_str("[") {
            self.skip_whitespace_inline();

            if self.is_eof() || self.peek_str("[") || self.peek() == Some('\n') {
                if self.peek() == Some('\n') {
                    self.advance();
                }
                continue;
            }

            // Parse key = value
            let key = self.read_until_any(&['=', '\n']);
            let key = key.trim();

            if self.peek() == Some('=') {
                self.advance(); // skip =
                self.skip_whitespace_inline();
                let value = self.read_line();
                let value = value.trim();

                match key {
                    "version" => doc.meta.version = value.to_string(),
                    "tokens" => {
                        if let Ok(n) = value.parse() {
                            doc.meta.token_count = n;
                        }
                    }
                    _ => {} // Ignore unknown keys
                }
            } else {
                self.skip_line();
            }
        }

        Ok(())
    }

    /// Parse the [refs] section.
    fn parse_refs_section(&mut self, doc: &mut DxmDocument) -> ParseResult<()> {
        self.skip_line(); // Skip [refs]

        while !self.is_eof() && !self.peek_str("[") && !self.is_content_start() {
            self.skip_whitespace_inline();

            if self.is_eof() || self.peek_str("[") || self.peek() == Some('\n') {
                if self.peek() == Some('\n') {
                    self.advance();
                }
                continue;
            }

            // Parse key = value
            let key = self.read_until_any(&['=', '\n']);
            let key = key.trim().to_string();

            if self.peek() == Some('=') {
                self.advance(); // skip =
                self.skip_whitespace_inline();
                let value = self.read_line();
                let value = value.trim().to_string();

                if !key.is_empty() && !value.is_empty() {
                    doc.refs.insert(key, value);
                }
            } else {
                self.skip_line();
            }
        }

        Ok(())
    }

    /// Check if we're at the start of content (header, paragraph, etc.)
    fn is_content_start(&self) -> bool {
        self.peek() == Some('#') || self.peek() == Some('>') || self.peek() == Some('`')
            || self.peek() == Some('-') || self.peek() == Some('*')
            || self.peek() == Some('┌') // Unicode table start
            || self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false)
    }


    /// Parse a single block element.
    fn parse_block(&mut self) -> ParseResult<Option<DxmNode>> {
        self.skip_empty_lines();

        if self.is_eof() {
            return Ok(None);
        }

        // Markdown-style header (# Title)
        if self.peek() == Some('#') && !self.peek_str("#t(") {
            return self.parse_header().map(Some);
        }

        // Semantic block (> [!TYPE])
        if self.peek() == Some('>') {
            return self.parse_semantic_block().map(Some);
        }

        // Code block (```)
        if self.peek_str("```") {
            return self.parse_code_block().map(Some);
        }

        // Unicode table
        if self.peek() == Some('┌') {
            return self.parse_unicode_table().map(Some);
        }

        // ASCII table (| header |)
        if self.peek() == Some('|') {
            return self.parse_ascii_table().map(Some);
        }

        // Horizontal rule
        if self.peek_str("---") {
            self.skip_line();
            return Ok(Some(DxmNode::HorizontalRule));
        }

        // Unordered list (- item or * item)
        if self.peek() == Some('-') && self.peek_n(1) == Some(' ') {
            return self.parse_list(false).map(Some);
        }
        if self.peek() == Some('*') && self.peek_n(1) == Some(' ') {
            return self.parse_list(false).map(Some);
        }

        // Ordered list (1. item)
        if self.is_ordered_list_start() {
            return self.parse_list(true).map(Some);
        }

        // Default: paragraph
        self.parse_paragraph().map(Some)
    }

    /// Parse a Markdown-style header (# Title [!!!]).
    fn parse_header(&mut self) -> ParseResult<DxmNode> {
        let mut level = 0u8;

        // Count # characters
        while self.peek() == Some('#') && level < 6 {
            self.advance();
            level += 1;
        }

        // Skip space after #
        self.skip_whitespace_inline();

        // Read content
        let content_str = self.read_line();

        // Extract priority from [!!!], [!!], [!] suffix
        let (content_str, priority) = self.extract_priority_bracket(&content_str);

        let content = self.parse_inline_content(&content_str)?;

        Ok(DxmNode::Header(HeaderNode {
            level,
            content,
            priority,
        }))
    }

    /// Extract priority from bracket notation [!!!], [!!], [!].
    fn extract_priority_bracket(&self, s: &str) -> (String, Option<Priority>) {
        let s = s.trim_end();

        if s.ends_with("[!!!]") {
            (s[..s.len() - 5].trim_end().to_string(), Some(Priority::Critical))
        } else if s.ends_with("[!!]") {
            (s[..s.len() - 4].trim_end().to_string(), Some(Priority::Important))
        } else if s.ends_with("[!]") {
            (s[..s.len() - 3].trim_end().to_string(), Some(Priority::Low))
        } else {
            (s.to_string(), None)
        }
    }
