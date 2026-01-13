//! Lexer for dx-serializer LLM format
//!
//! Tokenizes input according to the dx format specification:
//! - Spaces separate items
//! - `=` binds key to value (no spaces around `=`)
//! - `[` `]` for objects and arrays
//! - `(` `)` for schemas and tuples
//! - Quoted strings for values with spaces

use crate::llm::dx_format::error::DxError;

/// Token types for dx format
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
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
    /// Array marker `[]`
    ArrayMarker,
    /// Newline
    Newline,
    /// End of file
    Eof,
}

impl Token {
    /// Get a human-readable name for this token type
    pub fn name(&self) -> &'static str {
        match self {
            Token::Identifier(_) => "identifier",
            Token::QuotedString(_) => "string",
            Token::Number(_) => "number",
            Token::True | Token::False => "boolean",
            Token::ParenOpen => "(",
            Token::ParenClose => ")",
            Token::BracketOpen => "[",
            Token::BracketClose => "]",
            Token::Equals => "=",
            Token::ArrayMarker => "[]",
            Token::Newline => "newline",
            Token::Eof => "end of file",
        }
    }
}

/// Lexer for dx format
pub struct Lexer<'a> {
    input: &'a str,
    chars: std::iter::Peekable<std::str::CharIndices<'a>>,
    pos: usize,
}

impl<'a> Lexer<'a> {
    /// Create a new lexer for the given input
    pub fn new(input: &'a str) -> Self {
        Lexer {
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

    /// Skip spaces (but not newlines)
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
    pub fn next_token(&mut self) -> Result<Token, DxError> {
        self.skip_spaces();

        match self.peek_char() {
            None => Ok(Token::Eof),
            Some('\n') => {
                self.advance();
                Ok(Token::Newline)
            }
            Some('(') => {
                self.advance();
                Ok(Token::ParenOpen)
            }
            Some(')') => {
                self.advance();
                Ok(Token::ParenClose)
            }
            Some('[') => {
                self.advance();
                // Check for `[]` array marker
                if self.peek_char() == Some(']') {
                    self.advance();
                    Ok(Token::ArrayMarker)
                } else {
                    Ok(Token::BracketOpen)
                }
            }
            Some(']') => {
                self.advance();
                Ok(Token::BracketClose)
            }
            Some('=') => {
                self.advance();
                Ok(Token::Equals)
            }
            Some('"') => self.read_quoted_string(),
            Some(c) if c.is_ascii_digit() || c == '-' => self.read_number_or_identifier(),
            Some(c) if is_identifier_start(c) => self.read_identifier(),
            Some(c) => Err(DxError::UnexpectedChar {
                char: c,
                pos: self.pos,
            }),
        }
    }

    /// Read a quoted string
    fn read_quoted_string(&mut self) -> Result<Token, DxError> {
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
                    _ => {
                        value.push('\\');
                        value.push(c);
                    }
                }
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                return Ok(Token::QuotedString(value));
            } else {
                value.push(c);
            }
        }

        Err(DxError::UnterminatedString { pos: start_pos })
    }

    /// Read a number or identifier starting with digit/minus
    fn read_number_or_identifier(&mut self) -> Result<Token, DxError> {
        let start = self.pos;

        // Collect characters that could be a number or identifier
        while let Some(c) = self.peek_char() {
            if is_identifier_char(c) {
                self.advance();
            } else {
                break;
            }
        }

        let s = &self.input[start..self.pos];

        // Try to parse as number
        if let Ok(n) = s.parse::<f64>() {
            return Ok(Token::Number(n));
        }

        // Otherwise it's an identifier (like ORD-001)
        Ok(Token::Identifier(s.to_string()))
    }

    /// Read an identifier
    fn read_identifier(&mut self) -> Result<Token, DxError> {
        let start = self.pos;

        while let Some(c) = self.peek_char() {
            if is_identifier_char(c) {
                self.advance();
            } else {
                break;
            }
        }

        let s = &self.input[start..self.pos];

        // Check for boolean keywords
        match s {
            "true" => Ok(Token::True),
            "false" => Ok(Token::False),
            _ => Ok(Token::Identifier(s.to_string())),
        }
    }

    /// Peek at the next token without consuming it
    pub fn peek_token(&mut self) -> Result<Token, DxError> {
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
    pub fn tokenize_all(&mut self) -> Result<Vec<Token>, DxError> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            if matches!(token, Token::Eof) {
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
        || c == ':'
        || c == '#'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let mut lexer = Lexer::new("[]()=");
        assert_eq!(lexer.next_token().unwrap(), Token::ArrayMarker);
        assert_eq!(lexer.next_token().unwrap(), Token::ParenOpen);
        assert_eq!(lexer.next_token().unwrap(), Token::ParenClose);
        assert_eq!(lexer.next_token().unwrap(), Token::Equals);
        assert_eq!(lexer.next_token().unwrap(), Token::Eof);
    }

    #[test]
    fn test_identifier() {
        let mut lexer = Lexer::new("host port debug");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("host".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("port".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("debug".into()));
    }

    #[test]
    fn test_booleans() {
        let mut lexer = Lexer::new("true false");
        assert_eq!(lexer.next_token().unwrap(), Token::True);
        assert_eq!(lexer.next_token().unwrap(), Token::False);
    }

    #[test]
    #[allow(clippy::approx_constant)] // Using 3.14 intentionally for test data
    fn test_numbers() {
        let mut lexer = Lexer::new("42 3.14 -100 8080");
        assert_eq!(lexer.next_token().unwrap(), Token::Number(42.0));
        assert_eq!(lexer.next_token().unwrap(), Token::Number(3.14));
        assert_eq!(lexer.next_token().unwrap(), Token::Number(-100.0));
        assert_eq!(lexer.next_token().unwrap(), Token::Number(8080.0));
    }

    #[test]
    fn test_quoted_string() {
        let mut lexer = Lexer::new("\"Hello World\" \"value with spaces\"");
        assert_eq!(lexer.next_token().unwrap(), Token::QuotedString("Hello World".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::QuotedString("value with spaces".into()));
    }

    #[test]
    fn test_key_value() {
        let mut lexer = Lexer::new("host=localhost port=8080");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("host".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Equals);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("localhost".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("port".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Equals);
        assert_eq!(lexer.next_token().unwrap(), Token::Number(8080.0));
    }

    #[test]
    fn test_object_syntax() {
        let mut lexer = Lexer::new("config[host=localhost port=8080]");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("config".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::BracketOpen);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("host".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Equals);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("localhost".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("port".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Equals);
        assert_eq!(lexer.next_token().unwrap(), Token::Number(8080.0));
        assert_eq!(lexer.next_token().unwrap(), Token::BracketClose);
    }

    #[test]
    fn test_table_schema_syntax() {
        let mut lexer = Lexer::new("metrics(date views clicks)");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("metrics".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::ParenOpen);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("date".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("views".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("clicks".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::ParenClose);
    }

    #[test]
    fn test_newlines() {
        let mut lexer = Lexer::new("line1\nline2");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("line1".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Newline);
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("line2".into()));
    }

    #[test]
    fn test_special_identifiers() {
        let mut lexer = Lexer::new("/api/users alice@example.com ORD-001");
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("/api/users".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("alice@example.com".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::Identifier("ORD-001".into()));
    }

    #[test]
    fn test_escape_sequences() {
        let mut lexer = Lexer::new("\"line1\\nline2\" \"tab\\there\"");
        assert_eq!(lexer.next_token().unwrap(), Token::QuotedString("line1\nline2".into()));
        assert_eq!(lexer.next_token().unwrap(), Token::QuotedString("tab\there".into()));
    }

    #[test]
    fn test_unterminated_string() {
        let mut lexer = Lexer::new("\"unterminated");
        let result = lexer.next_token();
        assert!(matches!(result, Err(DxError::UnterminatedString { .. })));
    }
}
