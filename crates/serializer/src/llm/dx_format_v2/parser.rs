//! Parser for dx-serializer LLM format V2
//!
//! Parses dx format V2 text into DxV2Value AST.
//!
//! ## Syntax Overview (V2)
//!
//! - Objects: `name[key=value,key2=value2]` (comma-separated)
//! - Arrays with length: `items:3=apple,banana,cherry`
//! - Tabular arrays: `name(col1,col2)[val1,val2\nval1,val2]`
//! - Nested objects: `name(field,nested(a,b))[val,(a,b)]`
//! - Embedded arrays: `name(items(x,y)[])[[(x1,y1),(x2,y2)]]`

use crate::llm::dx_format_v2::ast::{DxV2Value, FieldDefV2};
use crate::llm::dx_format_v2::error::DxV2Error;
use crate::llm::dx_format_v2::lexer::{LexerV2, TokenV2};
use indexmap::IndexMap;

/// Parser for dx format V2
pub struct ParserV2<'a> {
    lexer: LexerV2<'a>,
    current: TokenV2,
}

impl<'a> ParserV2<'a> {
    /// Create a new parser for the given input
    pub fn new(input: &'a str) -> Result<Self, DxV2Error> {
        let mut lexer = LexerV2::new(input);
        let current = lexer.next_token()?;
        Ok(ParserV2 { lexer, current })
    }

    /// Get the current position for error reporting
    fn pos(&self) -> usize {
        self.lexer.position()
    }

    /// Advance to the next token
    fn advance(&mut self) -> Result<TokenV2, DxV2Error> {
        let prev = std::mem::replace(&mut self.current, self.lexer.next_token()?);
        Ok(prev)
    }

    /// Check if current token matches
    fn check(&self, token: &TokenV2) -> bool {
        std::mem::discriminant(&self.current) == std::mem::discriminant(token)
    }

    /// Expect a specific token and advance
    fn expect(&mut self, expected: TokenV2) -> Result<TokenV2, DxV2Error> {
        if self.check(&expected) {
            self.advance()
        } else {
            Err(DxV2Error::ExpectedToken {
                expected: expected.name().to_string(),
                got: format!("{:?}", self.current),
                pos: self.pos(),
            })
        }
    }

    /// Skip newlines
    fn skip_newlines(&mut self) -> Result<(), DxV2Error> {
        while matches!(self.current, TokenV2::Newline) {
            self.advance()?;
        }
        Ok(())
    }

    /// Skip commas (optional separators)
    fn skip_commas(&mut self) -> Result<(), DxV2Error> {
        while matches!(self.current, TokenV2::Comma) {
            self.advance()?;
        }
        Ok(())
    }

    /// Parse the entire document into a list of statements
    pub fn parse_document(&mut self) -> Result<Vec<DxV2Value>, DxV2Error> {
        let mut statements = Vec::new();

        loop {
            self.skip_newlines()?;

            if matches!(self.current, TokenV2::Eof) {
                break;
            }

            let stmt = self.parse_statement()?;
            statements.push(stmt);
        }

        Ok(statements)
    }

    /// Parse a single statement
    fn parse_statement(&mut self) -> Result<DxV2Value, DxV2Error> {
        // Get identifier name
        let name = match &self.current {
            TokenV2::Identifier(s) => s.clone(),
            _ => {
                return Err(DxV2Error::ExpectedToken {
                    expected: "identifier".to_string(),
                    got: format!("{:?}", self.current),
                    pos: self.pos(),
                })
            }
        };
        self.advance()?;

        match &self.current {
            // Object: name[key=value,...]
            TokenV2::BracketOpen => self.parse_object(name),
            // Table: name(schema)[rows]
            TokenV2::ParenOpen => self.parse_table(name),
            // Length-prefixed array: name:3=val1,val2,val3
            TokenV2::Colon => self.parse_length_prefixed_array(name),
            // Simple assignment: name=value or name=val1,val2,val3
            TokenV2::Equals => self.parse_assignment(name),
            _ => {
                // Just a standalone identifier (treated as string)
                Ok(DxV2Value::String(name))
            }
        }
    }

    /// Parse an object: name[key=value,key2=value2]
    fn parse_object(&mut self, name: String) -> Result<DxV2Value, DxV2Error> {
        self.expect(TokenV2::BracketOpen)?;

        let mut map = IndexMap::new();

        while !matches!(self.current, TokenV2::BracketClose | TokenV2::Eof) {
            self.skip_newlines()?;
            self.skip_commas()?;
            if matches!(self.current, TokenV2::BracketClose) {
                break;
            }

            // Parse key
            let key = match &self.current {
                TokenV2::Identifier(s) => s.clone(),
                _ => {
                    return Err(DxV2Error::ExpectedToken {
                        expected: "key".to_string(),
                        got: format!("{:?}", self.current),
                        pos: self.pos(),
                    })
                }
            };
            self.advance()?;

            // Expect =
            self.expect(TokenV2::Equals)?;

            // Parse value
            let value = self.parse_value()?;
            map.insert(key, value);

            // Skip optional comma
            self.skip_commas()?;
        }

        self.expect(TokenV2::BracketClose)?;

        // Create a named object
        let mut obj = IndexMap::new();
        obj.insert(name, DxV2Value::Object(map));
        Ok(DxV2Value::Object(obj))
    }

    /// Parse a length-prefixed array: name:3=val1,val2,val3
    fn parse_length_prefixed_array(&mut self, name: String) -> Result<DxV2Value, DxV2Error> {
        self.expect(TokenV2::Colon)?;

        // Parse length
        let length = match &self.current {
            TokenV2::Number(n) => *n as usize,
            _ => {
                return Err(DxV2Error::ExpectedToken {
                    expected: "length number".to_string(),
                    got: format!("{:?}", self.current),
                    pos: self.pos(),
                })
            }
        };
        self.advance()?;

        self.expect(TokenV2::Equals)?;

        // Parse values
        let values = self.parse_comma_separated_values()?;

        // Validate length
        if values.len() != length {
            return Err(DxV2Error::LengthMismatch {
                expected: length,
                got: values.len(),
            });
        }

        let mut map = IndexMap::new();
        map.insert(name, DxV2Value::Array(values));
        Ok(DxV2Value::Object(map))
    }

    /// Parse an assignment: name=value or name=val1,val2,val3
    fn parse_assignment(&mut self, name: String) -> Result<DxV2Value, DxV2Error> {
        self.expect(TokenV2::Equals)?;

        // Parse comma-separated values until newline or EOF
        let values = self.parse_comma_separated_values()?;

        let mut map = IndexMap::new();
        if values.len() == 1 {
            map.insert(name, values.into_iter().next().unwrap());
        } else {
            map.insert(name, DxV2Value::Array(values));
        }
        Ok(DxV2Value::Object(map))
    }

    /// Parse comma-separated values until newline or EOF
    fn parse_comma_separated_values(&mut self) -> Result<Vec<DxV2Value>, DxV2Error> {
        let mut values = Vec::new();

        while !matches!(self.current, TokenV2::Newline | TokenV2::Eof | TokenV2::BracketClose) {
            let value = self.parse_value()?;
            values.push(value);

            // Check for comma separator
            if matches!(self.current, TokenV2::Comma) {
                self.advance()?;
            } else {
                break;
            }
        }

        Ok(values)
    }

    /// Parse a table: name(schema)[rows]
    fn parse_table(&mut self, name: String) -> Result<DxV2Value, DxV2Error> {
        self.expect(TokenV2::ParenOpen)?;

        // Parse schema
        let schema = self.parse_schema()?;

        self.expect(TokenV2::ParenClose)?;
        self.expect(TokenV2::BracketOpen)?;

        // Parse rows
        let rows = self.parse_table_rows(&schema)?;

        self.expect(TokenV2::BracketClose)?;

        Ok(DxV2Value::Table { name, schema, rows })
    }

    /// Parse table schema: field,field,nested(a,b),array(x,y)[]
    fn parse_schema(&mut self) -> Result<Vec<FieldDefV2>, DxV2Error> {
        let mut fields = Vec::new();

        while !matches!(self.current, TokenV2::ParenClose | TokenV2::Eof) {
            self.skip_commas()?;
            if matches!(self.current, TokenV2::ParenClose) {
                break;
            }

            let field = self.parse_field_def()?;
            fields.push(field);

            // Skip optional comma
            if matches!(self.current, TokenV2::Comma) {
                self.advance()?;
            }
        }

        Ok(fields)
    }

    /// Parse a single field definition
    fn parse_field_def(&mut self) -> Result<FieldDefV2, DxV2Error> {
        let name = match &self.current {
            TokenV2::Identifier(s) => s.clone(),
            _ => {
                return Err(DxV2Error::ExpectedToken {
                    expected: "field name".to_string(),
                    got: format!("{:?}", self.current),
                    pos: self.pos(),
                })
            }
        };
        self.advance()?;

        // Check for nested schema
        if matches!(self.current, TokenV2::ParenOpen) {
            self.advance()?;
            let nested = self.parse_schema()?;
            self.expect(TokenV2::ParenClose)?;

            // Check for array marker []
            let is_array = if matches!(self.current, TokenV2::ArrayMarker) {
                self.advance()?;
                true
            } else {
                false
            };

            Ok(FieldDefV2 {
                name,
                nested: Some(nested),
                is_array,
            })
        } else {
            Ok(FieldDefV2::simple(name))
        }
    }

    /// Parse table rows
    fn parse_table_rows(&mut self, schema: &[FieldDefV2]) -> Result<Vec<Vec<DxV2Value>>, DxV2Error> {
        let mut rows = Vec::new();
        let mut row_num = 0;

        loop {
            self.skip_newlines()?;

            if matches!(self.current, TokenV2::BracketClose | TokenV2::Eof) {
                break;
            }

            let row = self.parse_table_row(schema, row_num)?;
            rows.push(row);
            row_num += 1;

            // Skip trailing newlines after a row
            while matches!(self.current, TokenV2::Newline) {
                self.advance()?;
            }
        }

        Ok(rows)
    }

    /// Parse a single table row
    fn parse_table_row(
        &mut self,
        schema: &[FieldDefV2],
        row_num: usize,
    ) -> Result<Vec<DxV2Value>, DxV2Error> {
        // Check if row is wrapped in parentheses (for complex rows)
        let wrapped = matches!(self.current, TokenV2::ParenOpen);
        if wrapped {
            self.advance()?;
        }

        let mut values = Vec::new();

        for (i, field) in schema.iter().enumerate() {
            if matches!(
                self.current,
                TokenV2::ParenClose | TokenV2::BracketClose | TokenV2::Newline | TokenV2::Eof
            ) {
                // Remaining values are null
                if values.len() < schema.len() {
                    values.push(DxV2Value::Null);
                    continue;
                }
            }

            // Skip comma between values (except for first value)
            if i > 0 && matches!(self.current, TokenV2::Comma) {
                self.advance()?;
            }

            let value = if field.is_array {
                // Parse embedded array: [(tuple),(tuple)]
                self.parse_embedded_array(field)?
            } else if field.nested.is_some() {
                // Parse nested tuple: (val,val)
                self.parse_nested_tuple(field)?
            } else {
                // Parse simple value
                self.parse_value()?
            };
            values.push(value);
        }

        if wrapped {
            self.expect(TokenV2::ParenClose)?;
        }

        if values.len() != schema.len() && !values.iter().any(|v| v.is_null()) {
            return Err(DxV2Error::SchemaMismatch {
                expected: schema.len(),
                got: values.len(),
                row: row_num,
            });
        }

        Ok(values)
    }

    /// Parse a nested tuple: (val,val)
    fn parse_nested_tuple(&mut self, field: &FieldDefV2) -> Result<DxV2Value, DxV2Error> {
        if matches!(self.current, TokenV2::ParenOpen) {
            self.advance()?;

            let nested_schema = field.nested.as_ref().unwrap();
            let mut values = IndexMap::new();

            for (i, nested_field) in nested_schema.iter().enumerate() {
                if matches!(self.current, TokenV2::ParenClose) {
                    break;
                }

                // Skip comma between values (except for first value)
                if i > 0 && matches!(self.current, TokenV2::Comma) {
                    self.advance()?;
                }

                let value = if nested_field.nested.is_some() {
                    self.parse_nested_tuple(nested_field)?
                } else {
                    self.parse_value()?
                };
                values.insert(nested_field.name.clone(), value);
            }

            self.expect(TokenV2::ParenClose)?;
            Ok(DxV2Value::Object(values))
        } else {
            // No nested value, could be null or a simple value
            self.parse_value()
        }
    }

    /// Parse an embedded array: [(tuple),(tuple)]
    fn parse_embedded_array(&mut self, field: &FieldDefV2) -> Result<DxV2Value, DxV2Error> {
        self.expect(TokenV2::BracketOpen)?;

        let nested_schema = field.nested.as_ref().unwrap();
        let mut items = Vec::new();

        while !matches!(self.current, TokenV2::BracketClose | TokenV2::Eof) {
            self.expect(TokenV2::ParenOpen)?;

            let mut values = IndexMap::new();
            for (i, nested_field) in nested_schema.iter().enumerate() {
                if matches!(self.current, TokenV2::ParenClose) {
                    break;
                }
                // Skip comma between values (except for first value)
                if i > 0 && matches!(self.current, TokenV2::Comma) {
                    self.advance()?;
                }
                let value = self.parse_value()?;
                values.insert(nested_field.name.clone(), value);
            }

            self.expect(TokenV2::ParenClose)?;
            items.push(DxV2Value::Object(values));
        }

        self.expect(TokenV2::BracketClose)?;
        Ok(DxV2Value::Array(items))
    }

    /// Parse a single value
    fn parse_value(&mut self) -> Result<DxV2Value, DxV2Error> {
        match &self.current {
            TokenV2::True => {
                self.advance()?;
                Ok(DxV2Value::Bool(true))
            }
            TokenV2::False => {
                self.advance()?;
                Ok(DxV2Value::Bool(false))
            }
            TokenV2::Number(n) => {
                let n = *n;
                self.advance()?;
                Ok(DxV2Value::Number(n))
            }
            TokenV2::QuotedString(s) => {
                let s = s.clone();
                self.advance()?;
                Ok(DxV2Value::String(s))
            }
            TokenV2::Identifier(s) => {
                let s = s.clone();
                self.advance()?;
                Ok(DxV2Value::String(s))
            }
            TokenV2::ParenOpen => {
                // Tuple value
                self.advance()?;
                let mut values = Vec::new();
                while !matches!(self.current, TokenV2::ParenClose | TokenV2::Eof) {
                    values.push(self.parse_value()?);
                    if matches!(self.current, TokenV2::Comma) {
                        self.advance()?;
                    }
                }
                self.expect(TokenV2::ParenClose)?;
                if values.len() == 1 {
                    Ok(values.pop().unwrap())
                } else {
                    Ok(DxV2Value::Array(values))
                }
            }
            TokenV2::BracketOpen => {
                // Array literal
                self.advance()?;
                let mut values = Vec::new();
                while !matches!(self.current, TokenV2::BracketClose | TokenV2::Eof) {
                    values.push(self.parse_value()?);
                    if matches!(self.current, TokenV2::Comma) {
                        self.advance()?;
                    }
                }
                self.expect(TokenV2::BracketClose)?;
                Ok(DxV2Value::Array(values))
            }
            _ => Ok(DxV2Value::Null),
        }
    }

    /// Parse a simple dx object (convenience method)
    pub fn parse_object_only(&mut self) -> Result<IndexMap<String, DxV2Value>, DxV2Error> {
        self.expect(TokenV2::BracketOpen)?;

        let mut map = IndexMap::new();

        while !matches!(self.current, TokenV2::BracketClose | TokenV2::Eof) {
            self.skip_newlines()?;
            self.skip_commas()?;
            if matches!(self.current, TokenV2::BracketClose) {
                break;
            }

            // Parse key
            let key = match &self.current {
                TokenV2::Identifier(s) => s.clone(),
                _ => break,
            };
            self.advance()?;

            // Expect =
            self.expect(TokenV2::Equals)?;

            // Parse value
            let value = self.parse_value()?;
            map.insert(key, value);

            // Skip optional comma
            self.skip_commas()?;
        }

        self.expect(TokenV2::BracketClose)?;
        Ok(map)
    }
}

/// Parse a dx format V2 string into a list of values
pub fn parse_v2(input: &str) -> Result<Vec<DxV2Value>, DxV2Error> {
    let mut parser = ParserV2::new(input)?;
    parser.parse_document()
}

/// Parse a dx format V2 string into a single object
pub fn parse_object_v2(input: &str) -> Result<IndexMap<String, DxV2Value>, DxV2Error> {
    let mut parser = ParserV2::new(input)?;
    parser.parse_object_only()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_object() {
        let input = "config[host=localhost,port=8080,debug=true]";
        let result = parse_v2(input).unwrap();
        assert_eq!(result.len(), 1);

        if let DxV2Value::Object(outer) = &result[0] {
            if let Some(DxV2Value::Object(obj)) = outer.get("config") {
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
    fn test_parse_length_prefixed_array() {
        let input = "friends:3=sumon,saif,arko";
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Object(obj) = &result[0] {
            if let Some(DxV2Value::Array(arr)) = obj.get("friends") {
                assert_eq!(arr.len(), 3);
                assert_eq!(arr[0].as_str(), Some("sumon"));
                assert_eq!(arr[1].as_str(), Some("saif"));
                assert_eq!(arr[2].as_str(), Some("arko"));
            } else {
                panic!("Expected friends array");
            }
        }
    }

    #[test]
    fn test_parse_quoted_strings() {
        let input = "context[task=\"Our favorite hikes together\",location=Boulder]";
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Object(outer) = &result[0] {
            if let Some(DxV2Value::Object(obj)) = outer.get("context") {
                assert_eq!(obj.get("task").unwrap().as_str(), Some("Our favorite hikes together"));
                assert_eq!(obj.get("location").unwrap().as_str(), Some("Boulder"));
            } else {
                panic!("Expected context object");
            }
        }
    }

    #[test]
    fn test_parse_simple_table() {
        let input = r#"metrics(date,views,clicks)[
2025-01-01,5200,180
2025-01-02,6100,220]"#;
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Table { name, schema, rows } = &result[0] {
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
        let input = r#"hikes(id,name,distance km)[
1,"Blue Lake Trail",7.5
2,"Ridge Overlook",9.2]"#;
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Table { name, schema, rows } = &result[0] {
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
        let input = r#"logs(timestamp,level,error(message,retryable))[
"2025-01-15T10:23:45Z",info
"2025-01-15T10:24:12Z",error,("Database timeout",true)]"#;
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Table { schema, rows, .. } = &result[0] {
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
        let input = r#"context[task="Demo",location=Boulder]
friends:3=ana,luis,sam"#;
        let result = parse_v2(input).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_parse_emails_and_special_chars() {
        let input = "user[name=\"Alice Chen\",email=alice@example.com]";
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Object(outer) = &result[0] {
            if let Some(DxV2Value::Object(obj)) = outer.get("user") {
                assert_eq!(obj.get("email").unwrap().as_str(), Some("alice@example.com"));
            }
        }
    }

    #[test]
    fn test_parse_paths() {
        let input = r#"logs(timestamp,endpoint,status code)[
"2025-01-15T10:23:45Z",/api/users,200]"#;
        let result = parse_v2(input).unwrap();

        if let DxV2Value::Table { rows, .. } = &result[0] {
            assert_eq!(rows[0][1].as_str(), Some("/api/users"));
        }
    }

    #[test]
    fn test_length_mismatch_error() {
        let input = "friends:5=sumon,saif,arko";
        let result = parse_v2(input);
        assert!(matches!(result, Err(DxV2Error::LengthMismatch { expected: 5, got: 3 })));
    }
}
