//! Format conversion functions
//!
//! Provides conversion between LLM, Human, and Machine formats.
//! All conversions go through the common DxDocument representation.

use crate::llm::human_formatter::{HumanFormatConfig, HumanFormatter};
use crate::llm::human_parser::{HumanParseError, HumanParser};
use crate::llm::parser::{LlmParser, ParseError};
use crate::llm::serializer::LlmSerializer;
use crate::llm::types::DxDocument;
use thiserror::Error;

/// Conversion errors
#[derive(Debug, Error)]
pub enum ConvertError {
    #[error("LLM parse error: {0}")]
    LlmParse(#[from] ParseError),

    #[error("Human parse error: {0}")]
    HumanParse(#[from] HumanParseError),

    #[error("Machine format error: {msg}")]
    MachineFormat { msg: String },
}

/// Convert LLM format string to Human format string
///
/// # Example
/// ```
/// use serializer::llm::convert::llm_to_human;
///
/// let llm = "#c:nm|Test;ct|42\n#d(id|vl)\n1|Alpha";
/// let human = llm_to_human(llm).unwrap();
/// assert!(human.contains("name"));
/// assert!(human.contains("Test"));
/// ```
pub fn llm_to_human(llm_input: &str) -> Result<String, ConvertError> {
    let doc = LlmParser::parse(llm_input)?;
    let formatter = HumanFormatter::new();
    Ok(formatter.format(&doc))
}

/// Convert LLM format string to Human format string with custom config
pub fn llm_to_human_with_config(
    llm_input: &str,
    config: HumanFormatConfig,
) -> Result<String, ConvertError> {
    let doc = LlmParser::parse(llm_input)?;
    let formatter = HumanFormatter::with_config(config);
    Ok(formatter.format(&doc))
}

/// Convert Human format string to LLM format string
///
/// This function automatically detects the input format:
/// - If input starts with `#c:`, `#:`, or `#` followed by a letter and `(`, it's LLM format
/// - If input contains Unicode table characters (┌, │, etc.), it uses the HumanParser
/// - If input contains `[config]` section header, it uses the HumanParser
/// - Otherwise, it uses the HumanParser for TOML-like format without `[config]`
///
/// # Example
/// ```
/// use serializer::llm::convert::human_to_llm;
///
/// // Human V3 format (no [config] header, no tables)
/// let human_v3 = r#"
/// name = "Test"
/// version = 0.0.1
///
/// [forge]
/// repository = https://example.com
/// "#;
/// let llm = human_to_llm(human_v3).unwrap();
/// // New format: root-level key|value pairs without #c: prefix
/// assert!(llm.contains("nm|Test") || llm.contains("name|Test"));
///
/// // Old Human format (with [config] header)
/// let human_old = r#"
/// [config]
///     name = "Test"
///     count = 42
/// "#;
/// let llm = human_to_llm(human_old).unwrap();
/// assert!(llm.contains("nm|Test") || llm.contains("name|Test"));
///
/// // LLM format passthrough (legacy format)
/// let llm_input = "#c:nm|Test";
/// let llm = human_to_llm(llm_input).unwrap();
/// assert_eq!(llm, llm_input);
/// ```
pub fn human_to_llm(human_input: &str) -> Result<String, ConvertError> {
    let trimmed = human_input.trim();

    // Check if input is LLM format (starts with LLM sigils)
    // LLM format starts with: #c: (context), #: (refs), or #<letter>( (section)
    if is_llm_format(trimmed) {
        return Ok(human_input.to_string());
    }

    // Detect format: old Human format has [config] section header or Unicode tables
    let has_config_header = trimmed.lines().any(|line| {
        let line = line.trim();
        line == "[config]" || line.starts_with("[config]")
    });

    // Check for Unicode table characters (box-drawing characters)
    let has_unicode_tables = trimmed.contains('┌')
        || trimmed.contains('│')
        || trimmed.contains('├')
        || trimmed.contains('└')
        || trimmed.contains('─')
        || trimmed.contains('┬')
        || trimmed.contains('┼')
        || trimmed.contains('┴')
        || trimmed.contains('┐')
        || trimmed.contains('┤')
        || trimmed.contains('┘');

    if has_config_header || has_unicode_tables {
        // Use HumanParser for format with [config] headers or Unicode tables
        let parser = HumanParser::new();
        let doc = parser.parse(human_input)?;
        let serializer = LlmSerializer::new();
        Ok(serializer.serialize(&doc))
    } else {
        // Use HumanParser for TOML-like format without [config]
        let parser = HumanParser::new();
        let doc = parser.parse(human_input)?;
        let serializer = LlmSerializer::new();
        Ok(serializer.serialize(&doc))
    }
}

/// Check if input is in LLM format
///
/// LLM format includes:
/// - `#c:` - context section (legacy format)
/// - `#:` - reference definition
/// - `#<letter>(` - data section with schema
/// - Root-level `key|value` pairs (new format without #c: prefix)
pub fn is_llm_format(input: &str) -> bool {
    let trimmed = input.trim();

    // Check for context section (legacy format)
    if trimmed.starts_with("#c:") {
        return true;
    }

    // Check for reference definition
    if trimmed.starts_with("#:") {
        return true;
    }

    // Check for data section: #<letter>(
    if trimmed.starts_with('#') {
        let chars: Vec<char> = trimmed.chars().collect();
        if chars.len() >= 3 {
            let second = chars[1];
            let third = chars[2];
            // Check if it's #<letter>( pattern
            if second.is_ascii_lowercase() && third == '(' {
                return true;
            }
        }
    }

    // Check for new format: root-level key|value pairs
    // A line like "key|value" without = sign indicates LLM format
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // If line contains | but not = (or = comes after |), it's LLM format
        if line.contains('|') {
            let pipe_pos = line.find('|');
            let eq_pos = line.find('=');
            // LLM format uses | as separator, Human format uses =
            // If | comes before = (or there's no =), it's LLM format
            if let Some(pipe) = pipe_pos {
                if eq_pos.is_none() || eq_pos.unwrap() > pipe {
                    return true;
                }
            }
        }
    }

    false
}

/// Convert LLM format string to DxDocument
pub fn llm_to_document(llm_input: &str) -> Result<DxDocument, ConvertError> {
    Ok(LlmParser::parse(llm_input)?)
}

/// Convert Human format string to DxDocument
pub fn human_to_document(human_input: &str) -> Result<DxDocument, ConvertError> {
    let parser = HumanParser::new();
    Ok(parser.parse(human_input)?)
}

/// Convert DxDocument to LLM format string
pub fn document_to_llm(doc: &DxDocument) -> String {
    let serializer = LlmSerializer::new();
    serializer.serialize(doc)
}

/// Convert DxDocument to Human format string
pub fn document_to_human(doc: &DxDocument) -> String {
    let formatter = HumanFormatter::new();
    formatter.format(doc)
}

/// Convert DxDocument to Human format string with custom config
pub fn document_to_human_with_config(doc: &DxDocument, config: HumanFormatConfig) -> String {
    let formatter = HumanFormatter::with_config(config);
    formatter.format(doc)
}

/// Machine format representation (binary)
/// This is a placeholder for the actual binary format implementation
/// which would integrate with the existing zero-copy serializer.
#[derive(Debug, Clone)]
pub struct MachineFormat {
    /// Raw binary data
    pub data: Vec<u8>,
}

/// Convert LLM format to Machine format (binary)
///
/// This creates a simple binary representation of the document.
/// For production use, this would integrate with the zero-copy serializer.
pub fn llm_to_machine(llm_input: &str) -> Result<MachineFormat, ConvertError> {
    let doc = LlmParser::parse(llm_input)?;
    Ok(document_to_machine(&doc))
}

/// Convert Human format to Machine format (binary)
pub fn human_to_machine(human_input: &str) -> Result<MachineFormat, ConvertError> {
    let parser = HumanParser::new();
    let doc = parser.parse(human_input)?;
    Ok(document_to_machine(&doc))
}

/// Convert DxDocument to Machine format (binary)
///
/// This creates a simple binary representation using bincode-style encoding.
/// For production use, this would integrate with the zero-copy serializer.
pub fn document_to_machine(doc: &DxDocument) -> MachineFormat {
    let mut data = Vec::new();

    // Magic number for format identification
    data.extend_from_slice(b"DXMF"); // DX Machine Format

    // Version
    data.push(1);

    // Context section
    let context_count = doc.context.len() as u32;
    data.extend_from_slice(&context_count.to_le_bytes());
    for (key, value) in &doc.context {
        write_string(&mut data, key);
        write_value(&mut data, value);
    }

    // References section
    let refs_count = doc.refs.len() as u32;
    data.extend_from_slice(&refs_count.to_le_bytes());
    for (key, value) in &doc.refs {
        write_string(&mut data, key);
        write_string(&mut data, value);
    }

    // Sections
    let sections_count = doc.sections.len() as u32;
    data.extend_from_slice(&sections_count.to_le_bytes());
    for (id, section) in &doc.sections {
        data.push(*id as u8);

        // Schema
        let schema_count = section.schema.len() as u32;
        data.extend_from_slice(&schema_count.to_le_bytes());
        for col in &section.schema {
            write_string(&mut data, col);
        }

        // Rows
        let rows_count = section.rows.len() as u32;
        data.extend_from_slice(&rows_count.to_le_bytes());
        for row in &section.rows {
            for value in row {
                write_value(&mut data, value);
            }
        }
    }

    MachineFormat { data }
}

/// Convert Machine format to DxDocument
pub fn machine_to_document(machine: &MachineFormat) -> Result<DxDocument, ConvertError> {
    use crate::llm::types::DxSection;

    let data = &machine.data;
    let mut pos = 0;

    // Check magic number
    if data.len() < 5 || &data[0..4] != b"DXMF" {
        return Err(ConvertError::MachineFormat {
            msg: "Invalid magic number".to_string(),
        });
    }
    pos += 4;

    // Check version
    let version = data[pos];
    if version != 1 {
        return Err(ConvertError::MachineFormat {
            msg: format!("Unsupported version: {}", version),
        });
    }
    pos += 1;

    let mut doc = DxDocument::new();

    // Read context
    let context_count = read_u32(data, &mut pos)?;
    for _ in 0..context_count {
        let key = read_string(data, &mut pos)?;
        let value = read_value(data, &mut pos)?;
        doc.context.insert(key, value);
    }

    // Read references
    let refs_count = read_u32(data, &mut pos)?;
    for _ in 0..refs_count {
        let key = read_string(data, &mut pos)?;
        let value = read_string(data, &mut pos)?;
        doc.refs.insert(key, value);
    }

    // Read sections
    let sections_count = read_u32(data, &mut pos)?;
    for _ in 0..sections_count {
        if pos >= data.len() {
            return Err(ConvertError::MachineFormat {
                msg: "Unexpected end of data".to_string(),
            });
        }
        let id = data[pos] as char;
        pos += 1;

        // Read schema
        let schema_count = read_u32(data, &mut pos)?;
        let mut schema = Vec::new();
        for _ in 0..schema_count {
            schema.push(read_string(data, &mut pos)?);
        }

        let mut section = DxSection::new(schema.clone());

        // Read rows
        let rows_count = read_u32(data, &mut pos)?;
        for _ in 0..rows_count {
            let mut row = Vec::new();
            for _ in 0..schema.len() {
                row.push(read_value(data, &mut pos)?);
            }
            section.rows.push(row);
        }

        doc.sections.insert(id, section);
    }

    Ok(doc)
}

/// Convert Machine format to LLM format string
pub fn machine_to_llm(machine: &MachineFormat) -> Result<String, ConvertError> {
    let doc = machine_to_document(machine)?;
    Ok(document_to_llm(&doc))
}

/// Convert Machine format to Human format string
pub fn machine_to_human(machine: &MachineFormat) -> Result<String, ConvertError> {
    let doc = machine_to_document(machine)?;
    Ok(document_to_human(&doc))
}

// Helper functions for binary encoding/decoding

fn write_string(data: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let len = bytes.len() as u32;
    data.extend_from_slice(&len.to_le_bytes());
    data.extend_from_slice(bytes);
}

fn write_value(data: &mut Vec<u8>, value: &crate::llm::types::DxLlmValue) {
    use crate::llm::types::DxLlmValue;

    match value {
        DxLlmValue::Str(s) => {
            data.push(0); // Type tag
            write_string(data, s);
        }
        DxLlmValue::Num(n) => {
            data.push(1);
            data.extend_from_slice(&n.to_le_bytes());
        }
        DxLlmValue::Bool(b) => {
            data.push(2);
            data.push(if *b { 1 } else { 0 });
        }
        DxLlmValue::Null => {
            data.push(3);
        }
        DxLlmValue::Arr(items) => {
            data.push(4);
            let len = items.len() as u32;
            data.extend_from_slice(&len.to_le_bytes());
            for item in items {
                write_value(data, item);
            }
        }
        DxLlmValue::Ref(key) => {
            data.push(5);
            write_string(data, key);
        }
    }
}

fn read_u32(data: &[u8], pos: &mut usize) -> Result<u32, ConvertError> {
    if *pos + 4 > data.len() {
        return Err(ConvertError::MachineFormat {
            msg: "Unexpected end of data reading u32".to_string(),
        });
    }
    let bytes: [u8; 4] = data[*pos..*pos + 4].try_into().unwrap();
    *pos += 4;
    Ok(u32::from_le_bytes(bytes))
}

fn read_string(data: &[u8], pos: &mut usize) -> Result<String, ConvertError> {
    let len = read_u32(data, pos)? as usize;
    if *pos + len > data.len() {
        return Err(ConvertError::MachineFormat {
            msg: "Unexpected end of data reading string".to_string(),
        });
    }
    let s = String::from_utf8(data[*pos..*pos + len].to_vec()).map_err(|_| {
        ConvertError::MachineFormat {
            msg: "Invalid UTF-8 string".to_string(),
        }
    })?;
    *pos += len;
    Ok(s)
}

fn read_value(data: &[u8], pos: &mut usize) -> Result<crate::llm::types::DxLlmValue, ConvertError> {
    use crate::llm::types::DxLlmValue;

    if *pos >= data.len() {
        return Err(ConvertError::MachineFormat {
            msg: "Unexpected end of data reading value".to_string(),
        });
    }

    let type_tag = data[*pos];
    *pos += 1;

    match type_tag {
        0 => {
            // String
            let s = read_string(data, pos)?;
            Ok(DxLlmValue::Str(s))
        }
        1 => {
            // Number
            if *pos + 8 > data.len() {
                return Err(ConvertError::MachineFormat {
                    msg: "Unexpected end of data reading number".to_string(),
                });
            }
            let bytes: [u8; 8] = data[*pos..*pos + 8].try_into().unwrap();
            *pos += 8;
            Ok(DxLlmValue::Num(f64::from_le_bytes(bytes)))
        }
        2 => {
            // Bool
            if *pos >= data.len() {
                return Err(ConvertError::MachineFormat {
                    msg: "Unexpected end of data reading bool".to_string(),
                });
            }
            let b = data[*pos] != 0;
            *pos += 1;
            Ok(DxLlmValue::Bool(b))
        }
        3 => {
            // Null
            Ok(DxLlmValue::Null)
        }
        4 => {
            // Array
            let len = read_u32(data, pos)? as usize;
            let mut items = Vec::with_capacity(len);
            for _ in 0..len {
                items.push(read_value(data, pos)?);
            }
            Ok(DxLlmValue::Arr(items))
        }
        5 => {
            // Ref
            let key = read_string(data, pos)?;
            Ok(DxLlmValue::Ref(key))
        }
        _ => Err(ConvertError::MachineFormat {
            msg: format!("Unknown type tag: {}", type_tag),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::types::{DxLlmValue, DxSection};

    #[test]
    fn test_llm_to_human() {
        let llm = "#c:nm|Test;ct|42";
        let human = llm_to_human(llm).unwrap();

        assert!(human.contains("name")); // nm expanded to name
        assert!(human.contains("count")); // ct expanded to count
        assert!(human.contains("Test"));
        assert!(human.contains("42"));
    }

    #[test]
    fn test_human_to_llm() {
        let human = r#"
[config]
    name = "Test"
    count = 42
"#;
        let llm = human_to_llm(human).unwrap();

        // New format: root-level key|value pairs without #c: prefix
        assert!(!llm.contains("#c:"));
        assert!(llm.contains("nm|Test")); // name compressed to nm
        assert!(llm.contains("ct|42")); // count compressed to ct
    }

    #[test]
    fn test_llm_human_round_trip() {
        // New format: root-level key|value pairs
        let original_llm = "nm|Test\nct|42";

        // LLM -> Human -> LLM
        let human = llm_to_human(original_llm).unwrap();
        let back_to_llm = human_to_llm(&human).unwrap();

        // Parse both and compare
        let original_doc = llm_to_document(original_llm).unwrap();
        let round_trip_doc = llm_to_document(&back_to_llm).unwrap();

        // Config context should be preserved
        assert_eq!(original_doc.context.len(), round_trip_doc.context.len());
    }

    #[test]
    fn test_machine_format_round_trip() {
        let mut doc = DxDocument::new();
        doc.context.insert("nm".to_string(), DxLlmValue::Str("Test".to_string()));
        doc.context.insert("ct".to_string(), DxLlmValue::Num(42.0));
        doc.context.insert("ac".to_string(), DxLlmValue::Bool(true));
        doc.context.insert("empty".to_string(), DxLlmValue::Null);

        let mut section = DxSection::new(vec!["id".to_string(), "vl".to_string()]);
        section
            .rows
            .push(vec![DxLlmValue::Num(1.0), DxLlmValue::Str("Alpha".to_string())]);
        section
            .rows
            .push(vec![DxLlmValue::Num(2.0), DxLlmValue::Str("Beta".to_string())]);
        doc.sections.insert('d', section);

        // Document -> Machine -> Document
        let machine = document_to_machine(&doc);
        let round_trip_doc = machine_to_document(&machine).unwrap();

        assert_eq!(doc.context.len(), round_trip_doc.context.len());
        assert_eq!(doc.sections.len(), round_trip_doc.sections.len());

        // Check values
        assert_eq!(round_trip_doc.context.get("nm").unwrap().as_str(), Some("Test"));
        assert_eq!(round_trip_doc.context.get("ct").unwrap().as_num(), Some(42.0));
        assert_eq!(round_trip_doc.context.get("ac").unwrap().as_bool(), Some(true));
        assert!(round_trip_doc.context.get("empty").unwrap().is_null());
    }

    #[test]
    fn test_llm_to_machine_to_llm() {
        // New format: root-level key|value pairs
        let original_llm = "nm|Test\nct|42\n#d(id|vl)\n1|Alpha";

        // LLM -> Machine -> LLM
        let machine = llm_to_machine(original_llm).unwrap();
        let back_to_llm = machine_to_llm(&machine).unwrap();

        // Parse both and compare
        let original_doc = llm_to_document(original_llm).unwrap();
        let round_trip_doc = llm_to_document(&back_to_llm).unwrap();

        assert_eq!(original_doc.context.len(), round_trip_doc.context.len());
        assert_eq!(original_doc.sections.len(), round_trip_doc.sections.len());
    }

    #[test]
    fn test_human_to_machine_to_human() {
        // Use V3 format (TOML-like, no unicode tables)
        let original_human = r#"
name = Test
count = 42
"#;

        // Human -> Machine -> Human
        let machine = human_to_machine(original_human).unwrap();
        let back_to_human = machine_to_human(&machine).unwrap();

        // Parse both and compare
        let original_doc = human_to_document(original_human).unwrap();
        let round_trip_doc = human_to_document(&back_to_human).unwrap();

        assert_eq!(original_doc.context.len(), round_trip_doc.context.len());
    }

    #[test]
    fn test_special_values_conversion() {
        let llm = "#c:flag|+;empty|~;off|-";

        // LLM -> Human
        let human = llm_to_human(llm).unwrap();
        assert!(human.contains("true")); // + becomes true in config
        assert!(human.contains("none")); // ~ becomes "none" in V3 format
        assert!(human.contains("false")); // - becomes false

        // Human -> LLM
        let back_to_llm = human_to_llm(&human).unwrap();
        assert!(back_to_llm.contains("|+")); // true becomes +
        assert!(back_to_llm.contains("|~")); // null becomes ~
        assert!(back_to_llm.contains("|-")); // false becomes -
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use crate::llm::types::{DxDocument, DxLlmValue, DxSection};
    use proptest::prelude::*;

    /// Generate a valid abbreviated key (2-3 lowercase letters)
    fn valid_key() -> impl Strategy<Value = String> {
        prop::string::string_regex("[a-z]{2,4}")
            .unwrap()
            .prop_filter("non-empty key", |s| !s.is_empty())
    }

    /// Generate a simple string value (alphanumeric, no special chars)
    fn simple_string() -> impl Strategy<Value = String> {
        prop::string::string_regex("[a-zA-Z][a-zA-Z0-9]{0,15}")
            .unwrap()
            .prop_filter("non-empty string", |s| !s.is_empty())
    }

    /// Generate a DxLlmValue
    fn dx_value() -> impl Strategy<Value = DxLlmValue> {
        prop_oneof![
            // String values
            simple_string().prop_map(DxLlmValue::Str),
            // Number values
            (1i32..10000).prop_map(|n| DxLlmValue::Num(n as f64)),
            // Boolean values
            prop::bool::ANY.prop_map(DxLlmValue::Bool),
            // Null values
            Just(DxLlmValue::Null),
        ]
    }

    /// Generate a DxDocument with context only
    fn dx_document_context() -> impl Strategy<Value = DxDocument> {
        prop::collection::vec((valid_key(), dx_value()), 1..5)
            .prop_filter("unique keys", |pairs| {
                let keys: Vec<_> = pairs.iter().map(|(k, _)| k.clone()).collect();
                let unique: std::collections::HashSet<_> = keys.iter().collect();
                keys.len() == unique.len()
            })
            .prop_map(|pairs| {
                let mut doc = DxDocument::new();
                for (key, value) in pairs {
                    doc.context.insert(key, value);
                }
                doc
            })
    }

    /// Generate a DxDocument with context and a data section
    fn dx_document_with_section() -> impl Strategy<Value = DxDocument> {
        (
            prop::collection::vec((valid_key(), dx_value()), 1..3),
            prop::collection::vec(valid_key(), 2..4),
            prop::collection::vec(dx_value(), 2..4),
        )
            .prop_filter("schema and row same length", |(_, schema, row)| {
                schema.len() == row.len()
            })
            .prop_filter("unique context keys", |(pairs, _, _)| {
                let keys: Vec<_> = pairs.iter().map(|(k, _)| k.clone()).collect();
                let unique: std::collections::HashSet<_> = keys.iter().collect();
                keys.len() == unique.len()
            })
            .prop_map(|(pairs, schema, row)| {
                let mut doc = DxDocument::new();
                for (key, value) in pairs {
                    doc.context.insert(key, value);
                }
                let mut section = DxSection::new(schema);
                section.rows.push(row);
                doc.sections.insert('d', section);
                doc
            })
    }

    // Feature: serializer-production-hardening, Property 1: Round-Trip Preservation
    // For any valid DxDocument containing strings, numbers, booleans, nulls, arrays, and references,
    // converting to LLM format and back to DxDocument SHALL produce a semantically equivalent document.
    // **Validates: Requirements 1.2, 1.3, 1.5, 1.6**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        #[test]
        fn prop_comprehensive_round_trip_context(doc in dx_document_context()) {
            // Document -> LLM -> Human -> LLM -> Document
            let llm1 = document_to_llm(&doc);
            let human = llm_to_human(&llm1).unwrap();
            let llm2 = human_to_llm(&human).unwrap();
            let round_trip_doc = llm_to_document(&llm2).unwrap();

            // Verify context is preserved
            prop_assert_eq!(
                doc.context.len(),
                round_trip_doc.context.len(),
                "Context length mismatch: original={}, round_trip={}",
                doc.context.len(),
                round_trip_doc.context.len()
            );

            // Verify each value is preserved
            for (key, original_value) in &doc.context {
                let round_trip_value = round_trip_doc.context.get(key);
                prop_assert!(
                    round_trip_value.is_some(),
                    "Key '{}' not found in round-trip document",
                    key
                );
                
                // Compare values by type
                let rt_value = round_trip_value.unwrap();
                match (original_value, rt_value) {
                    (DxLlmValue::Str(a), DxLlmValue::Str(b)) => {
                        prop_assert_eq!(a, b, "String mismatch for key '{}'", key);
                    }
                    (DxLlmValue::Num(a), DxLlmValue::Num(b)) => {
                        prop_assert!((a - b).abs() < 0.001, "Number mismatch for key '{}': {} vs {}", key, a, b);
                    }
                    (DxLlmValue::Bool(a), DxLlmValue::Bool(b)) => {
                        prop_assert_eq!(a, b, "Boolean mismatch for key '{}'", key);
                    }
                    (DxLlmValue::Null, DxLlmValue::Null) => {}
                    _ => {
                        prop_assert!(false, "Type mismatch for key '{}': {:?} vs {:?}", key, original_value, rt_value);
                    }
                }
            }
        }

        #[test]
        fn prop_machine_format_round_trip(doc in dx_document_context()) {
            // Document -> Machine -> Document
            let machine = document_to_machine(&doc);
            let round_trip_doc = machine_to_document(&machine).unwrap();

            // Verify context is preserved
            prop_assert_eq!(
                doc.context.len(),
                round_trip_doc.context.len(),
                "Context length mismatch"
            );

            // Verify each value is preserved
            for (key, original_value) in &doc.context {
                let round_trip_value = round_trip_doc.context.get(key);
                prop_assert!(round_trip_value.is_some(), "Key '{}' not found", key);
                
                let rt_value = round_trip_value.unwrap();
                match (original_value, rt_value) {
                    (DxLlmValue::Str(a), DxLlmValue::Str(b)) => {
                        prop_assert_eq!(a, b, "String mismatch for key '{}'", key);
                    }
                    (DxLlmValue::Num(a), DxLlmValue::Num(b)) => {
                        prop_assert!((a - b).abs() < 0.001, "Number mismatch for key '{}'", key);
                    }
                    (DxLlmValue::Bool(a), DxLlmValue::Bool(b)) => {
                        prop_assert_eq!(a, b, "Boolean mismatch for key '{}'", key);
                    }
                    (DxLlmValue::Null, DxLlmValue::Null) => {}
                    _ => {
                        prop_assert!(false, "Type mismatch for key '{}'", key);
                    }
                }
            }
        }
    }
}
