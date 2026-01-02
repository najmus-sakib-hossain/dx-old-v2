//! Human Format V3 Formatter
//!
//! Clean DX format - a hybrid better than TOML/YAML/INI/JSON for hand-edited configs.
//!
//! ## Key Features
//! - `=` for single scalar values
//! - `:` + `-` lines for arrays (no indentation required)
//! - `#` for comments (full-line and trailing)
//! - Nested sections like `[stack.js]`
//! - Quotes only when needed (spaces/special chars)
//!
//! ## Format Structure
//!
//! ```dx
//! # DX Project Configuration
//! name = dx
//! version = 0.0.1
//! title = "Enhanced Developing Experience"
//!
//! workspace:
//! - @/www
//! - @/backend
//!
//! editors:
//! - neovim
//! - vscode
//!
//! [forge]
//! repository = https://github.com/user/repo
//! container = none
//!
//! tools:
//! - cli
//! - docs
//!
//! [stack.js]
//! runtime = nodejs
//! bundler = bun
//! ```

use crate::llm::abbrev::AbbrevDict;
use crate::llm::types::{DxDocument, DxLlmValue, DxSection};
use std::collections::HashMap;

/// Configuration for Human Format V3 output
#[derive(Debug, Clone)]
pub struct HumanFormatV3Config {
    /// Minimum padding for keys (default: 0, no padding in new format)
    pub key_padding: usize,
    /// Use list format for arrays (`:` + `-` lines) vs inline (`|`)
    pub use_list_format: bool,
    /// Expand abbreviated keys to full names
    pub expand_keys: bool,
    /// Add trailing space after `=`
    pub space_around_equals: bool,
}

impl Default for HumanFormatV3Config {
    fn default() -> Self {
        Self {
            key_padding: 0,
            use_list_format: true,
            expand_keys: true,
            space_around_equals: true,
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

    pub fn with_list_format(mut self, use_list: bool) -> Self {
        self.use_list_format = use_list;
        self
    }

    /// Use table format for multi-row sections (like lint rules)
    pub fn for_tables() -> Self {
        Self {
            key_padding: 20,
            use_list_format: false,
            expand_keys: true,
            space_around_equals: true,
        }
    }
}

/// Human Format V3 Formatter - Clean DX format output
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
            sections.push(self.format_config(&doc.context));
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
    fn format_config(&self, context: &HashMap<String, DxLlmValue>) -> String {
        let mut lines: Vec<String> = Vec::new();
        let mut arrays: Vec<(String, &DxLlmValue)> = Vec::new();

        // Separate scalars from arrays
        let mut scalars: Vec<(String, &DxLlmValue)> = Vec::new();
        
        for (k, v) in context.iter() {
            let full_key = if self.config.expand_keys {
                self.expand_key(k)
            } else {
                k.clone()
            };
            
            if matches!(v, DxLlmValue::Arr(_)) && self.config.use_list_format {
                arrays.push((full_key, v));
            } else {
                scalars.push((full_key, v));
            }
        }

        scalars.sort_by(|a, b| a.0.cmp(&b.0));
        arrays.sort_by(|a, b| a.0.cmp(&b.0));

        // Format scalars
        for (key, value) in scalars {
            lines.push(self.format_scalar_line(&key, value));
        }

        // Format arrays with list syntax
        for (key, value) in arrays {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push(self.format_array_lines(&key, value));
        }

        lines.join("\n")
    }

    /// Format a scalar key-value line
    fn format_scalar_line(&self, key: &str, value: &DxLlmValue) -> String {
        let formatted_value = self.format_scalar_value(value);
        if self.config.space_around_equals {
            format!("{} = {}", key, formatted_value)
        } else {
            format!("{}={}", key, formatted_value)
        }
    }

    /// Format an array with list syntax (`:` + `-` lines)
    fn format_array_lines(&self, key: &str, value: &DxLlmValue) -> String {
        let mut lines = Vec::new();
        lines.push(format!("{}:", key));
        
        if let DxLlmValue::Arr(items) = value {
            for item in items {
                let item_str = self.format_scalar_value(item);
                lines.push(format!("- {}", item_str));
            }
        }
        
        lines.join("\n")
    }

    /// Format references as [stack] section
    fn format_references(&self, refs: &HashMap<String, String>) -> String {
        let mut lines: Vec<String> = Vec::new();
        lines.push("[stack]".to_string());

        let mut entries: Vec<_> = refs.iter().collect();
        entries.sort_by(|a, b| a.0.cmp(b.0));

        for (key, value) in entries {
            lines.push(format!("{} = {}", key, value));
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
        let section_name = self.section_id_to_name(id);

        // Check for nested sections (like stack.js, stack.python)
        if let Some(nested_name) = self.detect_nested_section(id, section) {
            return self.format_nested_section(&nested_name, section);
        }

        // Check if this is a multi-row table section (like rules)
        if section.rows.len() > 1 && !self.config.use_list_format {
            return self.format_table_section(id, section, refs);
        }

        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("[{}]", section_name));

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

        if section.rows.len() == 1 {
            let row = &section.rows[0];
            let mut scalars: Vec<(String, &DxLlmValue)> = Vec::new();
            let mut arrays: Vec<(String, &DxLlmValue)> = Vec::new();

            for (i, key) in expanded_schema.iter().enumerate() {
                if i < row.len() {
                    // Skip 'name' field if it matches section name
                    if key == "name" {
                        if let DxLlmValue::Str(s) = &row[i] {
                            if s == &section_name || s == &id.to_string() {
                                continue;
                            }
                        }
                    }
                    
                    if matches!(&row[i], DxLlmValue::Arr(_)) && self.config.use_list_format {
                        arrays.push((key.clone(), &row[i]));
                    } else {
                        scalars.push((key.clone(), &row[i]));
                    }
                }
            }

            // Format scalars first
            for (key, value) in scalars {
                lines.push(self.format_scalar_line(&key, value));
            }

            // Format arrays with list syntax
            for (key, value) in arrays {
                lines.push(String::new());
                lines.push(self.format_array_lines(&key, value));
            }
        } else if section.rows.len() > 1 {
            // Multiple rows with list format
            for row in &section.rows {
                if !row.is_empty() {
                    let row_key = self.format_cell_value(&row[0]);
                    let row_values: Vec<String> = row.iter()
                        .skip(1)
                        .map(|v| self.format_scalar_value(v))
                        .collect();
                    
                    if row_values.is_empty() {
                        lines.push(format!("- {}", row_key));
                    } else {
                        lines.push(format!("{} = {}", row_key, row_values.join(" | ")));
                    }
                }
            }
        }

        lines.join("\n")
    }

    /// Format a table section (multi-row with pipe separators)
    fn format_table_section(
        &self,
        id: char,
        section: &DxSection,
        _refs: &HashMap<String, String>,
    ) -> String {
        let mut lines: Vec<String> = Vec::new();
        let section_name = self.section_id_to_name(id);
        lines.push(format!("[{}]", section_name));

        // Calculate column widths for alignment
        let num_cols = section.schema.len();
        let mut col_widths: Vec<usize> = vec![0; num_cols];

        for row in &section.rows {
            for (i, value) in row.iter().enumerate() {
                if i < col_widths.len() {
                    let cell = self.format_cell_value(value);
                    col_widths[i] = col_widths[i].max(cell.len());
                }
            }
        }

        // Calculate max key width (first column)
        let max_key_len = section
            .rows
            .iter()
            .filter_map(|row| row.first())
            .map(|v| self.format_cell_value(v).len())
            .max()
            .unwrap_or(0)
            .max(self.config.key_padding);

        for row in &section.rows {
            if !row.is_empty() {
                let row_key = self.format_cell_value(&row[0]);
                let key_padding = " ".repeat(max_key_len - row_key.len());

                let mut values: Vec<String> = Vec::new();
                for (i, value) in row.iter().skip(1).enumerate() {
                    let cell = self.format_cell_value(value);
                    let col_idx = i + 1;
                    let width = col_widths.get(col_idx).copied().unwrap_or(cell.len());
                    let cell_padding = " ".repeat(width.saturating_sub(cell.len()));
                    values.push(format!("{}{}", cell, cell_padding));
                }

                lines.push(format!("{}{} = {}", row_key, key_padding, values.join(" | ")));
            }
        }

        lines.join("\n")
    }

    /// Detect if section should be formatted as nested (e.g., [stack.js])
    fn detect_nested_section(&self, id: char, section: &DxSection) -> Option<String> {
        // Check for language-specific stack sections
        match id {
            'j' => {
                if section.schema.iter().any(|s| 
                    s.contains("runtime") || s.contains("bundler") || s.contains("framework")
                ) {
                    return Some("stack.js".to_string());
                }
            }
            'p' => {
                if section.schema.iter().any(|s| 
                    s.contains("runtime") || s.contains("framework")
                ) {
                    return Some("stack.python".to_string());
                }
            }
            _ => {}
        }
        None
    }

    /// Format a nested section like [stack.js]
    fn format_nested_section(&self, name: &str, section: &DxSection) -> String {
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("[{}]", name));

        let expanded_schema: Vec<String> = section
            .schema
            .iter()
            .map(|col| {
                // Strip prefix like "dependencies_" for nested sections
                let col = col.strip_prefix("dependencies_").unwrap_or(col);
                if self.config.expand_keys {
                    self.expand_key(col)
                } else {
                    col.to_string()
                }
            })
            .collect();

        if let Some(row) = section.rows.first() {
            for (i, key) in expanded_schema.iter().enumerate() {
                if i < row.len() {
                    lines.push(self.format_scalar_line(key, &row[i]));
                }
            }
        }

        lines.join("\n")
    }

    /// Format cell value for display (used in tables)
    fn format_cell_value(&self, value: &DxLlmValue) -> String {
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
            DxLlmValue::Ref(key) => format!("^{}", key),
            DxLlmValue::Arr(items) => {
                let formatted: Vec<String> = items
                    .iter()
                    .map(|item| self.format_cell_value(item))
                    .collect();
                formatted.join(", ")
            }
        }
    }

    /// Format a scalar value
    fn format_scalar_value(&self, value: &DxLlmValue) -> String {
        match value {
            DxLlmValue::Str(s) => {
                // Don't quote URLs
                if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("@/") {
                    return s.clone();
                }
                // Quote strings with spaces or special characters that could break parsing
                if s.contains(' ') || s.contains('#') || s.contains('=') {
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
            DxLlmValue::Null => "none".to_string(),
            DxLlmValue::Ref(key) => format!("^{}", key),
            DxLlmValue::Arr(items) => {
                // Inline array format with pipe separator
                let formatted: Vec<String> = items
                    .iter()
                    .map(|item| self.format_scalar_value(item))
                    .collect();
                formatted.join(" | ")
            }
        }
    }

    fn expand_key(&self, key: &str) -> String {
        self.abbrev.expand(key, "")
    }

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
    fn test_format_scalar_values() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.context.insert("nm".to_string(), DxLlmValue::Str("dx".to_string()));
        doc.context.insert("v".to_string(), DxLlmValue::Str("0.0.1".to_string()));
        let output = formatter.format(&doc);
        
        assert!(output.contains("name = dx"));
        assert!(output.contains("version = 0.0.1"));
        assert!(!output.contains("[config]")); // No config header
    }

    #[test]
    fn test_format_array_with_list_syntax() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.context.insert("ed".to_string(), DxLlmValue::Arr(vec![
            DxLlmValue::Str("neovim".to_string()),
            DxLlmValue::Str("vscode".to_string()),
        ]));
        let output = formatter.format(&doc);
        
        assert!(output.contains("editor:"), "Output should contain 'editor:': {}", output);
        assert!(output.contains("- neovim"));
        assert!(output.contains("- vscode"));
    }

    #[test]
    fn test_format_quoted_strings() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.context.insert("tt".to_string(), DxLlmValue::Str("Enhanced Developing Experience".to_string()));
        let output = formatter.format(&doc);
        
        assert!(output.contains("title = \"Enhanced Developing Experience\""));
    }

    #[test]
    fn test_format_section_with_arrays() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        
        let mut section = DxSection::new(vec![
            "repository".to_string(),
            "tools".to_string(),
        ]);
        section.rows.push(vec![
            DxLlmValue::Str("https://github.com/user/repo".to_string()),
            DxLlmValue::Arr(vec![
                DxLlmValue::Str("cli".to_string()),
                DxLlmValue::Str("docs".to_string()),
            ]),
        ]);
        doc.sections.insert('f', section);
        
        let output = formatter.format(&doc);
        assert!(output.contains("[forge]"));
        assert!(output.contains("repository = https://github.com/user/repo"));
        assert!(output.contains("tools:"));
        assert!(output.contains("- cli"));
        assert!(output.contains("- docs"));
    }

    #[test]
    fn test_format_references_as_stack() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        doc.refs.insert("S".to_string(), "suspicious".to_string());
        doc.refs.insert("W".to_string(), "warn".to_string());
        let output = formatter.format(&doc);
        
        assert!(output.contains("[stack]"));
        assert!(output.contains("S = suspicious"));
        assert!(output.contains("W = warn"));
    }

    #[test]
    fn test_format_table_section() {
        let config = HumanFormatV3Config::for_tables();
        let formatter = HumanFormatterV3::with_config(config);
        let mut doc = DxDocument::new();
        
        let mut section = DxSection::new(vec![
            "id".to_string(),
            "name".to_string(),
            "category".to_string(),
        ]);
        section.rows.push(vec![
            DxLlmValue::Num(1.0),
            DxLlmValue::Str("no-console".to_string()),
            DxLlmValue::Ref("S".to_string()),
        ]);
        section.rows.push(vec![
            DxLlmValue::Num(2.0),
            DxLlmValue::Str("no-eval".to_string()),
            DxLlmValue::Ref("X".to_string()),
        ]);
        doc.sections.insert('r', section);
        
        let output = formatter.format(&doc);
        assert!(output.contains("[rules]"));
        assert!(output.contains("1"));
        assert!(output.contains("no-console"));
        assert!(output.contains("^S"));
        assert!(output.contains(" | ")); // Pipe separator for tables
    }

    #[test]
    fn test_null_value_as_none() {
        let formatter = HumanFormatterV3::new();
        let mut doc = DxDocument::new();
        
        let mut section = DxSection::new(vec!["container".to_string()]);
        section.rows.push(vec![DxLlmValue::Null]);
        doc.sections.insert('f', section);
        
        let output = formatter.format(&doc);
        assert!(output.contains("container = none"));
    }
}
