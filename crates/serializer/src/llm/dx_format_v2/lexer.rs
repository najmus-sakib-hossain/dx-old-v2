//! Lexer for dx-serializer LLM format V2
//!
//! Tokenizes input according to the dx format V2 specification:
//! - Commas separate items (instead of spaces)
//! - `:` for length prefix: `name:3=a,b,c`
//! - `=` binds key to value (no spaces around `=`)
//! - `[` `]` for objects and arrays
//! - `(` `)` for schemas and tuples
//! - Quoted strings for values with commas

use crate::llm::dx_format_v2::error::DxV2Error;

/// Token types for dx format V2
#[derive(Debug, Clone, PartialEq)]
pub enum TokenV2 {
    /// Identifier (key name, unquoted string)
    Identifier(String),
    /// Quoted string value
    QuotedString(String),
    /// Numeric value
    Number(f64),
    /// Boolean true
    True,
    /// Boolean false
    False,
    /// Opening parenthesis `(`
    ParenOpen,
    /// Closing parenthesis `)`
    ParenClose,
    /// Opening bracket `[`
    BracketOpen,
    /// Closing bracket `]`
    BracketClose,
    /// Equals sign `=`
    Equals,
    /// Colon `:` (for length prefix)
    Colon,
    /// Comma `,` (item separator)
    Comma,
    /// Array marker `[]`
    ArrayMarker,
    /// Newline
    Newline,
    /// End of file
    Eof,
}

impl TokenV2 {
    /// Get a human-readable name for this token type
    pub fn name(&self) -> &'static str {
        match self {
            TokenV2::Identifier(_) => "identifier",
            TokenV2::QuotedString(_) => "string",
            TokenV2::Number(_) => "number",
            TokenV2::True | TokenV2::False => "boolean",
            TokenV2::ParenOpen => "(",
            TokenV2::ParenClose => ")",
            TokenV2::BracketOpen => "[",
            TokenV2::BracketClose => "]",
            TokenV2::Equals => "=",
            TokenV2::Colon => ":",
            TokenV2::Comma => ",",
            TokenV2::ArrayMarker => "[]",
            TokenV2::Newline => "newline",
            TokenV2::Eof => "end of file",
        }
    }
}

/// Lexer for dx format V2
pub struct LexerV2<'a> {
    input: &'a str,
    chars: std::iter::Peekable<std::str::CharIndices<'a>>,
    pos: usize,
}

impl<'a> LexerV2<'a> {
    /// Create a new lexer for the given input
    pub fn new(input: &'a str) -> Self {
        LexerV2 {
            input,
            chars: input.char_indices().peekable(),
            pos: 0,
        }
    }

    /// Get the current position in the input
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Peek at the next character without consuming it
    fn peek_char(&mut self) -> Option<char> {
        self.chars.peek().map(|(_, c)| *c)
    }

    /// Advance to the next character
    fn advance(&mut self) -> Option<char> {
        if let Some((pos, c)) = self.chars.next() {
            self.pos = pos + c.len_utf8();
            Some(c)
        } else {
            None
        }
    }

    /// Skip spaces (but not newlines or commas)
    fn skip_spaces(&mut self) {
        while let Some(c) = self.peek_char() {
            if c == ' ' || c == '\t' || c == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// Get the next token
    pub fn next_token(&mut self) -> Result<TokenV2, DxV2Error> {
        self.skip_spaces();

        match self.peek_char() {
            None => Ok(TokenV2::Eof),
            Some('\n') => {
                self.advance();
                Ok(TokenV2::Newline)
            }
            Some('(') => {
                self.advance();
                Ok(TokenV2::ParenOpen)
            }
            Some(')') => {
                self.advance();
                Ok(TokenV2::ParenClose)
            }
            Some('[') => {
                self.advance();
                // Check for `[]` array marker
                if self.peek_char() == Some(']') {
                    self.advance();
                    Ok(TokenV2::ArrayMarker)
                } else {
                    Ok(TokenV2::BracketOpen)
                }
            }
            Some(']') => {
                self.advance();
                Ok(TokenV2::BracketClose)
            }
            Some('=') => {
                self.advance();
                Ok(TokenV2::Equals)
            }
            Some(':') => {
                self.advance();
                Ok(TokenV2::Colon)
            }
            Some(',') => {
                self.advance();
                Ok(TokenV2::Comma)
            }
            Some('"') => self.read_quoted_string(),
            Some(c) if c.is_ascii_digit() || c == '-' => self.read_number_or_identifier(),
            Some(c) if is_identifier_start(c) => self.read_identifier(),
            Some(c) => Err(DxV2Error::UnexpectedChar {
                char: c,
                pos: self.pos,
            }),
        }
    }

    /// Read a quoted string
    fn read_quoted_string(&mut self) -> Result<TokenV2, DxV2Error> {
        let start_pos = self.pos;
        self.advance(); // consume opening "

        let mut value = String::new();
        let mut escaped = false;

        while let Some(c) = self.advance() {
            if escaped {
                // Handle escape sequences
                match c {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    'r' => value.push('\r'),
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    ',' => value.push(','),
                    _ => {
                        value.push('\\');
                        value.push(c);
                    }
                }
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                return Ok(TokenV2::QuotedString(value));
            } else {
                value.push(c);
            }
        }

        Err(DxV2Error::UnterminatedString { pos: start_pos })
    }

    /// Read a number or identifier starting with digit/minus
    fn read_number_or_identifier(&mut self) -> Result<TokenV2, DxV2Error> {
        let start = self.pos;

        // Collect characters that could be a number or identifier
        while let Some(c) = self.peek_char() {
            if is_identifier_char(c) && c != ',' && c != ':' {
                self.advance();
            } else {
                break;
            }
        }

        let s = &self.input[start..self.pos];

        // Try to parse as number
        if let Ok(n) = s.parse::<f64>() {
            return Ok(TokenV2::Number(n));
        }

        // Otherwise it's an identifier (like ORD-001)
        Ok(TokenV2::Identifier(s.to_string()))
    }

    /// Read an identifier
    fn read_identifier(&mut self) -> Result<TokenV2, DxV2Error> {
        let start = self.pos;

        while let Some(c) = self.peek_char() {
            if is_identifier_char(c) && c != ',' && c != ':' {
                self.advance();
            } else {
                break;
            }
        }

        let s = &self.input[start..self.pos];

        // Check for boolean keywords
        match s {
            "true" => Ok(TokenV2::True),
            "false" => Ok(TokenV2::False),
            _ => Ok(TokenV2::Identifier(s.to_string())),
        }
    }

    /// Peek at the next token without consuming it
    pub fn peek_token(&mut self) -> Result<TokenV2, DxV2Error> {
        // Save state
        let saved_chars = self.chars.clone();
        let saved_pos = self.pos;

        let token = self.next_token()?;

        // Restore state
        self.chars = saved_chars;
        self.pos = saved_pos;

        Ok(token)
    }

    /// Tokenize the entire input
    pub fn tokenize_all(&mut self) -> Result<Vec<TokenV2>, DxV2Error> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            if matches!(token, TokenV2::Eof) {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }
        Ok(tokens)
    }
}

/// Check if a character can start an identifier
fn is_identifier_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '/' || c == '@'
}

/// Check if a character can be part of an identifier
fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || c == '_'
        || c == '-'
        || c == '.'
        || c == '/'
        || c == '@'
        || c == '#'
        || c == ' ' // Allow spaces in identifiers (will be quoted if needed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let mut lexer = LexerV2::new("[]()=:,");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::ArrayMarker);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::ParenOpen);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::ParenClose);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Equals);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Colon);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Eof);
    }

    #[test]
    fn test_identifier() {
        let mut lexer = LexerV2::new("host,port,debug");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("host".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("port".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("debug".into()));
    }

    #[test]
    fn test_booleans() {
        let mut lexer = LexerV2::new("true,false");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::True);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::False);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = LexerV2::new("42,3.14,-100,8080");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(42.0));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(3.14));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(-100.0));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(8080.0));
    }

    #[test]
    fn test_quoted_string() {
        let mut lexer = LexerV2::new("\"Hello, World\",\"value with commas\"");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::QuotedString("Hello, World".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::QuotedString("value with commas".into()));
    }

    #[test]
    fn test_key_value_with_comma() {
        let mut lexer = LexerV2::new("host=localhost,port=8080");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("host".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Equals);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("localhost".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("port".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Equals);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(8080.0));
    }

    #[test]
    fn test_length_prefix() {
        let mut lexer = LexerV2::new("friends:3=sumon,saif,arko");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("friends".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Colon);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(3.0));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Equals);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("sumon".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("saif".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("arko".into()));
    }

    #[test]
    fn test_object_syntax() {
        let mut lexer = LexerV2::new("config[host=localhost,port=8080]");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("config".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::BracketOpen);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("host".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Equals);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("localhost".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("port".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Equals);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Number(8080.0));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::BracketClose);
    }

    #[test]
    fn test_table_schema_syntax() {
        let mut lexer = LexerV2::new("metrics(date,views,clicks)");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("metrics".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::ParenOpen);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("date".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("views".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("clicks".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::ParenClose);
    }

    #[test]
    fn test_newlines() {
        let mut lexer = LexerV2::new("line1\nline2");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("line1".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Newline);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("line2".into()));
    }

    #[test]
    fn test_special_identifiers() {
        let mut lexer = LexerV2::new("/api/users,alice@example.com,ORD-001");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("/api/users".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("alice@example.com".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Identifier("ORD-001".into()));
    }

    #[test]
    fn test_escape_sequences() {
        let mut lexer = LexerV2::new("\"line1\\nline2\",\"has\\,comma\"");
        assert_eq!(lexer.next_token().unwrap(), TokenV2::QuotedString("line1\nline2".into()));
        assert_eq!(lexer.next_token().unwrap(), TokenV2::Comma);
        assert_eq!(lexer.next_token().unwrap(), TokenV2::QuotedString("has,comma".into()));
    }

    #[test]
    fn test_unterminated_string() {
        let mut lexer = LexerV2::new("\"unterminated");
        let result = lexer.next_token();
        assert!(matches!(result, Err(DxV2Error::UnterminatedString { .. })));
    }
}
