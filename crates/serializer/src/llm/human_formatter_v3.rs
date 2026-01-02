//! Human Format V3 Formatter
//!
//! Clean TOML-like format with auto-formatted tables for multi-row sections.
//! Matches the TypeScript humanFormatterV3.ts output.
//!
//! ## Format Structure
//!
//! ```text
//! name                 = value
//! version              = 0.1.0
//!
//! [section]
//! key                  = value
//!
//! [rules]
//! ┌────┬──────────┬──────────┬──────────┐
//! │ id │ name     │ category │ severity │
//! ├────┼──────────┼──────────┼──────────┤
//! │ 1  │ no-eval  │ security │ error    │
//! └────┴──────────┴──────────┴──────────┘
//! ```

use crate::llm::abbrev::AbbrevDict;
use crate::llm::types::{DxDocument, DxLlmValue, DxSection};
use std::collections::HashMap;

/// Configuration for Human Format V3 output
#[derive(Debug, Clone)]
pub struct HumanFormatV3Config {
    /// Minimum padding for keys (default: 20)
    pub key_padding: usize,
    /// Separator for arrays (default: " | ")
    pub array_separator: String,
    /// Expand abbreviated keys to full names
    pub expand_keys: bool,
    /// Use Unicode tables for multi-row sections
    pub use_tables: bool,
}

impl Default for HumanFormatV3Config {
    fn default() -> Self {
        Self {
            key_padding: 20,
            array_separator: " | ".to_string(),
            expand_keys: true,
            use_tables: true,
        }
    }
}

impl HumanFormatV3Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_key_padding(mut self, padding: usize) -> Self {
        self.key_padding = padding;
        self
    }

    pub fn with_expand_keys(mut self, expand: bool) -> Self {
        self.expand_keys = expand;
        self
    }

    pub fn with_tables(mut self, use_tables: bool) -> Self {
        self.use_tables = use_tables;
        self
    }
}

/// Human Format V3 Formatter - Clean TOML-like output with auto tables
pub struct HumanFormatterV3 {
    config: HumanFormatV3Config,
    abbrev: AbbrevDict,
}

impl HumanFormatterV3 {
    pub fn new() -> Self {
        Self {
            config: HumanFormatV3Config::default(),
            abbrev: AbbrevDict::new(),
        }
    }

    pub fn with_config(config: HumanFormatV3Config) -> Self {
        Self {
            config,
            abbrev: AbbrevDict::new(),
        }
    }

    /// Format DxDocument to Human Format V3 string
    pub fn format(&self, doc: &DxDocument) -> String {
        let mut sections: Vec<String> = Vec::new();

        // Config section (no header) - always first
        if !doc.context.is_empty() {
            sections.push(self.format_config(&doc.context, &doc.refs));
        }

        // References as [stack] section
        if !doc.refs.is_empty() {
            if !sections.is_empty() {
                sections.push(String::new());
            }
            sections.push(self.format_references(&doc.refs));
        }

        // Data sections
        let mut section_ids: Vec<_> = doc.sections.keys().collect();
        section_ids.sort();
        for id in section_ids {
            if let Some(section) = doc.sections.get(id) {
                if !sections.is_empty() {
                    sections.push(String::new());
                }
                sections.push(self.format_data_section(*id, section, &doc.refs));
            }
        }

        sections.join("\n")
    }

    /// Format config section as key-value pairs (no [config] header)
    fn format_config(
        &self,
        context: &HashMap<String, DxLlmValue>,
        refs: &HashMap<String, String>,
    ) -> String {
        let mut lines: Vec<String> = Vec::new();

        // Get all entries and calculate max key length
        let mut entries: Vec<(String, &DxLlmValue)> = context
            .iter()
            .map(|(k, v)| {
                let full_key = if self.config.expand_keys {
                    self.expand_key(k)
                } else {
                    k.clone()
                };
                (full_key, v)
            })
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));

        let max_key_len = entries
            .iter()
            .map(|(k, _)| k.len())
            .max()
            .unwrap_or(0)
            .max(self.config.key_padding);

        for (key, value) in entries {
            let padding = " ".repeat(max_key_len - key.len());
            let formatted_value = self.format_value(value, refs);
            lines.push(format!("{}{} = {}", key, padding, formatted_value));
        }

        lines.join("\n")
    }

    /// Format references as [stack] section
    fn format_references(&self, refs: &HashMap<String, String>) -> String {
        let mut lines: Vec<String> = Vec::new();
        lines.push("[stack]".to_string());

        let mut entries: Vec<_> = refs.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));

        let max_key_len = entries
            .iter()
            .map(|(k, _)| k.len())
            .max()
            .unwrap_or(0)
            .max(self.config.key_padding);

        for (key, value) in entries {
            let padding = " ".repeat(max_key_len - key.len());
            lines.push(format!("{}{} = {}", key, padding, value));
        }

        lines.join("\n")
    }

    /// Format a data section
    fn format_data_section(
        &self,
        id: char,
        section: &DxSection,
        refs: &HashMap<String, String>,
    ) -> String {
        let mut lines: Vec<String> = Vec::new();
        let section_name = self.section_id_to_name(id);

        // Expand schema keys
        let expanded_schema: Vec<String> = section
            .schema
            .iter()
            .map(|col| {
                if self.config.expand_keys {
                    self.expand_key(col)
                } else {
                    col.clone()
                }
            })
            .collect();

        lines.push(format!("[{}]", section_name));

        if section.rows.len() == 1 {
            // Single row: vertical key-value pairs
            let row = &section.rows[0];

            // Filter out 'name' field if redundant
            let mut entries: Vec<(String, &DxLlmValue)> = Vec::new();
            for (i, key) in expanded_schema.iter().enumerate() {
                if i < row.len() {
                    // Skip 'name' if it matches section name
                    if key == "name" {
                        if let DxLlmValue::Str(s) = &row[i] {
                            if s == &section_name || s == &id.to_string() {
                                continue;
                            }
                        }
                    }
                    entries.push((key.clone(), &row[i]));
                }
            }

            let max_key_len = entries
                .iter()
                .map(|(k, _)| k.len())
                .max()
                .unwrap_or(0)
                .max(self.config.key_padding);

            for (key, value) in entries {
                let padding = " ".repeat(max_key_len - key.len());
                let formatted_value = self.format_value(value, refs);
                lines.push(format!("{}{} = {}", key, padding, formatted_value));
            }
        } else if self.config.use_tables {
            // Multiple rows: use Unicode table
            lines.push(self.build_unicode_table(section, &expanded_schema, refs));
        } else {
            // Multiple rows without tables: first column as key
            let max_key_len = section
                .rows
                .iter()
                .filter_map(|row| row.first())
                .map(|v| self.format_simple_value(v).len())
                .max()
                .unwrap_or(0)
                .max(self.config.key_padding);

            for row in &section.rows {
                if !row.is_empty() {
                    let row_name = self.format_simple_value(&row[0]);
                    let row_values: Vec<String> = row
                        .iter()
                        .skip(1)
                        .map(|v| self.format_value(v, refs))
                        .collect();
                    let padding = " ".repeat(max_key_len - row_name.len());
                    lines.push(format!(
                        "{}{} = {}",
                        row_name,
                        padding,
                        row_values.join(&self.config.array_separator)
                    ));
                }
            }
        }

        lines.join("\n")
    }


    /// Build Unicode box-drawn table for multi-row sections
    fn build_unicode_table(
        &self,
        section: &DxSection,
        expanded_schema: &[String],
        refs: &HashMap<String, String>,
    ) -> String {
        let mut output = String::new();

        // Maximum column width to prevent overly wide tables
        const MAX_COL_WIDTH: usize = 30;

        // Calculate column widths
        let mut col_widths: Vec<usize> = expanded_schema
            .iter()
            .map(|col| col.chars().count())
            .collect();

        // Check row values for wider content
        for row in &section.rows {
            for (i, value) in row.iter().enumerate() {
                if i < col_widths.len() {
                    let cell_width = self.format_cell_value(value, refs).chars().count();
                    col_widths[i] = col_widths[i].max(cell_width);
                }
            }
        }

        // Ensure minimum width of 3 and maximum of MAX_COL_WIDTH
        let col_widths: Vec<usize> = col_widths
            .iter()
            .map(|w| (*w).max(3).min(MAX_COL_WIDTH))
            .collect();

        // Top border: ┌──────┬──────┬──────┐
        output.push('┌');
        for (i, width) in col_widths.iter().enumerate() {
            output.push_str(&"─".repeat(*width + 2));
            if i < col_widths.len() - 1 {
                output.push('┬');
            }
        }
        output.push_str("┐\n");

        // Header row: │ Col1 │ Col2 │ Col3 │
        output.push('│');
        for (i, col) in expanded_schema.iter().enumerate() {
            let width = col_widths[i];
            let display = truncate_str(col, width);
            let padding = width - display.chars().count();
            output.push_str(&format!(" {}{} │", display, " ".repeat(padding)));
        }
        output.push('\n');

        // Header separator: ├──────┼──────┼──────┤
        output.push('├');
        for (i, width) in col_widths.iter().enumerate() {
            output.push_str(&"─".repeat(*width + 2));
            if i < col_widths.len() - 1 {
                output.push('┼');
            }
        }
        output.push_str("┤\n");

        // Data rows
        for row in &section.rows {
            output.push('│');
            for (i, value) in row.iter().enumerate() {
                let cell = self.format_cell_value(value, refs);
                let width = col_widths.get(i).copied().unwrap_or(3);
                let display = truncate_str(&cell, width);
                let cell_len = display.chars().count();
                let padding = width.saturating_sub(cell_len);

                // Right-align numbers, center booleans, left-align strings
                match value {
                    DxLlmValue::Num(_) => {
                        output.push_str(&format!(" {}{} │", " ".repeat(padding), display));
                    }
                    DxLlmValue::Bool(_) | DxLlmValue::Null => {
                        let left_pad = padding / 2;
                        let right_pad = padding - left_pad;
                        output.push_str(&format!(
                            " {}{}{} │",
                            " ".repeat(left_pad),
                            display,
                            " ".repeat(right_pad)
                        ));
                    }
                    _ => {
                        output.push_str(&format!(" {}{} │", display, " ".repeat(padding)));
                    }
                }
            }
            output.push('\n');
        }

        // Bottom border: └──────┴──────┴──────┘
        output.push('└');
        for (i, width) in col_widths.iter().enumerate() {
            output.push_str(&"─".repeat(*width + 2));
            if i < col_widths.len() - 1 {
                output.push('┴');
            }
        }
        output.push('┘');

        output
    }

    /// Format cell value for table display
    fn format_cell_value(&self, value: &DxLlmValue, _refs: &HashMap<String, String>) -> String {
        match value {
            DxLlmValue::Bool(true) => "✓".to_string(),
            DxLlmValue::Bool(false) => "✗".to_string(),
            DxLlmValue::Null => "—".to_string(),
            DxLlmValue::Str(s) => s.clone(),
            DxLlmValue::Num(n) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{}", n)
                }
            }
            DxLlmValue::Ref(key) => {
                // Keep reference notation for all refs (^S, ^W, ^D/no-console, etc.)
                // This keeps the table compact and references are defined in [stack]
                format!("^{}", key)
            }
            DxLlmValue::Arr(items) => {
                let formatted: Vec<String> = items
                    .iter()
                    .map(|item| self.format_cell_value(item, _refs))
                    .collect();
                formatted.join(", ")
            }
        }
    }

    /// Format a value for output (key-value pairs)
    fn format_value(&self, value: &DxLlmValue, refs: &HashMap<String, String>) -> String {
        match value {
            DxLlmValue::Str(s) => {
                // Quote strings with spaces
                if s.contains(' ') {
                    format!("\"{}\"", s)
                } else {
                    s.clone()
                }
            }
            DxLlmValue::Num(n) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{}", n)
                }
            }
            DxLlmValue::Bool(b) => if *b { "true" } else { "false" }.to_string(),
            DxLlmValue::Null => "-".to_string(),
            DxLlmValue::Ref(key) => {
                // Keep reference notation
                format!("^{}", key)
            }
            DxLlmValue::Arr(items) => {
                let formatted: Vec<String> = items
                    .iter()
                    .map(|item| self.format_value(item, refs))
                    .collect();
                formatted.join(&self.config.array_separator)
            }
        }
    }

    /// Format a simple value (no quoting)
    fn format_simple_value(&self, value: &DxLlmValue) -> String {
        match value {
            DxLlmValue::Str(s) => s.clone(),
            DxLlmValue::Num(n) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{}", n)
                }
            }
            DxLlmValue::Bool(b) => if *b { "true" } else { "false" }.to_string(),
            DxLlmValue::Null => "-".to_string(),
            DxLlmValue::Ref(key) => format!("^{}", key),
            DxLlmValue::Arr(items) => {
                let formatted: Vec<String> = items
                    .iter()
                    .map(|item| self.format_simple_value(item))
                    .collect();
                formatted.join(" | ")
            }
        }
    }

    /// Expand a key - if not in dictionary, return as-is (full key)
    fn expand_key(&self, key: &str) -> String {
        let expanded = self.abbrev.expand(key, "");
        // If expansion returns the same value, it's not in dictionary - use as-is
        expanded
    }

    /// Convert section ID to human-readable name
    fn section_id_to_name(&self, id: char) -> String {
        match id {
            'c' => "config".to_string(),
            'f' => "forge".to_string(),
            'k' => "stack".to_string(),
            'y' => "style".to_string(),
            'u' => "ui".to_string(),
            'm' => "media".to_string(),
            'i' => "i18n".to_string(),
            'o' => "icon".to_string(),
            't' => "font".to_string(),
            'd' => "driven".to_string(),
            'g' => "generator".to_string(),
            's' => "scripts".to_string(),
            'x' => "dependencies".to_string(),
            'j' => "js".to_string(),
            'p' => "python".to_string(),
            'r' => "rules".to_string(),
            _ => format!("section_{}", id),
        }
    }

    pub fn config(&self) -> &HumanFormatV3Config {
        &self.config
    }
}

impl Default for HumanFormatterV3 {
    fn default() -> Self {
        Self::new()
    }
}

/// Truncate a string to max_len characters, adding "…" if truncated
fn truncate_str(s: &str, max_len: usize) -> String {
    let char_count = s.chars().count();
    if char_count <= max_len {
        s.to_string()
    } else if max_len <= 1 {
        "…".to_string()
    } else {
        let truncated: String = s.chars().take(max_len - 1).collect();
        format!("{}…", truncated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::types::DxSection;

    #[test]
    fn test_format_empty_document() {
        let formatter = HumanFormatterV3::new();
        let doc = DxDocument::new();
        let output = formatter.format(&doc);
        assert!(output.is_empty());
    }

    #[test]
    fn test_format_config_no_header() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.context.insert("nm".to_string(), DxLlmValue::Str("Test".to_string()));

        let output = formatter.format(&doc);
        // Should NOT have [config] header
        assert!(!output.contains("[config]"));
        // Should have expanded key
        assert!(output.contains("name"));
        assert!(output.contains("= Test"));
    }

    #[test]
    fn test_format_multi_row_with_table() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();

        let mut section = DxSection::new(vec!["id".to_string(), "name".to_string()]);
        section.rows.push(vec![
            DxLlmValue::Num(1.0),
            DxLlmValue::Str("Alpha".to_string()),
        ]);
        section.rows.push(vec![
            DxLlmValue::Num(2.0),
            DxLlmValue::Str("Beta".to_string()),
        ]);
        doc.sections.insert('d', section);

        let output = formatter.format(&doc);
        // Should have Unicode table characters
        assert!(output.contains("┌"));
        assert!(output.contains("┐"));
        assert!(output.contains("│"));
        assert!(output.contains("─"));
    }

    #[test]
    fn test_format_single_row_no_table() {
        let config = HumanFormatV3Config::new();
        let formatter = HumanFormatterV3::with_config(config);
        let mut doc = DxDocument::new();

        let mut section = DxSection::new(vec!["id".to_string(), "name".to_string()]);
        section.rows.push(vec![
            DxLlmValue::Num(1.0),
            DxLlmValue::Str("Alpha".to_string()),
        ]);
        doc.sections.insert('d', section);

        let output = formatter.format(&doc);
        // Single row should NOT have table
        assert!(!output.contains("┌"));
        // Should have key-value format
        assert!(output.contains("= "));
    }

    #[test]
    fn test_format_key_alignment() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.context.insert("nm".to_string(), DxLlmValue::Str("Test".to_string()));
        doc.context.insert("v".to_string(), DxLlmValue::Str("1.0".to_string()));

        let output = formatter.format(&doc);
        // All = should be aligned
        let lines: Vec<&str> = output.lines().filter(|l| l.contains('=')).collect();
        let positions: Vec<usize> = lines.iter().map(|l| l.find('=').unwrap()).collect();
        assert!(positions.iter().all(|&p| p == positions[0]));
    }

    #[test]
    fn test_format_references_as_stack() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.refs.insert("A".to_string(), "value_a".to_string());

        let output = formatter.format(&doc);
        assert!(output.contains("[stack]"));
        assert!(output.contains("A"));
        assert!(output.contains("value_a"));
    }

    #[test]
    fn test_format_boolean_symbols() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();

        let mut section = DxSection::new(vec!["id".to_string(), "active".to_string()]);
        section.rows.push(vec![DxLlmValue::Num(1.0), DxLlmValue::Bool(true)]);
        section.rows.push(vec![DxLlmValue::Num(2.0), DxLlmValue::Bool(false)]);
        doc.sections.insert('d', section);

        let output = formatter.format(&doc);
        assert!(output.contains("✓"));
        assert!(output.contains("✗"));
    }

    #[test]
    fn test_format_null_symbol() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();

        let mut section = DxSection::new(vec!["id".to_string(), "value".to_string()]);
        section.rows.push(vec![DxLlmValue::Num(1.0), DxLlmValue::Null]);
        section.rows.push(vec![DxLlmValue::Num(2.0), DxLlmValue::Str("test".to_string())]);
        doc.sections.insert('d', section);

        let output = formatter.format(&doc);
        assert!(output.contains("—"));
    }

    #[test]
    fn test_format_reference_kept_as_notation() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.refs.insert("S".to_string(), "suspicious".to_string());

        let mut section = DxSection::new(vec!["id".to_string(), "category".to_string()]);
        section.rows.push(vec![DxLlmValue::Num(1.0), DxLlmValue::Ref("S".to_string())]);
        section.rows.push(vec![DxLlmValue::Num(2.0), DxLlmValue::Ref("S".to_string())]);
        doc.sections.insert('r', section);

        let output = formatter.format(&doc);
        // Simple references should be kept as ^S notation
        assert!(output.contains("^S"));
    }

    #[test]
    fn test_format_compound_reference_kept_as_notation() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.refs.insert("D".to_string(), "https://dx.dev/rules".to_string());

        let mut section = DxSection::new(vec!["id".to_string(), "docs".to_string()]);
        section.rows.push(vec![DxLlmValue::Num(1.0), DxLlmValue::Ref("D/no-console".to_string())]);
        section.rows.push(vec![DxLlmValue::Num(2.0), DxLlmValue::Ref("D/no-eval".to_string())]);
        doc.sections.insert('r', section);

        let output = formatter.format(&doc);
        // Compound references should be kept as notation to keep table compact
        assert!(output.contains("^D/no-console"));
        assert!(output.contains("^D/no-eval"));
    }

    #[test]
    fn test_full_keys_preserved() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        // Use a key that's NOT in the abbreviation dictionary
        doc.context.insert("custom_key".to_string(), DxLlmValue::Str("value".to_string()));

        let output = formatter.format(&doc);
        // Full key should be preserved as-is
        assert!(output.contains("custom_key"));
    }
}
