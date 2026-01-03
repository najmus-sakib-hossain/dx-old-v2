//! Serializer for dx-serializer LLM format V2
//!
//! Serializes DxV2Value AST to dx format V2 text.
//!
//! ## Core Principles (V2)
//!
//! - **Comma as item separator** (instead of space)
//! - **Length prefix with colon**: `name:3=a,b,c`
//! - **Tight `key=value` binding** (no spaces around `=`)
//! - **Quotes only for strings with commas**
//! - **No camelCase requirement** (plain text works with commas)
//! - **Zero indentation**

use crate::llm::dx_format_v2::ast::{DxV2Value, FieldDefV2};
use indexmap::IndexMap;

/// Serializer for dx format V2
pub struct SerializerV2 {
    output: String,
}

impl SerializerV2 {
    /// Create a new serializer
    pub fn new() -> Self {
        SerializerV2 {
            output: String::new(),
        }
    }

    /// Serialize a DxV2Value to dx format V2 string
    pub fn serialize(value: &DxV2Value) -> String {
        let mut s = SerializerV2::new();
        s.write_value(value);
        s.output
    }

    /// Serialize multiple statements to dx format V2 string
    pub fn serialize_statements(statements: &[DxV2Value]) -> String {
        let mut s = SerializerV2::new();
        for (i, stmt) in statements.iter().enumerate() {
            if i > 0 {
                s.output.push('\n');
            }
            s.write_value(stmt);
        }
        s.output
    }

    /// Serialize an object to dx format V2: name[key=value,key=value]
    pub fn serialize_object(name: &str, obj: &IndexMap<String, DxV2Value>) -> String {
        let mut s = SerializerV2::new();
        s.write_named_object(name, obj);
        s.output
    }

    /// Serialize a table to dx format V2
    pub fn serialize_table(name: &str, schema: &[FieldDefV2], rows: &[Vec<DxV2Value>]) -> String {
        let mut s = SerializerV2::new();
        s.write_table(name, schema, rows);
        s.output
    }

    /// Serialize an array with length prefix: name:N=val1,val2,...
    pub fn serialize_array_with_length(name: &str, items: &[DxV2Value]) -> String {
        let mut s = SerializerV2::new();
        s.output.push_str(name);
        s.output.push(':');
        s.output.push_str(&items.len().to_string());
        s.output.push('=');
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                s.output.push(',');
            }
            s.write_value(item);
        }
        s.output
    }

    /// Write a value to the output
    fn write_value(&mut self, value: &DxV2Value) {
        match value {
            DxV2Value::Null => {
                // Null is represented as empty
            }
            DxV2Value::Bool(b) => {
                self.output.push_str(if *b { "true" } else { "false" });
            }
            DxV2Value::Number(n) => {
                self.write_number(*n);
            }
            DxV2Value::String(s) => {
                self.write_string(s);
            }
            DxV2Value::Array(arr) => {
                self.write_array(arr);
            }
            DxV2Value::Object(obj) => {
                // Check if this is a named object (single key with object value)
                if obj.len() == 1 {
                    let (name, inner) = obj.iter().next().unwrap();
                    if let DxV2Value::Object(inner_obj) = inner {
                        self.write_named_object(name, inner_obj);
                        return;
                    }
                    // Check if it's an array (for length-prefixed output)
                    if let DxV2Value::Array(arr) = inner {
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
            DxV2Value::Table { name, schema, rows } => {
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
                    ',' => self.output.push_str("\\,"),
                    _ => self.output.push(c),
                }
            }
            self.output.push('"');
        } else {
            self.output.push_str(s);
        }
    }

    /// Write an array as comma-separated values
    fn write_array(&mut self, arr: &[DxV2Value]) {
        for (i, value) in arr.iter().enumerate() {
            if i > 0 {
                self.output.push(',');
            }
            self.write_value(value);
        }
    }

    /// Write a named object: name[key=value,key=value]
    fn write_named_object(&mut self, name: &str, obj: &IndexMap<String, DxV2Value>) {
        self.output.push_str(name);
        self.output.push('[');
        for (i, (key, value)) in obj.iter().enumerate() {
            if i > 0 {
                self.output.push(','); // Comma separates pairs
            }
            self.output.push_str(key);
            self.output.push('='); // NO space around =
            self.write_value(value);
        }
        self.output.push(']');
    }

    /// Write an inline object without name
    fn write_inline_object(&mut self, obj: &IndexMap<String, DxV2Value>) {
        self.output.push('[');
        for (i, (key, value)) in obj.iter().enumerate() {
            if i > 0 {
                self.output.push(',');
            }
            self.output.push_str(key);
            self.output.push('=');
            self.write_value(value);
        }
        self.output.push(']');
    }

    /// Write a table: name(schema)[rows]
    fn write_table(&mut self, name: &str, schema: &[FieldDefV2], rows: &[Vec<DxV2Value>]) {
        self.output.push_str(name);
        self.output.push('(');

        // Write schema with comma separators
        for (i, field) in schema.iter().enumerate() {
            if i > 0 {
                self.output.push(',');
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
    fn write_field_def(&mut self, field: &FieldDefV2) {
        self.output.push_str(&field.name);
        if let Some(nested) = &field.nested {
            self.output.push('(');
            for (i, nested_field) in nested.iter().enumerate() {
                if i > 0 {
                    self.output.push(',');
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
    fn write_row(&mut self, row: &[DxV2Value], schema: &[FieldDefV2]) {
        let has_complex = schema.iter().any(|f| f.nested.is_some());

        if has_complex {
            // Complex rows may need wrapping
            self.output.push('(');
        }

        for (i, (value, field)) in row.iter().zip(schema.iter()).enumerate() {
            if i > 0 {
                self.output.push(',');
            }

            if field.is_array {
                // Embedded array: [(tuple),(tuple)]
                self.write_embedded_array(value, field);
            } else if field.nested.is_some() {
                // Nested tuple: (val,val)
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

    /// Write a nested tuple: (val,val)
    fn write_nested_tuple(&mut self, value: &DxV2Value, field: &FieldDefV2) {
        if value.is_null() {
            // No nested value
            return;
        }

        let nested_schema = field.nested.as_ref().unwrap();

        if let DxV2Value::Object(obj) = value {
            self.output.push('(');
            for (i, nested_field) in nested_schema.iter().enumerate() {
                if i > 0 {
                    self.output.push(',');
                }
                if let Some(val) = obj.get(&nested_field.name) {
                    self.write_value(val);
                }
            }
            self.output.push(')');
        } else if let DxV2Value::Array(arr) = value {
            self.output.push('(');
            for (i, val) in arr.iter().enumerate() {
                if i > 0 {
                    self.output.push(',');
                }
                self.write_value(val);
            }
            self.output.push(')');
        } else {
            self.write_value(value);
        }
    }

    /// Write an embedded array: [(tuple),(tuple)]
    fn write_embedded_array(&mut self, value: &DxV2Value, field: &FieldDefV2) {
        let nested_schema = field.nested.as_ref().unwrap();

        self.output.push('[');

        if let DxV2Value::Array(items) = value {
            for item in items {
                self.output.push('(');
                if let DxV2Value::Object(obj) = item {
                    for (i, nested_field) in nested_schema.iter().enumerate() {
                        if i > 0 {
                            self.output.push(',');
                        }
                        if let Some(val) = obj.get(&nested_field.name) {
                            self.write_value(val);
                        }
                    }
                } else if let DxV2Value::Array(arr) = item {
                    for (i, val) in arr.iter().enumerate() {
                        if i > 0 {
                            self.output.push(',');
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

impl Default for SerializerV2 {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if a string needs to be quoted
fn needs_quotes(s: &str) -> bool {
    s.is_empty()
        || s.contains(',')
        || s.contains('(')
        || s.contains(')')
        || s.contains('[')
        || s.contains(']')
        || s.contains('=')
        || s.contains(':')
        || s.contains('\n')
        || s.contains('\t')
        || s.contains('\r')
        || s.contains('"')
        || s.contains('\\')
        || s.contains(' ')
}

/// Convenience function to serialize a value
pub fn serialize_v2(value: &DxV2Value) -> String {
    SerializerV2::serialize(value)
}

/// Convenience function to serialize multiple statements
pub fn serialize_statements_v2(statements: &[DxV2Value]) -> String {
    SerializerV2::serialize_statements(statements)
}

/// Convenience function to serialize an object
pub fn serialize_object_v2(name: &str, obj: &IndexMap<String, DxV2Value>) -> String {
    SerializerV2::serialize_object(name, obj)
}

/// Convenience function to serialize a table
pub fn serialize_table_v2(name: &str, schema: &[FieldDefV2], rows: &[Vec<DxV2Value>]) -> String {
    SerializerV2::serialize_table(name, schema, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_simple_object() {
        let mut obj = IndexMap::new();
        obj.insert("host".to_string(), DxV2Value::String("localhost".to_string()));
        obj.insert("port".to_string(), DxV2Value::Number(8080.0));
        obj.insert("debug".to_string(), DxV2Value::Bool(true));

        let result = serialize_object_v2("config", &obj);
        assert_eq!(result, "config[host=localhost,port=8080,debug=true]");
    }

    #[test]
    fn test_serialize_quoted_strings() {
        let mut obj = IndexMap::new();
        obj.insert("task".to_string(), DxV2Value::String("Our favorite hikes together".to_string()));
        obj.insert("location".to_string(), DxV2Value::String("Boulder".to_string()));

        let result = serialize_object_v2("context", &obj);
        assert_eq!(result, "context[task=\"Our favorite hikes together\",location=Boulder]");
    }

    #[test]
    fn test_serialize_array_with_length() {
        let items = vec![
            DxV2Value::String("sumon".to_string()),
            DxV2Value::String("saif".to_string()),
            DxV2Value::String("arko".to_string()),
        ];

        let result = SerializerV2::serialize_array_with_length("friends", &items);
        assert_eq!(result, "friends:3=sumon,saif,arko");
    }

    #[test]
    fn test_serialize_table() {
        let schema = vec![
            FieldDefV2::simple("date"),
            FieldDefV2::simple("views"),
            FieldDefV2::simple("clicks"),
        ];
        let rows = vec![
            vec![
                DxV2Value::String("2025-01-01".to_string()),
                DxV2Value::Number(5200.0),
                DxV2Value::Number(180.0),
            ],
            vec![
                DxV2Value::String("2025-01-02".to_string()),
                DxV2Value::Number(6100.0),
                DxV2Value::Number(220.0),
            ],
        ];

        let result = serialize_table_v2("metrics", &schema, &rows);
        let expected = "metrics(date,views,clicks)[\n2025-01-01,5200,180\n2025-01-02,6100,220\n]";
        assert_eq!(result, expected);
    }

    #[test]
    fn test_serialize_table_with_quoted_strings() {
        let schema = vec![
            FieldDefV2::simple("id"),
            FieldDefV2::simple("name"),
            FieldDefV2::simple("distance km"),
        ];
        let rows = vec![vec![
            DxV2Value::Number(1.0),
            DxV2Value::String("Blue Lake Trail".to_string()),
            DxV2Value::Number(7.5),
        ]];

        let result = serialize_table_v2("hikes", &schema, &rows);
        assert!(result.contains("\"Blue Lake Trail\""));
    }

    #[test]
    fn test_serialize_nested_schema() {
        let schema = vec![
            FieldDefV2::simple("timestamp"),
            FieldDefV2::simple("level"),
            FieldDefV2::nested(
                "error",
                vec![FieldDefV2::simple("message"), FieldDefV2::simple("retryable")],
            ),
        ];
        let rows = vec![vec![
            DxV2Value::String("2025-01-15T10:24:12Z".to_string()),
            DxV2Value::String("error".to_string()),
            DxV2Value::Array(vec![
                DxV2Value::String("Database timeout".to_string()),
                DxV2Value::Bool(true),
            ]),
        ]];

        let result = serialize_table_v2("logs", &schema, &rows);
        assert!(result.contains("error(message,retryable)"));
        assert!(result.contains("(\"Database timeout\",true)"));
    }

    #[test]
    fn test_serialize_number_formatting() {
        assert_eq!(SerializerV2::serialize(&DxV2Value::Number(42.0)), "42");
        assert_eq!(SerializerV2::serialize(&DxV2Value::Number(3.14)), "3.14");
        assert_eq!(SerializerV2::serialize(&DxV2Value::Number(-100.0)), "-100");
    }

    #[test]
    fn test_serialize_escape_sequences() {
        let value = DxV2Value::String("line1\nline2".to_string());
        let result = SerializerV2::serialize(&value);
        assert_eq!(result, "\"line1\\nline2\"");
    }

    #[test]
    fn test_serialize_comma_in_string() {
        let value = DxV2Value::String("hello, world".to_string());
        let result = SerializerV2::serialize(&value);
        assert_eq!(result, "\"hello\\, world\"");
    }

    #[test]
    fn test_roundtrip_simple() {
        use crate::llm::dx_format_v2::parser::parse_v2;

        let original = "config[host=localhost,port=8080,debug=true]";
        let parsed = parse_v2(original).unwrap();
        let serialized = serialize_statements_v2(&parsed);

        // Should produce equivalent output
        assert!(serialized.contains("host=localhost"));
        assert!(serialized.contains("port=8080"));
        assert!(serialized.contains("debug=true"));
    }

    #[test]
    fn test_roundtrip_length_prefixed_array() {
        use crate::llm::dx_format_v2::parser::parse_v2;

        let original = "friends:3=sumon,saif,arko";
        let parsed = parse_v2(original).unwrap();
        let serialized = serialize_statements_v2(&parsed);

        assert!(serialized.contains("friends:3="));
        assert!(serialized.contains("sumon"));
        assert!(serialized.contains("saif"));
        assert!(serialized.contains("arko"));
    }
}
