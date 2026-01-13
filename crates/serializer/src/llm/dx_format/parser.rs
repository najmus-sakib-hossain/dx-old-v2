//! Parser for dx-serializer LLM format
//!
//! Parses dx format text into DxValue AST.
//!
//! ## Syntax Overview
//!
//! - Objects: `name[key=value key2=value2]`
//! - Simple arrays: `items=apple banana cherry` or `colors[red green blue]`
//! - Tabular arrays: `name(col1 col2)[\nval1 val2\nval1 val2]`
//! - Nested objects: `name(field nested(a b))[val (a b)]`
//! - Embedded arrays: `name(items(x y)[])[[(x1 y1)(x2 y2)]]`

use crate::llm::dx_format::ast::{DxValue, FieldDef};
use crate::llm::dx_format::error::DxError;
use crate::llm::dx_format::lexer::{Lexer, Token};
use indexmap::IndexMap;

/// Parser for dx format
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current: Token,
    recursion_depth: usize,
}

impl<'a> Parser<'a> {
    /// Create a new parser for the given input
    pub fn new(input: &'a str) -> Result<Self, DxError> {
        let mut lexer = Lexer::<'a>::new(input);
        let current = lexer.next_token()?;
        Ok(Parser {
            lexer,
            current,
            recursion_depth: 0,
        })
    }

    /// Get the current position for error reporting
    fn pos(&self) -> usize {
        self.lexer.position()
    }

    /// Advance to the next token
    fn advance(&mut self) -> Result<Token, DxError> {
        let prev = std::mem::replace(&mut self.current, self.lexer.next_token()?);
        Ok(prev)
    }

    /// Check if current token matches
    fn check(&self, token: &Token) -> bool {
        std::mem::discriminant(&self.current) == std::mem::discriminant(token)
    }

    /// Expect a specific token and advance
    fn expect(&mut self, expected: Token) -> Result<Token, DxError> {
        if self.check(&expected) {
            self.advance()
        } else {
            Err(DxError::ExpectedToken {
                expected: expected.name().to_string(),
                got: format!("{:?}", self.current),
                pos: self.pos(),
            })
        }
    }

    /// Skip newlines
    fn skip_newlines(&mut self) -> Result<(), DxError> {
        while matches!(self.current, Token::Newline) {
            self.advance()?;
        }
        Ok(())
    }

    /// Parse the entire document into a list of statements
    pub fn parse_document(&mut self) -> Result<Vec<DxValue>, DxError> {
        let mut statements = Vec::new();

        loop {
            self.skip_newlines()?;

            if matches!(self.current, Token::Eof) {
                break;
            }

            let stmt = self.parse_statement()?;
            statements.push(stmt);
        }

        Ok(statements)
    }

    /// Parse a single statement
    fn parse_statement(&mut self) -> Result<DxValue, DxError> {
        // Get identifier name
        let name = match &self.current {
            Token::Identifier(s) => s.clone(),
            _ => {
                return Err(DxError::ExpectedToken {
                    expected: "identifier".to_string(),
                    got: format!("{:?}", self.current),
                    pos: self.pos(),
                })
            }
        };
        self.advance()?;

        match &self.current {
            // Object: name[key=value ...]
            Token::BracketOpen => self.parse_object(name),
            // Table: name(schema)[rows]
            Token::ParenOpen => self.parse_table(name),
            // Assignment: name=value value value
            Token::Equals => self.parse_assignment(name),
            _ => {
                // Just a standalone identifier (treated as string)
                Ok(DxValue::String(name))
            }
        }
    }

    /// Parse an object: name[key=value key2=value2]
    fn parse_object(&mut self, name: String) -> Result<DxValue, DxError> {
        self.expect(Token::BracketOpen)?;

        let mut map = IndexMap::new();

        while !matches!(self.current, Token::BracketClose | Token::Eof) {
            self.skip_newlines()?;
            if matches!(self.current, Token::BracketClose) {
                break;
            }

            // Parse key
            let key = match &self.current {
                Token::Identifier(s) => s.clone(),
                _ => {
                    return Err(DxError::ExpectedToken {
                        expected: "key".to_string(),
                        got: format!("{:?}", self.current),
                        pos: self.pos(),
                    })
                }
            };
            self.advance()?;

            // Expect =
            self.expect(Token::Equals)?;

            // Parse value
            let value = self.parse_value()?;
            map.insert(key, value);
        }

        self.expect(Token::BracketClose)?;

        // Create a named object
        let mut obj = IndexMap::new();
        obj.insert(name, DxValue::Object(map));
        Ok(DxValue::Object(obj))
    }

    /// Parse an assignment: name=value value value
    fn parse_assignment(&mut self, name: String) -> Result<DxValue, DxError> {
        self.expect(Token::Equals)?;

        // Parse values until newline or EOF
        let mut values = Vec::new();

        while !matches!(self.current, Token::Newline | Token::Eof) {
            let value = self.parse_value()?;
            values.push(value);
        }

        let mut map = IndexMap::new();
        if values.len() == 1 {
            map.insert(name, values.pop().unwrap());
        } else {
            map.insert(name, DxValue::Array(values));
        }
        Ok(DxValue::Object(map))
    }

    /// Parse a table: name(schema)[rows]
    fn parse_table(&mut self, name: String) -> Result<DxValue, DxError> {
        self.expect(Token::ParenOpen)?;

        // Parse schema
        let schema = self.parse_schema()?;

        self.expect(Token::ParenClose)?;
        self.expect(Token::BracketOpen)?;

        // Parse rows
        let rows = self.parse_table_rows(&schema)?;

        self.expect(Token::BracketClose)?;

        Ok(DxValue::Table { name, schema, rows })
    }

    /// Parse table schema: field field nested(a b) array(x y)[]
    fn parse_schema(&mut self) -> Result<Vec<FieldDef>, DxError> {
        let mut fields = Vec::new();

        while !matches!(self.current, Token::ParenClose | Token::Eof) {
            let field = self.parse_field_def()?;
            fields.push(field);
        }

        Ok(fields)
    }

    /// Parse a single field definition
    fn parse_field_def(&mut self) -> Result<FieldDef, DxError> {
        let name = match &self.current {
            Token::Identifier(s) => s.clone(),
            _ => {
                return Err(DxError::ExpectedToken {
                    expected: "field name".to_string(),
                    got: format!("{:?}", self.current),
                    pos: self.pos(),
                })
            }
        };
        self.advance()?;

        // Check for nested schema
        if matches!(self.current, Token::ParenOpen) {
            self.advance()?;
            let nested = self.parse_schema()?;
            self.expect(Token::ParenClose)?;

            // Check for array marker []
            let is_array = if matches!(self.current, Token::ArrayMarker) {
                self.advance()?;
                true
            } else {
                false
            };

            Ok(FieldDef {
                name,
                nested: Some(nested),
                is_array,
            })
        } else {
            Ok(FieldDef::simple(name))
        }
    }

    /// Parse table rows
    fn parse_table_rows(&mut self, schema: &[FieldDef]) -> Result<Vec<Vec<DxValue>>, DxError> {
        let mut rows = Vec::new();
        let mut row_num = 0;

        loop {
            self.skip_newlines()?;

            if matches!(self.current, Token::BracketClose | Token::Eof) {
                break;
            }

            let row = self.parse_table_row(schema, row_num)?;
            rows.push(row);
            row_num += 1;

            // Skip trailing newlines after a row
            while matches!(self.current, Token::Newline) {
                self.advance()?;
            }
        }

        Ok(rows)
    }

    /// Parse a single table row
    fn parse_table_row(
        &mut self,
        schema: &[FieldDef],
        row_num: usize,
    ) -> Result<Vec<DxValue>, DxError> {
        // Check if row is wrapped in parentheses (for complex rows)
        let wrapped = matches!(self.current, Token::ParenOpen);
        if wrapped {
            self.advance()?;
        }

        let mut values = Vec::new();

        for field in schema.iter() {
            if matches!(
                self.current,
                Token::ParenClose | Token::BracketClose | Token::Newline | Token::Eof
            ) {
                // Remaining values are null
                if values.len() < schema.len() {
                    values.push(DxValue::Null);
                    continue;
                }
            }

            let value = if field.is_array {
                // Parse embedded array: [(tuple)(tuple)]
                self.parse_embedded_array(field)?
            } else if field.nested.is_some() {
                // Parse nested tuple: (val val)
                self.parse_nested_tuple(field)?
            } else {
                // Parse simple value
                self.parse_value()?
            };
            values.push(value);
        }

        if wrapped {
            self.expect(Token::ParenClose)?;
        }

        if values.len() != schema.len() && !values.iter().any(|v| v.is_null()) {
            return Err(DxError::SchemaMismatch {
                expected: schema.len(),
                got: values.len(),
                row: row_num,
            });
        }

        Ok(values)
    }

    /// Parse a nested tuple: (val val)
    fn parse_nested_tuple(&mut self, field: &FieldDef) -> Result<DxValue, DxError> {
        if matches!(self.current, Token::ParenOpen) {
            self.advance()?;

            let nested_schema = field.nested.as_ref().unwrap();
            let mut values = IndexMap::new();

            for nested_field in nested_schema.iter() {
                if matches!(self.current, Token::ParenClose) {
                    break;
                }

                let value = if nested_field.nested.is_some() {
                    self.parse_nested_tuple(nested_field)?
                } else {
                    self.parse_value()?
                };
                values.insert(nested_field.name.clone(), value);
            }

            self.expect(Token::ParenClose)?;
            Ok(DxValue::Object(values))
        } else {
            // No nested value, could be null or a simple value
            self.parse_value()
        }
    }

    /// Parse an embedded array: [(tuple)(tuple)]
    fn parse_embedded_array(&mut self, field: &FieldDef) -> Result<DxValue, DxError> {
        self.expect(Token::BracketOpen)?;

        let nested_schema = field.nested.as_ref().unwrap();
        let mut items = Vec::new();

        while !matches!(self.current, Token::BracketClose | Token::Eof) {
            self.expect(Token::ParenOpen)?;

            let mut values = IndexMap::new();
            for nested_field in nested_schema.iter() {
                if matches!(self.current, Token::ParenClose) {
                    break;
                }
                let value = self.parse_value()?;
                values.insert(nested_field.name.clone(), value);
            }

            self.expect(Token::ParenClose)?;
            items.push(DxValue::Object(values));
        }

        self.expect(Token::BracketClose)?;
        Ok(DxValue::Array(items))
    }

    /// Parse a single value
    fn parse_value(&mut self) -> Result<DxValue, DxError> {
        // Security: Check recursion depth
        self.recursion_depth += 1;
        if self.recursion_depth > crate::error::MAX_RECURSION_DEPTH {
            return Err(DxError::RecursionLimitExceeded {
                depth: self.recursion_depth,
                max: crate::error::MAX_RECURSION_DEPTH,
            });
        }

        let result = match &self.current {
            Token::True => {
                self.advance()?;
                Ok(DxValue::Bool(true))
            }
            Token::False => {
                self.advance()?;
                Ok(DxValue::Bool(false))
            }
            Token::Number(n) => {
                let n = *n;
                self.advance()?;
                Ok(DxValue::Number(n))
            }
            Token::QuotedString(s) => {
                let s = s.clone();
                self.advance()?;
                Ok(DxValue::String(s))
            }
            Token::Identifier(s) => {
                let s = s.clone();
                self.advance()?;
                Ok(DxValue::String(s))
            }
            Token::ParenOpen => {
                // Tuple value
                self.advance()?;
                let mut values = Vec::new();
                while !matches!(self.current, Token::ParenClose | Token::Eof) {
                    values.push(self.parse_value()?);
                }
                self.expect(Token::ParenClose)?;
                if values.len() == 1 {
                    Ok(values.pop().unwrap())
                } else {
                    Ok(DxValue::Array(values))
                }
            }
            Token::BracketOpen => {
                // Array literal
                self.advance()?;
                let mut values = Vec::new();
                while !matches!(self.current, Token::BracketClose | Token::Eof) {
                    values.push(self.parse_value()?);
                }
                self.expect(Token::BracketClose)?;
                Ok(DxValue::Array(values))
            }
            _ => Ok(DxValue::Null),
        };

        self.recursion_depth -= 1;
        result
    }

    /// Parse a simple dx object (convenience method)
    pub fn parse_object_only(&mut self) -> Result<IndexMap<String, DxValue>, DxError> {
        self.expect(Token::BracketOpen)?;

        let mut map = IndexMap::new();

        while !matches!(self.current, Token::BracketClose | Token::Eof) {
            self.skip_newlines()?;
            if matches!(self.current, Token::BracketClose) {
                break;
            }

            // Parse key
            let key = match &self.current {
                Token::Identifier(s) => s.clone(),
                _ => break,
            };
            self.advance()?;

            // Expect =
            self.expect(Token::Equals)?;

            // Parse value
            let value = self.parse_value()?;
            map.insert(key, value);
        }

        self.expect(Token::BracketClose)?;
        Ok(map)
    }
}

/// Parse a dx format string into a list of values
pub fn parse(input: &str) -> Result<Vec<DxValue>, DxError> {
    let mut parser = Parser::new(input)?;
    parser.parse_document()
}

/// Parse a dx format string into a single object
pub fn parse_object(input: &str) -> Result<IndexMap<String, DxValue>, DxError> {
    let mut parser = Parser::new(input)?;
    parser.parse_object_only()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_object() {
        let input = "config[host=localhost port=8080 debug=true]";
        let result = parse(input).unwrap();
        assert_eq!(result.len(), 1);

        if let DxValue::Object(outer) = &result[0] {
            if let Some(DxValue::Object(obj)) = outer.get("config") {
                assert_eq!(obj.get("host").unwrap().as_str(), Some("localhost"));
                assert_eq!(obj.get("port").unwrap().as_number(), Some(8080.0));
                assert_eq!(obj.get("debug").unwrap().as_bool(), Some(true));
            } else {
                panic!("Expected config object");
            }
        } else {
            panic!("Expected object");
        }
    }

    #[test]
    fn test_parse_quoted_strings() {
        let input = "context[task=\"Our favorite hikes together\" location=Boulder]";
        let result = parse(input).unwrap();

        if let DxValue::Object(outer) = &result[0] {
            if let Some(DxValue::Object(obj)) = outer.get("context") {
                assert_eq!(obj.get("task").unwrap().as_str(), Some("Our favorite hikes together"));
                assert_eq!(obj.get("location").unwrap().as_str(), Some("Boulder"));
            } else {
                panic!("Expected context object");
            }
        }
    }

    #[test]
    fn test_parse_simple_assignment() {
        let input = "friends=ana luis sam";
        let result = parse(input).unwrap();

        if let DxValue::Object(obj) = &result[0] {
            if let Some(DxValue::Array(arr)) = obj.get("friends") {
                assert_eq!(arr.len(), 3);
                assert_eq!(arr[0].as_str(), Some("ana"));
                assert_eq!(arr[1].as_str(), Some("luis"));
                assert_eq!(arr[2].as_str(), Some("sam"));
            } else {
                panic!("Expected friends array");
            }
        }
    }

    #[test]
    fn test_parse_simple_table() {
        let input = r#"metrics(date views clicks)[
2025-01-01 5200 180
2025-01-02 6100 220]"#;
        let result = parse(input).unwrap();

        if let DxValue::Table { name, schema, rows } = &result[0] {
            assert_eq!(name, "metrics");
            assert_eq!(schema.len(), 3);
            assert_eq!(schema[0].name, "date");
            assert_eq!(schema[1].name, "views");
            assert_eq!(schema[2].name, "clicks");
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0][0].as_str(), Some("2025-01-01"));
            assert_eq!(rows[0][1].as_number(), Some(5200.0));
        } else {
            panic!("Expected table");
        }
    }

    #[test]
    fn test_parse_table_with_quoted_strings() {
        let input = r#"hikes(id name distanceKm)[
1 "Blue Lake Trail" 7.5
2 "Ridge Overlook" 9.2]"#;
        let result = parse(input).unwrap();

        if let DxValue::Table { name, schema: _, rows } = &result[0] {
            assert_eq!(name, "hikes");
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0][1].as_str(), Some("Blue Lake Trail"));
            assert_eq!(rows[1][1].as_str(), Some("Ridge Overlook"));
        } else {
            panic!("Expected table");
        }
    }

    #[test]
    fn test_parse_nested_schema() {
        let input = r#"logs(timestamp level error(message retryable))[
"2025-01-15T10:23:45Z" info
"2025-01-15T10:24:12Z" error ("Database timeout" true)]"#;
        let result = parse(input).unwrap();

        if let DxValue::Table { schema, rows, .. } = &result[0] {
            assert_eq!(schema[2].name, "error");
            assert!(schema[2].nested.is_some());

            let nested = schema[2].nested.as_ref().unwrap();
            assert_eq!(nested[0].name, "message");
            assert_eq!(nested[1].name, "retryable");

            // Second row has error data
            assert_eq!(rows.len(), 2);
        } else {
            panic!("Expected table");
        }
    }

    #[test]
    fn test_parse_multiple_statements() {
        let input = r#"context[task="Demo" location=Boulder]
friends=ana luis sam"#;
        let result = parse(input).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_parse_emails_and_special_chars() {
        let input = "user[name=\"Alice Chen\" email=alice@example.com]";
        let result = parse(input).unwrap();

        if let DxValue::Object(outer) = &result[0] {
            if let Some(DxValue::Object(obj)) = outer.get("user") {
                assert_eq!(obj.get("email").unwrap().as_str(), Some("alice@example.com"));
            }
        }
    }

    #[test]
    fn test_parse_paths() {
        let input = r#"logs(timestamp endpoint statusCode)[
"2025-01-15T10:23:45Z" /api/users 200]"#;
        let result = parse(input).unwrap();

        if let DxValue::Table { rows, .. } = &result[0] {
            assert_eq!(rows[0][1].as_str(), Some("/api/users"));
        }
    }
}
