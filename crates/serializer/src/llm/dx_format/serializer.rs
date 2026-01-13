//! Serializer for dx-serializer LLM format
//!
//! Serializes DxValue AST to dx format text.
//!
//! ## Core Principles
//!
//! - **Tight `key=value` binding** (no spaces around `=`)
//! - **Space as item separator** (when no text contains spaces)
//! - **Quotes only for strings with spaces**
//! - **Length prefix for arrays**: `name:3=a b c`
//! - **camelCase keys**
//! - **Zero indentation**

use crate::llm::dx_format::ast::{DxValue, FieldDef};
use indexmap::IndexMap;

/// Serializer for dx format
pub struct Serializer {
    output: String,
}

impl Serializer {
    /// Create a new serializer
    pub fn new() -> Self {
        Serializer {
            output: String::new(),
        }
    }

    /// Serialize a DxValue to dx format string
    pub fn serialize(value: &DxValue) -> String {
        let mut s = Serializer::new();
        s.write_value(value);
        s.output
    }

    /// Serialize multiple statements to dx format string
    pub fn serialize_statements(statements: &[DxValue]) -> String {
        let mut s = Serializer::new();
        for (i, stmt) in statements.iter().enumerate() {
            if i > 0 {
                s.output.push('\n');
            }
            s.write_value(stmt);
        }
        s.output
    }

    /// Serialize an object to dx format: name[key=value key=value]
    pub fn serialize_object(name: &str, obj: &IndexMap<String, DxValue>) -> String {
        let mut s = Serializer::new();
        s.write_named_object(name, obj);
        s.output
    }

    /// Serialize a table to dx format
    pub fn serialize_table(name: &str, schema: &[FieldDef], rows: &[Vec<DxValue>]) -> String {
        let mut s = Serializer::new();
        s.write_table(name, schema, rows);
        s.output
    }

    /// Serialize an array with length prefix: name:N=val1 val2 ... valN
    pub fn serialize_array_with_length(name: &str, items: &[DxValue]) -> String {
        let mut s = Serializer::new();
        s.output.push_str(name);
        s.output.push(':');
        s.output.push_str(&items.len().to_string());
        s.output.push('=');
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                s.output.push(' ');
            }
            s.write_value(item);
        }
        s.output
    }

    /// Write a value to the output
    fn write_value(&mut self, value: &DxValue) {
        match value {
            DxValue::Null => {
                // Null is represented as empty
            }
            DxValue::Bool(b) => {
                self.output.push_str(if *b { "true" } else { "false" });
            }
            DxValue::Number(n) => {
                self.write_number(*n);
            }
            DxValue::String(s) => {
                self.write_string(s);
            }
            DxValue::Array(arr) => {
                self.write_array(arr);
            }
            DxValue::Object(obj) => {
                // Check if this is a named object (single key with object value)
                if obj.len() == 1 {
                    let (name, inner) = obj.iter().next().unwrap();
                    if let DxValue::Object(inner_obj) = inner {
                        self.write_named_object(name, inner_obj);
                        return;
                    }
                    // Check if it's an array (for length-prefixed output)
                    if let DxValue::Array(arr) = inner {
                        self.output.push_str(name);
                        self.output.push(':');
                        self.output.push_str(&arr.len().to_string());
                        self.output.push('=');
                        self.write_array(arr);
                        return;
                    }
                }
                // Otherwise write as inline object
                self.write_inline_object(obj);
            }
            DxValue::Table { name, schema, rows } => {
                self.write_table(name, schema, rows);
            }
        }
    }

    /// Write a number, formatting integers without decimal point
    fn write_number(&mut self, n: f64) {
        if n.fract() == 0.0 && n.abs() < i64::MAX as f64 {
            self.output.push_str(&format!("{}", n as i64));
        } else {
            self.output.push_str(&format!("{}", n));
        }
    }

    /// Write a string, quoting if necessary
    fn write_string(&mut self, s: &str) {
        if needs_quotes(s) {
            self.output.push('"');
            // Escape special characters
            for c in s.chars() {
                match c {
                    '"' => self.output.push_str("\\\""),
                    '\\' => self.output.push_str("\\\\"),
                    '\n' => self.output.push_str("\\n"),
                    '\t' => self.output.push_str("\\t"),
                    '\r' => self.output.push_str("\\r"),
                    _ => self.output.push(c),
                }
            }
            self.output.push('"');
        } else {
            self.output.push_str(s);
        }
    }

    /// Write an array as space-separated values
    fn write_array(&mut self, arr: &[DxValue]) {
        for (i, value) in arr.iter().enumerate() {
            if i > 0 {
                self.output.push(' ');
            }
            self.write_value(value);
        }
    }

    /// Write a named object: name[key=value key=value]
    fn write_named_object(&mut self, name: &str, obj: &IndexMap<String, DxValue>) {
        self.output.push_str(name);
        self.output.push('[');
        for (i, (key, value)) in obj.iter().enumerate() {
            if i > 0 {
                self.output.push(' '); // Space separates pairs
            }
            self.output.push_str(key);
            self.output.push('='); // NO space around =
            self.write_value(value);
        }
        self.output.push(']');
    }

    /// Write an inline object without name
    fn write_inline_object(&mut self, obj: &IndexMap<String, DxValue>) {
        self.output.push('[');
        for (i, (key, value)) in obj.iter().enumerate() {
            if i > 0 {
                self.output.push(' ');
            }
            self.output.push_str(key);
            self.output.push('=');
            self.write_value(value);
        }
        self.output.push(']');
    }

    /// Write a table: name(schema)[rows]
    fn write_table(&mut self, name: &str, schema: &[FieldDef], rows: &[Vec<DxValue>]) {
        self.output.push_str(name);
        self.output.push('(');

        // Write schema
        for (i, field) in schema.iter().enumerate() {
            if i > 0 {
                self.output.push(' ');
            }
            self.write_field_def(field);
        }

        self.output.push_str(")[\n");

        // Write rows
        for row in rows {
            self.write_row(row, schema);
            self.output.push('\n');
        }

        self.output.push(']');
    }

    /// Write a field definition
    fn write_field_def(&mut self, field: &FieldDef) {
        self.output.push_str(&field.name);
        if let Some(nested) = &field.nested {
            self.output.push('(');
            for (i, nested_field) in nested.iter().enumerate() {
                if i > 0 {
                    self.output.push(' ');
                }
                self.write_field_def(nested_field);
            }
            self.output.push(')');
            if field.is_array {
                self.output.push_str("[]");
            }
        }
    }

    /// Write a table row
    fn write_row(&mut self, row: &[DxValue], schema: &[FieldDef]) {
        let has_complex = schema.iter().any(|f| f.nested.is_some());

        if has_complex {
            // Complex rows may need wrapping
            self.output.push('(');
        }

        for (i, (value, field)) in row.iter().zip(schema.iter()).enumerate() {
            if i > 0 {
                self.output.push(' ');
            }

            if field.is_array {
                // Embedded array: [(tuple)(tuple)]
                self.write_embedded_array(value, field);
            } else if field.nested.is_some() {
                // Nested tuple: (val val)
                self.write_nested_tuple(value, field);
            } else {
                // Simple value
                self.write_value(value);
            }
        }

        if has_complex {
            self.output.push(')');
        }
    }

    /// Write a nested tuple: (val val)
    fn write_nested_tuple(&mut self, value: &DxValue, field: &FieldDef) {
        if value.is_null() {
            // No nested value
            return;
        }

        let nested_schema = field.nested.as_ref().unwrap();

        if let DxValue::Object(obj) = value {
            self.output.push('(');
            for (i, nested_field) in nested_schema.iter().enumerate() {
                if i > 0 {
                    self.output.push(' ');
                }
                if let Some(val) = obj.get(&nested_field.name) {
                    self.write_value(val);
                }
            }
            self.output.push(')');
        } else if let DxValue::Array(arr) = value {
            self.output.push('(');
            for (i, val) in arr.iter().enumerate() {
                if i > 0 {
                    self.output.push(' ');
                }
                self.write_value(val);
            }
            self.output.push(')');
        } else {
            self.write_value(value);
        }
    }

    /// Write an embedded array: [(tuple)(tuple)]
    fn write_embedded_array(&mut self, value: &DxValue, field: &FieldDef) {
        let nested_schema = field.nested.as_ref().unwrap();

        self.output.push('[');

        if let DxValue::Array(items) = value {
            for item in items {
                self.output.push('(');
                if let DxValue::Object(obj) = item {
                    for (i, nested_field) in nested_schema.iter().enumerate() {
                        if i > 0 {
                            self.output.push(' ');
                        }
                        if let Some(val) = obj.get(&nested_field.name) {
                            self.write_value(val);
                        }
                    }
                } else if let DxValue::Array(arr) = item {
                    for (i, val) in arr.iter().enumerate() {
                        if i > 0 {
                            self.output.push(' ');
                        }
                        self.write_value(val);
                    }
                }
                self.output.push(')');
            }
        }

        self.output.push(']');
    }
}

impl Default for Serializer {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if a string needs to be quoted
fn needs_quotes(s: &str) -> bool {
    s.is_empty()
        || s.contains(' ')
        || s.contains('(')
        || s.contains(')')
        || s.contains('[')
        || s.contains(']')
        || s.contains('=')
        || s.contains('\n')
        || s.contains('\t')
        || s.contains('\r')
        || s.contains('"')
        || s.contains('\\')
}

/// Convenience function to serialize a value
pub fn serialize(value: &DxValue) -> String {
    Serializer::serialize(value)
}

/// Convenience function to serialize multiple statements
pub fn serialize_statements(statements: &[DxValue]) -> String {
    Serializer::serialize_statements(statements)
}

/// Convenience function to serialize an object
pub fn serialize_object(name: &str, obj: &IndexMap<String, DxValue>) -> String {
    Serializer::serialize_object(name, obj)
}

/// Convenience function to serialize a table
pub fn serialize_table(name: &str, schema: &[FieldDef], rows: &[Vec<DxValue>]) -> String {
    Serializer::serialize_table(name, schema, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_simple_object() {
        let mut obj = IndexMap::new();
        obj.insert("host".to_string(), DxValue::String("localhost".to_string()));
        obj.insert("port".to_string(), DxValue::Number(8080.0));
        obj.insert("debug".to_string(), DxValue::Bool(true));

        let result = serialize_object("config", &obj);
        assert_eq!(result, "config[host=localhost port=8080 debug=true]");
    }

    #[test]
    fn test_serialize_quoted_strings() {
        let mut obj = IndexMap::new();
        obj.insert("task".to_string(), DxValue::String("Our favorite hikes together".to_string()));
        obj.insert("location".to_string(), DxValue::String("Boulder".to_string()));

        let result = serialize_object("context", &obj);
        assert_eq!(result, "context[task=\"Our favorite hikes together\" location=Boulder]");
    }

    #[test]
    fn test_serialize_table() {
        let schema = vec![
            FieldDef::simple("date"),
            FieldDef::simple("views"),
            FieldDef::simple("clicks"),
        ];
        let rows = vec![
            vec![
                DxValue::String("2025-01-01".to_string()),
                DxValue::Number(5200.0),
                DxValue::Number(180.0),
            ],
            vec![
                DxValue::String("2025-01-02".to_string()),
                DxValue::Number(6100.0),
                DxValue::Number(220.0),
            ],
        ];

        let result = serialize_table("metrics", &schema, &rows);
        let expected = "metrics(date views clicks)[\n2025-01-01 5200 180\n2025-01-02 6100 220\n]";
        assert_eq!(result, expected);
    }

    #[test]
    fn test_serialize_table_with_quoted_strings() {
        let schema = vec![
            FieldDef::simple("id"),
            FieldDef::simple("name"),
            FieldDef::simple("distanceKm"),
        ];
        let rows = vec![vec![
            DxValue::Number(1.0),
            DxValue::String("Blue Lake Trail".to_string()),
            DxValue::Number(7.5),
        ]];

        let result = serialize_table("hikes", &schema, &rows);
        assert!(result.contains("\"Blue Lake Trail\""));
    }

    #[test]
    fn test_serialize_nested_schema() {
        let schema = vec![
            FieldDef::simple("timestamp"),
            FieldDef::simple("level"),
            FieldDef::nested(
                "error",
                vec![FieldDef::simple("message"), FieldDef::simple("retryable")],
            ),
        ];
        let rows = vec![vec![
            DxValue::String("2025-01-15T10:24:12Z".to_string()),
            DxValue::String("error".to_string()),
            DxValue::Array(vec![
                DxValue::String("Database timeout".to_string()),
                DxValue::Bool(true),
            ]),
        ]];

        let result = serialize_table("logs", &schema, &rows);
        assert!(result.contains("error(message retryable)"));
        assert!(result.contains("(\"Database timeout\" true)"));
    }

    #[test]
    #[allow(clippy::approx_constant)] // Using 3.14 intentionally for test data
    fn test_serialize_number_formatting() {
        assert_eq!(Serializer::serialize(&DxValue::Number(42.0)), "42");
        assert_eq!(Serializer::serialize(&DxValue::Number(3.14)), "3.14");
        assert_eq!(Serializer::serialize(&DxValue::Number(-100.0)), "-100");
    }

    #[test]
    fn test_serialize_escape_sequences() {
        let value = DxValue::String("line1\nline2".to_string());
        let result = Serializer::serialize(&value);
        assert_eq!(result, "\"line1\\nline2\"");
    }

    #[test]
    fn test_roundtrip_simple() {
        use crate::llm::dx_format::parser::parse;

        let original = "config[host=localhost port=8080 debug=true]";
        let parsed = parse(original).unwrap();
        let serialized = serialize_statements(&parsed);

        // Should produce equivalent output
        assert!(serialized.contains("host=localhost"));
        assert!(serialized.contains("port=8080"));
        assert!(serialized.contains("debug=true"));
    }

    #[test]
    fn test_serialize_array_with_length() {
        let items = vec![
            DxValue::String("ana".to_string()),
            DxValue::String("luis".to_string()),
            DxValue::String("sam".to_string()),
        ];

        let result = Serializer::serialize_array_with_length("friends", &items);
        assert_eq!(result, "friends:3=ana luis sam");
    }
}
