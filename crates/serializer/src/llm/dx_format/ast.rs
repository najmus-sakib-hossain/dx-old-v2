//! AST types for dx-serializer LLM format
//!
//! This module defines the core types for representing dx format data.

use indexmap::IndexMap;
use std::fmt;

/// A value in the dx format
#[derive(Debug, Clone, PartialEq)]
pub enum DxValue {
    /// Null value (empty string in output)
    Null,
    /// Boolean value (true/false)
    Bool(bool),
    /// Numeric value (integer or float)
    Number(f64),
    /// String value
    String(String),
    /// Array of values
    Array(Vec<DxValue>),
    /// Object with key-value pairs (preserves insertion order)
    Object(IndexMap<String, DxValue>),
    /// Table with schema and rows
    Table {
        name: String,
        schema: Vec<FieldDef>,
        rows: Vec<Vec<DxValue>>,
    },
}

impl DxValue {
    /// Create a new null value
    pub fn null() -> Self {
        DxValue::Null
    }

    /// Create a new boolean value
    pub fn bool(b: bool) -> Self {
        DxValue::Bool(b)
    }

    /// Create a new number value from an integer
    pub fn int(n: i64) -> Self {
        DxValue::Number(n as f64)
    }

    /// Create a new number value from a float
    pub fn float(n: f64) -> Self {
        DxValue::Number(n)
    }

    /// Create a new string value
    pub fn string(s: impl Into<String>) -> Self {
        DxValue::String(s.into())
    }

    /// Create a new array value
    pub fn array(items: Vec<DxValue>) -> Self {
        DxValue::Array(items)
    }

    /// Create a new object value
    pub fn object(map: IndexMap<String, DxValue>) -> Self {
        DxValue::Object(map)
    }

    /// Create a new table value
    pub fn table(name: impl Into<String>, schema: Vec<FieldDef>, rows: Vec<Vec<DxValue>>) -> Self {
        DxValue::Table {
            name: name.into(),
            schema,
            rows,
        }
    }

    /// Check if this value is null
    pub fn is_null(&self) -> bool {
        matches!(self, DxValue::Null)
    }

    /// Check if this value is a boolean
    pub fn is_bool(&self) -> bool {
        matches!(self, DxValue::Bool(_))
    }

    /// Check if this value is a number
    pub fn is_number(&self) -> bool {
        matches!(self, DxValue::Number(_))
    }

    /// Check if this value is a string
    pub fn is_string(&self) -> bool {
        matches!(self, DxValue::String(_))
    }

    /// Check if this value is an array
    pub fn is_array(&self) -> bool {
        matches!(self, DxValue::Array(_))
    }

    /// Check if this value is an object
    pub fn is_object(&self) -> bool {
        matches!(self, DxValue::Object(_))
    }

    /// Check if this value is a table
    pub fn is_table(&self) -> bool {
        matches!(self, DxValue::Table { .. })
    }

    /// Get the type name for error messages
    pub fn type_name(&self) -> &'static str {
        match self {
            DxValue::Null => "null",
            DxValue::Bool(_) => "bool",
            DxValue::Number(_) => "number",
            DxValue::String(_) => "string",
            DxValue::Array(_) => "array",
            DxValue::Object(_) => "object",
            DxValue::Table { .. } => "table",
        }
    }

    /// Try to get as boolean
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            DxValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Try to get as number
    pub fn as_number(&self) -> Option<f64> {
        match self {
            DxValue::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// Try to get as string
    pub fn as_str(&self) -> Option<&str> {
        match self {
            DxValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// Try to get as array
    pub fn as_array(&self) -> Option<&Vec<DxValue>> {
        match self {
            DxValue::Array(arr) => Some(arr),
            _ => None,
        }
    }

    /// Try to get as object
    pub fn as_object(&self) -> Option<&IndexMap<String, DxValue>> {
        match self {
            DxValue::Object(obj) => Some(obj),
            _ => None,
        }
    }

    /// Try to get as mutable object
    pub fn as_object_mut(&mut self) -> Option<&mut IndexMap<String, DxValue>> {
        match self {
            DxValue::Object(obj) => Some(obj),
            _ => None,
        }
    }
}

impl Default for DxValue {
    fn default() -> Self {
        DxValue::Null
    }
}

impl fmt::Display for DxValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DxValue::Null => write!(f, ""),
            DxValue::Bool(b) => write!(f, "{}", b),
            DxValue::Number(n) => {
                if n.fract() == 0.0 && n.abs() < i64::MAX as f64 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            DxValue::String(s) => write!(f, "{}", s),
            DxValue::Array(arr) => {
                for (i, v) in arr.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{}", v)?;
                }
                Ok(())
            }
            DxValue::Object(obj) => {
                write!(f, "[")?;
                for (i, (key, value)) in obj.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{}={}", key, value)?;
                }
                write!(f, "]")
            }
            DxValue::Table { name, schema, rows } => {
                write!(f, "{}(", name)?;
                for (i, field) in schema.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{}", field)?;
                }
                writeln!(f, ")[")?;
                for row in rows {
                    for (i, val) in row.iter().enumerate() {
                        if i > 0 {
                            write!(f, " ")?;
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

/// Field definition for table schemas
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDef {
    /// Field name (camelCase recommended)
    pub name: String,
    /// Nested fields for object-type columns
    pub nested: Option<Vec<FieldDef>>,
    /// Whether this field contains an array of nested objects
    pub is_array: bool,
}

impl FieldDef {
    /// Create a simple field with just a name
    pub fn simple(name: impl Into<String>) -> Self {
        FieldDef {
            name: name.into(),
            nested: None,
            is_array: false,
        }
    }

    /// Create a nested object field
    pub fn nested(name: impl Into<String>, fields: Vec<FieldDef>) -> Self {
        FieldDef {
            name: name.into(),
            nested: Some(fields),
            is_array: false,
        }
    }

    /// Create an array of nested objects field
    pub fn array(name: impl Into<String>, fields: Vec<FieldDef>) -> Self {
        FieldDef {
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

impl fmt::Display for FieldDef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(nested) = &self.nested {
            write!(f, "(")?;
            for (i, field) in nested.iter().enumerate() {
                if i > 0 {
                    write!(f, " ")?;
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

impl From<&str> for DxValue {
    fn from(s: &str) -> Self {
        DxValue::String(s.to_string())
    }
}

impl From<String> for DxValue {
    fn from(s: String) -> Self {
        DxValue::String(s)
    }
}

impl From<f64> for DxValue {
    fn from(n: f64) -> Self {
        DxValue::Number(n)
    }
}

impl From<i64> for DxValue {
    fn from(n: i64) -> Self {
        DxValue::Number(n as f64)
    }
}

impl From<i32> for DxValue {
    fn from(n: i32) -> Self {
        DxValue::Number(n as f64)
    }
}

impl From<bool> for DxValue {
    fn from(b: bool) -> Self {
        DxValue::Bool(b)
    }
}

impl<T: Into<DxValue>> From<Vec<T>> for DxValue {
    fn from(arr: Vec<T>) -> Self {
        DxValue::Array(arr.into_iter().map(Into::into).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dx_value_type_names() {
        assert_eq!(DxValue::Null.type_name(), "null");
        assert_eq!(DxValue::Bool(true).type_name(), "bool");
        assert_eq!(DxValue::Number(42.0).type_name(), "number");
        assert_eq!(DxValue::String("test".into()).type_name(), "string");
        assert_eq!(DxValue::Array(vec![]).type_name(), "array");
        assert_eq!(DxValue::Object(IndexMap::new()).type_name(), "object");
    }

    #[test]
    fn test_field_def_display() {
        let simple = FieldDef::simple("name");
        assert_eq!(format!("{}", simple), "name");

        let nested =
            FieldDef::nested("customer", vec![FieldDef::simple("name"), FieldDef::simple("email")]);
        assert_eq!(format!("{}", nested), "customer(name email)");

        let array =
            FieldDef::array("items", vec![FieldDef::simple("sku"), FieldDef::simple("quantity")]);
        assert_eq!(format!("{}", array), "items(sku quantity)[]");
    }

    #[test]
    fn test_dx_value_accessors() {
        assert_eq!(DxValue::Bool(true).as_bool(), Some(true));
        assert_eq!(DxValue::Number(42.0).as_number(), Some(42.0));
        assert_eq!(DxValue::String("test".into()).as_str(), Some("test"));

        let arr = DxValue::Array(vec![DxValue::int(1), DxValue::int(2)]);
        assert!(arr.as_array().is_some());
        assert_eq!(arr.as_array().unwrap().len(), 2);
    }
}
