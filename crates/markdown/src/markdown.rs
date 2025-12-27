//! Markdown parser and converter for DXM.
//!
//! Provides CommonMark and GFM parsing, converting Markdown to DXM format.

use crate::error::{ConvertError, ConvertResult};
use crate::refs::ReferenceGraph;
use crate::types::*;

/// Markdown parser that converts CommonMark/GFM to DXM.
pub struct MarkdownParser<'a> {
    /// Input string
    input: &'a str,
    /// Current position
    pos: usize,
    /// Current line number
    line: usize,
    /// Reference graph for URL hoisting
    refs: ReferenceGraph,
    /// URL usage counts for auto-reference generation
    url_counts: std::collections::HashMap<String, usize>,
}

impl<'a> MarkdownParser<'a> {
    /// Create a new Markdown parser.
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            pos: 0,
            line: 1,
            refs: ReferenceGraph::new(),
            url_counts: std::collections::HashMap::new(),
        }
    }

    /// Parse Markdown into a DXM document.
    pub fn parse(input: &str) -> ConvertResult<DxmDocument> {
        let mut parser = Self::new(input);
        parser.parse_document()
    }

    /// Parse the entire document.
    fn parse_document(&mut self) -> ConvertResult<DxmDocument> {
        // First pass: count URL occurrences for auto-reference
        self.count_urls();

        // Reset position
        self.pos = 0;
        self.line = 1;

        let mut doc = DxmDocument::default();
        doc.meta.version = "1.0".to_string();

        // Parse content
        while !self.is_eof() {
            self.skip_empty_lines();
            if self.is_eof() {
                break;
            }

            if let Some(node) = self.parse_block()? {
                doc.nodes.push(node);
            }
        }

        // Generate references for repeated URLs
        self.generate_auto_refs(&mut doc);

        Ok(doc)
    }

    /// Count URL occurrences for auto-reference generation.
    fn count_urls(&mut self) {
        let input = self.input;
        let mut pos = 0;

        while pos < input.len() {
            // Look for [text](url) pattern
            if let Some(start) = input[pos..].find("](") {
                let url_start = pos + start + 2;
                if let Some(end) = input[url_start..].find(')') {
                    let url = &input[url_start..url_start + end];
                    *self.url_counts.entry(url.to_string()).or_insert(0) += 1;
                    pos = url_start + end + 1;
                    continue;
                }
            }
            pos += 1;
        }
    }

    /// Generate auto-references for repeated URLs.
    fn generate_auto_refs(&mut self, doc: &mut DxmDocument) {
        for (url, count) in &self.url_counts {
            if *count >= 2 {
                let key = self.refs.auto_generate(url);
                doc.refs.insert(key, url.clone());
            }
        }
    }


    /// Parse a single block element.
    fn parse_block(&mut self) -> ConvertResult<Option<DxmNode>> {
        self.skip_empty_lines();
        if self.is_eof() {
            return Ok(None);
        }

        // ATX headers (# Title)
        if self.peek() == Some('#') {
            return self.parse_header().map(Some);
        }

        // Code block (```)
        if self.peek_str("```") {
            return self.parse_code_block().map(Some);
        }

        // Horizontal rule (---, ***, ___)
        if self.is_horizontal_rule() {
            self.skip_line();
            return Ok(Some(DxmNode::HorizontalRule));
        }

        // Unordered list (-, *, +)
        if self.is_unordered_list_start() {
            return self.parse_list(false).map(Some);
        }

        // Ordered list (1. )
        if self.is_ordered_list_start() {
            return self.parse_list(true).map(Some);
        }

        // Blockquote (>)
        if self.peek() == Some('>') {
            return self.parse_blockquote().map(Some);
        }

        // GFM table (| header |)
        if self.peek() == Some('|') {
            return self.parse_table().map(Some);
        }

        // Default: paragraph
        self.parse_paragraph().map(Some)
    }

    /// Parse an ATX header (# Title).
    fn parse_header(&mut self) -> ConvertResult<DxmNode> {
        let mut level = 0u8;
        while self.peek() == Some('#') && level < 6 {
            self.advance();
            level += 1;
        }

        // Skip space after #
        self.skip_whitespace_inline();

        let content_str = self.read_line();
        // Remove trailing # characters
        let content_str = content_str.trim_end_matches('#').trim();
        let content = self.parse_inline_content(content_str)?;

        Ok(DxmNode::Header(HeaderNode {
            level,
            content,
            priority: None,
        }))
    }

    /// Parse a fenced code block (```lang ... ```).
    fn parse_code_block(&mut self) -> ConvertResult<DxmNode> {
        self.advance_n(3); // skip ```

        let language = self.read_line();
        let language = language.trim();
        let language = if language.is_empty() {
            None
        } else {
            Some(language.to_string())
        };

        let mut content = String::new();
        while !self.is_eof() {
            if self.peek_str("```") {
                self.advance_n(3);
                self.skip_line();
                break;
            }
            if let Some(c) = self.peek() {
                content.push(c);
                self.advance();
            }
        }

        // Remove trailing newline
        if content.ends_with('\n') {
            content.pop();
        }

        Ok(DxmNode::CodeBlock(CodeBlockNode {
            language,
            content,
            priority: None,
        }))
    }

    /// Check if current line is a horizontal rule.
    fn is_horizontal_rule(&self) -> bool {
        let line = self.peek_line();
        let trimmed = line.trim();
        if trimmed.len() < 3 {
            return false;
        }
        let first = trimmed.chars().next().unwrap_or(' ');
        if !matches!(first, '-' | '*' | '_') {
            return false;
        }
        trimmed.chars().all(|c| c == first || c.is_whitespace())
    }

    /// Check if at unordered list start.
    fn is_unordered_list_start(&self) -> bool {
        let c = self.peek().unwrap_or(' ');
        matches!(c, '-' | '*' | '+') && self.peek_n(1) == Some(' ')
    }

    /// Check if at ordered list start.
    fn is_ordered_list_start(&self) -> bool {
        let mut i = self.pos;
        let bytes = self.input.as_bytes();
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        i > self.pos && i < bytes.len() && bytes[i] == b'.' && i + 1 < bytes.len() && bytes[i + 1] == b' '
    }


    /// Parse a list.
    fn parse_list(&mut self, ordered: bool) -> ConvertResult<DxmNode> {
        let mut items = Vec::new();

        while !self.is_eof() {
            if ordered {
                if !self.is_ordered_list_start() {
                    break;
                }
                // Skip number and dot
                while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                    self.advance();
                }
                self.advance(); // skip .
                self.advance(); // skip space
            } else {
                if !self.is_unordered_list_start() {
                    break;
                }
                self.advance(); // skip marker
                self.advance(); // skip space
            }

            let content_str = self.read_line();
            let content = self.parse_inline_content(&content_str)?;

            items.push(ListItem {
                content,
                nested: None,
            });
        }

        Ok(DxmNode::List(ListNode { ordered, items }))
    }

    /// Parse a blockquote.
    fn parse_blockquote(&mut self) -> ConvertResult<DxmNode> {
        let mut lines = Vec::new();

        while !self.is_eof() && self.peek() == Some('>') {
            self.advance(); // skip >
            self.skip_whitespace_inline();
            let line = self.read_line();
            lines.push(line);
        }

        let content_str = lines.join(" ");
        let content = self.parse_inline_content(&content_str)?;

        Ok(DxmNode::SemanticBlock(SemanticBlockNode {
            block_type: SemanticBlockType::Quote,
            content,
            priority: None,
        }))
    }

    /// Parse a GFM table.
    fn parse_table(&mut self) -> ConvertResult<DxmNode> {
        // Parse header row
        let header_line = self.read_line();
        let schema: Vec<String> = header_line
            .split('|')
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().to_string())
            .collect();

        // Skip separator row (|---|---|)
        if self.peek() == Some('|') {
            let sep_line = self.peek_line();
            if sep_line.contains('-') {
                self.skip_line();
            }
        }

        // Parse data rows
        let mut rows = Vec::new();
        while !self.is_eof() && self.peek() == Some('|') {
            let row_line = self.read_line();
            let cells: Vec<CellValue> = row_line
                .split('|')
                .filter(|s| !s.trim().is_empty())
                .map(|s| CellValue::Text(s.trim().to_string()))
                .collect();
            rows.push(cells);
        }

        let schema: Vec<ColumnDef> = schema
            .into_iter()
            .map(|name| ColumnDef {
                name,
                type_hint: None,
            })
            .collect();

        Ok(DxmNode::Table(TableNode { schema, rows }))
    }

    /// Parse a paragraph.
    fn parse_paragraph(&mut self) -> ConvertResult<DxmNode> {
        let mut lines = Vec::new();

        while !self.is_eof() && !self.is_block_boundary() {
            let line = self.read_line();
            if line.trim().is_empty() {
                break;
            }
            lines.push(line);
        }

        let content_str = lines.join(" ");
        let content = self.parse_inline_content(&content_str)?;

        Ok(DxmNode::Paragraph(content))
    }

    /// Check if at a block boundary.
    fn is_block_boundary(&self) -> bool {
        if self.is_eof() {
            return true;
        }
        let c = self.peek().unwrap_or(' ');
        matches!(c, '#' | '>' | '|' | '-' | '*' | '+' | '`')
            || self.is_ordered_list_start()
            || self.is_horizontal_rule()
    }


    /// Parse inline content from a string.
    fn parse_inline_content(&self, s: &str) -> ConvertResult<Vec<InlineNode>> {
        let mut nodes = Vec::new();
        let mut current_text = String::new();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            let c = chars[i];

            // Bold (**text** or __text__)
            if (c == '*' || c == '_') && i + 1 < chars.len() && chars[i + 1] == c {
                if !current_text.is_empty() {
                    nodes.push(InlineNode::Text(std::mem::take(&mut current_text)));
                }
                let marker = c;
                i += 2;
                let mut end = i;
                while end + 1 < chars.len() {
                    if chars[end] == marker && chars[end + 1] == marker {
                        break;
                    }
                    end += 1;
                }
                let inner: String = chars[i..end].iter().collect();
                i = end + 2;
                nodes.push(InlineNode::Bold(vec![InlineNode::Text(inner)]));
                continue;
            }

            // Italic (*text* or _text_)
            if (c == '*' || c == '_') && i + 1 < chars.len() && chars[i + 1] != c {
                if !current_text.is_empty() {
                    nodes.push(InlineNode::Text(std::mem::take(&mut current_text)));
                }
                let marker = c;
                i += 1;
                let mut end = i;
                while end < chars.len() && chars[end] != marker {
                    end += 1;
                }
                let inner: String = chars[i..end].iter().collect();
                i = end + 1;
                nodes.push(InlineNode::Italic(vec![InlineNode::Text(inner)]));
                continue;
            }

            // Strikethrough (~~text~~)
            if c == '~' && i + 1 < chars.len() && chars[i + 1] == '~' {
                if !current_text.is_empty() {
                    nodes.push(InlineNode::Text(std::mem::take(&mut current_text)));
                }
                i += 2;
                let mut end = i;
                while end + 1 < chars.len() {
                    if chars[end] == '~' && chars[end + 1] == '~' {
                        break;
                    }
                    end += 1;
                }
                let inner: String = chars[i..end].iter().collect();
                i = end + 2;
                nodes.push(InlineNode::Strikethrough(vec![InlineNode::Text(inner)]));
                continue;
            }

            // Inline code (`code`)
            if c == '`' {
                if !current_text.is_empty() {
                    nodes.push(InlineNode::Text(std::mem::take(&mut current_text)));
                }
                i += 1;
                let mut end = i;
                while end < chars.len() && chars[end] != '`' {
                    end += 1;
                }
                let code: String = chars[i..end].iter().collect();
                i = end + 1;
                nodes.push(InlineNode::Code(code));
                continue;
            }

            // Image (![alt](url))
            if c == '!' && i + 1 < chars.len() && chars[i + 1] == '[' {
                if !current_text.is_empty() {
                    nodes.push(InlineNode::Text(std::mem::take(&mut current_text)));
                }
                i += 2;
                let mut end = i;
                while end < chars.len() && chars[end] != ']' {
                    end += 1;
                }
                let alt: String = chars[i..end].iter().collect();
                i = end + 1;

                if i < chars.len() && chars[i] == '(' {
                    i += 1;
                    let mut url_end = i;
                    while url_end < chars.len() && chars[url_end] != ')' {
                        url_end += 1;
                    }
                    let url: String = chars[i..url_end].iter().collect();
                    i = url_end + 1;
                    nodes.push(InlineNode::Image {
                        alt,
                        url,
                        title: None,
                    });
                }
                continue;
            }

            // Link ([text](url))
            if c == '[' {
                if !current_text.is_empty() {
                    nodes.push(InlineNode::Text(std::mem::take(&mut current_text)));
                }
                i += 1;
                let mut end = i;
                while end < chars.len() && chars[end] != ']' {
                    end += 1;
                }
                let text: String = chars[i..end].iter().collect();
                i = end + 1;

                if i < chars.len() && chars[i] == '(' {
                    i += 1;
                    let mut url_end = i;
                    while url_end < chars.len() && chars[url_end] != ')' {
                        url_end += 1;
                    }
                    let url: String = chars[i..url_end].iter().collect();
                    i = url_end + 1;
                    nodes.push(InlineNode::Link {
                        text: vec![InlineNode::Text(text)],
                        url,
                        title: None,
                    });
                } else {
                    current_text.push('[');
                    current_text.push_str(&text);
                    current_text.push(']');
                }
                continue;
            }

            current_text.push(c);
            i += 1;
        }

        if !current_text.is_empty() {
            nodes.push(InlineNode::Text(current_text));
        }

        Ok(nodes)
    }
