//! AST types for dx-serializer LLM format V2
//!
//! This module defines the core types for representing dx format V2 data.
//! Key differences from V1:
//! - Comma-separated values instead of space-separated
//! - Length prefixes for arrays: `name:3=a,b,c`
//! - No camelCase requirement (plain text works with commas)

use indexmap::IndexMap;
use std::fmt;

/// A value in the dx format V2
#[derive(Debug, Clone, PartialEq)]
pub enum DxV2Value {
    /// Null value (empty string in output)
    Null,
    /// Boolean value (true/false)
    Bool(bool),
    /// Numeric value (integer or float)
    Number(f64),
    /// String value
    String(String),
    /// Array of values with optional length prefix
    Array(Vec<DxV2Value>),
    /// Object with key-value pairs (preserves insertion order)
    Object(IndexMap<String, DxV2Value>),
    /// Table with schema and rows
    Table {
        name: String,
        schema: Vec<FieldDefV2>,
        rows: Vec<Vec<DxV2Value>>,
    },
}

impl DxV2Value {
    /// Create a new null value
    pub fn null() -> Self {
        DxV2Value::Null
    }

    /// Create a new boolean value
    pub fn bool(b: bool) -> Self {
        DxV2Value::Bool(b)
    }

    /// Create a new number value from an integer
    pub fn int(n: i64) -> Self {
        DxV2Value::Number(n as f64)
    }

    /// Create a new number value from a float
    pub fn float(n: f64) -> Self {
        DxV2Value::Number(n)
    }

    /// Create a new string value
    pub fn string(s: impl Into<String>) -> Self {
        DxV2Value::String(s.into())
    }

    /// Create a new array value
    pub fn array(items: Vec<DxV2Value>) -> Self {
        DxV2Value::Array(items)
    }

    /// Create a new object value
    pub fn object(map: IndexMap<String, DxV2Value>) -> Self {
        DxV2Value::Object(map)
    }

    /// Create a new table value
    pub fn table(name: impl Into<String>, schema: Vec<FieldDefV2>, rows: Vec<Vec<DxV2Value>>) -> Self {
        DxV2Value::Table {
            name: name.into(),
            schema,
            rows,
        }
    }

    /// Check if this value is null
    pub fn is_null(&self) -> bool {
        matches!(self, DxV2Value::Null)
    }

    /// Check if this value is a boolean
    pub fn is_bool(&self) -> bool {
        matches!(self, DxV2Value::Bool(_))
    }

    /// Check if this value is a number
    pub fn is_number(&self) -> bool {
        matches!(self, DxV2Value::Number(_))
    }

    /// Check if this value is a string
    pub fn is_string(&self) -> bool {
        matches!(self, DxV2Value::String(_))
    }

    /// Check if this value is an array
    pub fn is_array(&self) -> bool {
        matches!(self, DxV2Value::Array(_))
    }

    /// Check if this value is an object
    pub fn is_object(&self) -> bool {
        matches!(self, DxV2Value::Object(_))
    }

    /// Check if this value is a table
    pub fn is_table(&self) -> bool {
        matches!(self, DxV2Value::Table { .. })
    }

    /// Get the type name for error messages
    pub fn type_name(&self) -> &'static str {
        match self {
            DxV2Value::Null => "null",
            DxV2Value::Bool(_) => "bool",
            DxV2Value::Number(_) => "number",
            DxV2Value::String(_) => "string",
            DxV2Value::Array(_) => "array",
            DxV2Value::Object(_) => "object",
            DxV2Value::Table { .. } => "table",
        }
    }

    /// Try to get as boolean
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            DxV2Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Try to get as number
    pub fn as_number(&self) -> Option<f64> {
        match self {
            DxV2Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// Try to get as string
    pub fn as_str(&self) -> Option<&str> {
        match self {
            DxV2Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// Try to get as array
    pub fn as_array(&self) -> Option<&Vec<DxV2Value>> {
        match self {
            DxV2Value::Array(arr) => Some(arr),
            _ => None,
        }
    }

    /// Try to get as object
    pub fn as_object(&self) -> Option<&IndexMap<String, DxV2Value>> {
        match self {
            DxV2Value::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// Try to get as mutable object
    pub fn as_object_mut(&mut self) -> Option<&mut IndexMap<String, DxV2Value>> {
        match self {
            DxV2Value::Object(obj) => Some(obj),
            _ => None,
        }
    }
}

impl Default for DxV2Value {
    fn default() -> Self {
        DxV2Value::Null
    }
}

impl fmt::Display for DxV2Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DxV2Value::Null => write!(f, ""),
            DxV2Value::Bool(b) => write!(f, "{}", b),
            DxV2Value::Number(n) => {
                if n.fract() == 0.0 && n.abs() < i64::MAX as f64 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            DxV2Value::String(s) => write!(f, "{}", s),
            DxV2Value::Array(arr) => {
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "{}", v)?;
                }
                Ok(())
            }
            DxV2Value::Object(obj) => {
                write!(f, "[")?;
                for (i, (key, value)) in obj.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "{}={}", key, value)?;
                }
                write!(f, "]")
            }
            DxV2Value::Table { name, schema, rows } => {
                write!(f, "{}(", name)?;
                for (i, field) in schema.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "{}", field)?;
                }
                writeln!(f, ")[")?;
                for row in rows {
                    for (i, val) in row.iter().enumerate() {
                        if i > 0 {
                            write!(f, ",")?;
                        }
                        write!(f, "{}", val)?;
                    }
                    writeln!(f)?;
                }
                write!(f, "]")
            }
        }
    }
}

/// Field definition for table schemas (V2)
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDefV2 {
    /// Field name (plain text, no camelCase required)
    pub name: String,
    /// Nested fields for object-type columns
    pub nested: Option<Vec<FieldDefV2>>,
    /// Whether this field contains an array of nested objects
    pub is_array: bool,
}

impl FieldDefV2 {
    /// Create a simple field with just a name
    pub fn simple(name: impl Into<String>) -> Self {
        FieldDefV2 {
            name: name.into(),
            nested: None,
            is_array: false,
        }
    }

    /// Create a nested object field
    pub fn nested(name: impl Into<String>, fields: Vec<FieldDefV2>) -> Self {
        FieldDefV2 {
            name: name.into(),
            nested: Some(fields),
            is_array: false,
        }
    }

    /// Create an array of nested objects field
    pub fn array(name: impl Into<String>, fields: Vec<FieldDefV2>) -> Self {
        FieldDefV2 {
            name: name.into(),
            nested: Some(fields),
            is_array: true,
        }
    }

    /// Check if this field has nested fields
    pub fn has_nested(&self) -> bool {
        self.nested.is_some()
    }
}

impl fmt::Display for FieldDefV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(nested) = &self.nested {
            write!(f, "(")?;
            for (i, field) in nested.iter().enumerate() {
                if i > 0 {
                    write!(f, ",")?;
                }
                write!(f, "{}", field)?;
            }
            write!(f, ")")?;
            if self.is_array {
                write!(f, "[]")?;
            }
        }
        Ok(())
    }
}

impl From<&str> for DxV2Value {
    fn from(s: &str) -> Self {
        DxV2Value::String(s.to_string())
    }
}

impl From<String> for DxV2Value {
    fn from(s: String) -> Self {
        DxV2Value::String(s)
    }
}

impl From<f64> for DxV2Value {
    fn from(n: f64) -> Self {
        DxV2Value::Number(n)
    }
}

impl From<i64> for DxV2Value {
    fn from(n: i64) -> Self {
        DxV2Value::Number(n as f64)
    }
}

impl From<i32> for DxV2Value {
    fn from(n: i32) -> Self {
        DxV2Value::Number(n as f64)
    }
}

impl From<bool> for DxV2Value {
    fn from(b: bool) -> Self {
        DxV2Value::Bool(b)
    }
}

impl<T: Into<DxV2Value>> From<Vec<T>> for DxV2Value {
    fn from(arr: Vec<T>) -> Self {
        DxV2Value::Array(arr.into_iter().map(Into::into).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dx_v2_value_type_names() {
        assert_eq!(DxV2Value::Null.type_name(), "null");
        assert_eq!(DxV2Value::Bool(true).type_name(), "bool");
        assert_eq!(DxV2Value::Number(42.0).type_name(), "number");
        assert_eq!(DxV2Value::String("test".into()).type_name(), "string");
        assert_eq!(DxV2Value::Array(vec![]).type_name(), "array");
        assert_eq!(DxV2Value::Object(IndexMap::new()).type_name(), "object");
    }

    #[test]
    fn test_field_def_v2_display() {
        let simple = FieldDefV2::simple("name");
        assert_eq!(format!("{}", simple), "name");

        let nested =
            FieldDefV2::nested("customer", vec![FieldDefV2::simple("name"), FieldDefV2::simple("email")]);
        assert_eq!(format!("{}", nested), "customer(name,email)");

        let array =
            FieldDefV2::array("items", vec![FieldDefV2::simple("sku"), FieldDefV2::simple("quantity")]);
        assert_eq!(format!("{}", array), "items(sku,quantity)[]");
    }

    #[test]
    fn test_dx_v2_value_accessors() {
        assert_eq!(DxV2Value::Bool(true).as_bool(), Some(true));
        assert_eq!(DxV2Value::Number(42.0).as_number(), Some(42.0));
        assert_eq!(DxV2Value::String("test".into()).as_str(), Some("test"));

        let arr = DxV2Value::Array(vec![DxV2Value::int(1), DxV2Value::int(2)]);
        assert!(arr.as_array().is_some());
        assert_eq!(arr.as_array().unwrap().len(), 2);
    }
}
