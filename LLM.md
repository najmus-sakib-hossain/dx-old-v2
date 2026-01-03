# DX Serializer LLM Format

## Format Migration: Legacy → New dx-serializer

The extension LLM parser has been updated to support the new token-efficient dx-serializer format while maintaining backward compatibility with the legacy pipe-separated format.

### Legacy Format (Still Supported)
```
nm|dx
v|0.0.1
tt|Enhanced Developing Experience
#:js|javascript|bun-runtime
#d(id|nm|ac)
1|Alice|+
2|Bob|-
```

### New dx-serializer Format (Recommended)
```dx
config[name=dx version=0.0.1 title="Enhanced Developing Experience"]
editors=neovim zed vscode cursor
users(id name active)[
1 Alice true
2 Bob false]
```

## New Format Specification

```dx
# dx-serializer

## The World's Most Token-Efficient Serialization Format for LLMs

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-%23000000.svg?logo=rust&logoColor=white)](https://www.rust-lang.org/)

---

## 🎯 Overview

**dx-serializer** is a revolutionary data serialization format engineered specifically for Large Language Model (LLM) token efficiency. By using **spaces as separators** and **tight `key=value` binding**, dx achieves **30-50% token savings** compared to existing formats.

```
┌─────────────────────────────────────────────────────────────────┐
│  Core Principles:                                               │
│  • SPACE separates items                                        │
│  • EQUALS binds key to value tightly: key=value (no spaces!)   │
│  • QUOTES only for strings with spaces: "Hello World"          │
│  • NO commas, NO colons, NO indentation                         │
└─────────────────────────────────────────────────────────────────┘
```

---

## 📊 Benchmark Results

| Data Structure | TOON | dx-serializer | Token Savings |
|----------------|------|---------------|---------------|
| Events/Logs (nested) | 234 | 137 | **41%** |
| Metrics (tabular) | 99 | 89 | **10%** |
| Orders (deep nesting) | 158 | 110 | **30%** |
| Mixed Structures | 123 | 109 | **11%** |

---

## 🏗️ Core Design Principles

### 1. Tight `key=value` Binding (No Spaces!)

```dx
// ✅ dx way - no spaces around =
context[task="Our favorite hikes together" location=Boulder season=spring_2025]

// ❌ NOT this - spaces waste tokens
context[task = "Our favorite hikes together" location = Boulder]
```

**Why?** `key=value` is often 1 token, while `key = value` is 3+ tokens!

### 2. Space as Item Separator

```dx
// Spaces separate each key=value pair
config[host=localhost port=8080 debug=true]

// Spaces separate array items
friends=ana luis sam
```

### 3. Quoted Strings for Values with Spaces

```dx
// String without spaces - no quotes needed
name=Boulder

// String with spaces - must quote
title="Our favorite hikes together"

// In tabular data
hikes(id name distance)[
1 "Blue Lake Trail" 7.5
2 "Ridge Overlook" 9.2]
```

### 4. Zero Indentation

```dx
// ✅ dx - no indentation
logs(timestamp level message)[
"2025-01-15T10:00:00Z" info "Server started"
"2025-01-15T10:01:00Z" error "Connection failed"]
```

---

## 📖 Syntax Reference

### Objects (Key-Value Structures)

```dx
// Object with [] containing key=value pairs
// NO spaces around =
// Spaces separate pairs

config[host=localhost port=8080 debug=true]

context[task="Our favorite hikes together" location=Boulder season=spring_2025]

user[name="Alice Chen" email=alice@example.com role=admin]
```

### Simple Arrays

```dx
// Space-separated values after =
friends=ana luis sam

// Or with explicit brackets
colors[red green blue]

// Mixed types
data=42 hello true 3.14
```

### Tabular Arrays

```dx
// Schema in () with space-separated column names
// Rows with space-separated values

tableName(col1 col2 col3)[
val1 val2 val3
val1 val2 val3]
```

**Example:**
```dx
metrics(date views clicks conversions revenue)[
2025-01-01 5200 180 24 2890.5
2025-01-02 6100 220 31 3450
2025-01-03 4800 165 19 2100.25
2025-01-04 5900 205 28 3200]
```

**With quoted strings:**
```dx
hikes(id name distanceKm elevationGain companion wasSunny)[
1 "Blue Lake Trail" 7.5 320 ana true
2 "Ridge Overlook" 9.2 540 luis false
3 "Wildflower Loop" 5.1 180 sam true]
```

### Nested Objects in Arrays

```dx
// Nested schema uses () inside ()
// Data uses () for nested values

logs(timestamp level endpoint statusCode responseTime error(message retryable))[
"2025-01-15T10:23:45Z" info /api/users 200 45
"2025-01-15T10:24:12Z" error /api/orders 500 120 ("Database timeout" true)
"2025-01-15T10:25:03Z" info /api/products 200 32
"2025-01-15T10:26:47Z" warn /api/payment 429 5 ("Rate limit exceeded" true)]
```

### Complex Nested Structures

```dx
// Nested objects: use () in schema and data
// Embedded arrays: use []

orders(orderId customer(name email) items(sku quantity price)[] total status)[
(ORD-001 ("Alice Chen" alice@example.com) [(WIDGET-A 2 29.99)(GADGET-B 1 49.99)] 109.97 shipped)
(ORD-002 ("Bob Smith" bob@example.com) [(THING-C 3 15)] 45 delivered)]
```

---

## 🔤 Naming Conventions

### camelCase Keys (Required)

```dx
// ✅ Correct: camelCase - single token per name
userData(firstName lastName emailAddress createdAt)

// ❌ Avoid: snake_case - underscores waste tokens
user_data(first_name last_name email_address created_at)
```

---

## 📐 Grammar Specification

### EBNF Grammar

```ebnf
document       ::= statement+
statement      ::= object | array | assignment

(* Objects - key=value with NO spaces around = *)
object         ::= identifier '[' keyValuePairs ']'
keyValuePairs  ::= keyValue (' ' keyValue)*
keyValue       ::= identifier '=' value

(* Arrays *)
array          ::= simpleArray | tabularArray
simpleArray    ::= identifier '[' values ']'
                 | identifier '=' values

tabularArray   ::= identifier '(' schema ')' '[' NL rows ']'
schema         ::= field (' ' field)*
field          ::= identifier
                 | identifier '(' schema ')'
                 | identifier '(' schema ')' '[]'
rows           ::= row (NL row)*
row            ::= value (' ' value)*
                 | '(' value (' ' value)* ')'

(* Values *)
value          ::= primitive | nestedTuple | embeddedArray
primitive      ::= string | number | boolean | null
nestedTuple    ::= '(' value (' ' value)* ')'
embeddedArray  ::= '[' tuple+ ']'
tuple          ::= '(' value (' ' value)* ')'

(* Primitives *)
string         ::= quotedString | unquotedString
quotedString   ::= '"' [^"]* '"'
unquotedString ::= [a-zA-Z0-9_/.\-@:]+
number         ::= '-'? [0-9]+ ('.' [0-9]+)?
boolean        ::= 'true' | 'false'
null           ::= ''

identifier     ::= [a-zA-Z][a-zA-Z0-9]*
NL             ::= '\n'
```

---

## 🛠️ Implementation Guide (Rust)

### Project Structure

```
dx-serializer/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── lexer.rs
│   ├── parser.rs
│   ├── ast.rs
│   ├── serializer.rs
│   ├── deserializer.rs
│   └── error.rs
└── tests/
    └── integration.rs
```

### Core Types (`ast.rs`)

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum DxValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<DxValue>),
    Object(IndexMap<String, DxValue>),
    Table {
        name: String,
        schema: Vec<FieldDef>,
        rows: Vec<Vec<DxValue>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDef {
    pub name: String,
    pub nested: Option<Box<Vec<FieldDef>>>,
    pub is_array: bool,
}
```

### Lexer (`lexer.rs`)

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Identifier(String),
    QuotedString(String),
    Number(f64),
    Bool(bool),
    
    ParenOpen,      // (
    ParenClose,     // )
    BracketOpen,    // [
    BracketClose,   // ]
    Equals,         // =
    Newline,
    Eof,
}

pub struct Lexer<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn next_token(&mut self) -> Result<Token, DxError> {
        self.skip_spaces(); // Skip spaces between tokens
        
        match self.peek_char() {
            None => Ok(Token::Eof),
            Some('(') => { self.advance(); Ok(Token::ParenOpen) }
            Some(')') => { self.advance(); Ok(Token::ParenClose) }
            Some('[') => { self.advance(); Ok(Token::BracketOpen) }
            Some(']') => { self.advance(); Ok(Token::BracketClose) }
            Some('=') => { self.advance(); Ok(Token::Equals) }
            Some('\n') => { self.advance(); Ok(Token::Newline) }
            Some('"') => self.read_quoted_string(),
            Some(c) if c.is_ascii_digit() || c == '-' => self.read_number(),
            Some(c) if c.is_alphabetic() || c == '/' => self.read_identifier(),
            Some(c) => Err(DxError::UnexpectedChar(c)),
        }
    }
    
    fn read_quoted_string(&mut self) -> Result<Token, DxError> {
        self.advance(); // consume opening "
        let start = self.pos;
        
        while let Some(c) = self.peek_char() {
            if c == '"' {
                let s = self.input[start..self.pos].to_string();
                self.advance(); // consume closing "
                return Ok(Token::QuotedString(s));
            }
            self.advance();
        }
        
        Err(DxError::UnterminatedString)
    }
    
    fn read_identifier(&mut self) -> Result<Token, DxError> {
        let start = self.pos;
        
        while let Some(c) = self.peek_char() {
            // Stop at = for key=value parsing
            if c == '=' || c == ' ' || c == '(' || c == ')' || c == '[' || c == ']' || c == '\n' {
                break;
            }
            self.advance();
        }
        
        let s = &self.input[start..self.pos];
        
        match s {
            "true" => Ok(Token::Bool(true)),
            "false" => Ok(Token::Bool(false)),
            _ => Ok(Token::Identifier(s.to_string())),
        }
    }
}
```

### Parser (`parser.rs`)

```rust
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn parse_object(&mut self) -> Result<DxValue, DxError> {
        self.expect(Token::BracketOpen)?;
        
        let mut map = IndexMap::new();
        
        while !self.check(Token::BracketClose) {
            // Parse key=value (no spaces around =)
            let key = self.expect_identifier()?;
            self.expect(Token::Equals)?;
            let value = self.parse_value()?;
            
            map.insert(key, value);
        }
        
        self.expect(Token::BracketClose)?;
        
        Ok(DxValue::Object(map))
    }
}
```

### Serializer (`serializer.rs`)

```rust
pub struct Serializer {
    output: String,
}

impl Serializer {
    pub fn serialize(value: &DxValue) -> String {
        let mut s = Serializer { output: String::new() };
        s.write_value(value);
        s.output
    }
    
    fn write_string(&mut self, s: &str) {
        if needs_quotes(s) {
            self.output.push('"');
            self.output.push_str(s);
            self.output.push('"');
        } else {
            self.output.push_str(s);
        }
    }
    
    fn write_object(&mut self, obj: &IndexMap<String, DxValue>) {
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
    
    fn write_table(&mut self, name: &str, schema: &[FieldDef], rows: &[Vec<DxValue>]) {
        self.output.push_str(name);
        self.output.push('(');
        
        for (i, field) in schema.iter().enumerate() {
            if i > 0 {
                self.output.push(' ');
            }
            self.write_field_def(field);
        }
        
        self.output.push_str(")[\n");
        
        for row in rows {
            self.write_row(row, schema);
            self.output.push('\n');
        }
        
        self.output.push(']');
    }
}

fn needs_quotes(s: &str) -> bool {
    s.is_empty()
        || s.contains(' ')
        || s.contains('(')
        || s.contains(')')
        || s.contains('[')
        || s.contains(']')
        || s.contains('=')
        || s.contains('\n')
        || s.contains('"')
}
```

---

## 📋 Quick Reference Card

```
╔═══════════════════════════════════════════════════════════════╗
║  dx-serializer Quick Reference                                ║
╠═══════════════════════════════════════════════════════════════╣
║                                                               ║
║  KEY RULE: No spaces around = in key=value                    ║
║  ─────────────────────────────────────                        ║
║  ✅ key=value                                                 ║
║  ❌ key = value                                               ║
║                                                               ║
║  OBJECTS                                                      ║
║  name[key=value key2=value2 key3=value3]                      ║
║                                                               ║
║  SIMPLE ARRAYS                                                ║
║  items=apple banana cherry                                    ║
║                                                               ║
║  TABULAR ARRAYS                                               ║
║  name(col1 col2 col3)[                                        ║
║  val1 val2 val3                                               ║
║  val1 val2 val3]                                              ║
║                                                               ║
║  NESTED OBJECTS                                               ║
║  name(field1 nested(a b) field2)[                             ║
║  val1 (nestedA nestedB) val2]                                 ║
║                                                               ║
║  EMBEDDED ARRAYS                                              ║
║  name(field items(x y)[] field2)[                             ║
║  (val1 [(x1 y1)(x2 y2)] val2)]                                ║
║                                                               ║
║  STRINGS WITH SPACES                                          ║
║  title="Hello World"                                          ║
║                                                               ║
║  NAMING: camelCase only                                       ║
║  ─────────────────────────────────────                        ║
║  ✅ firstName lastName emailAddress                           ║
║  ❌ first_name last_name email_address                        ║
║                                                               ║
╚═══════════════════════════════════════════════════════════════╝
```

---

## 🔄 Complete Examples

### Example 1: Mixed Structure
```dx
context[task="Our favorite hikes together" location=Boulder season=spring_2025]
friends=ana luis sam
hikes(id name distanceKm elevationGain companion wasSunny)[
1 "Blue Lake Trail" 7.5 320 ana true
2 "Ridge Overlook" 9.2 540 luis false
3 "Wildflower Loop" 5.1 180 sam true]
```

### Example 2: Nested Objects
```dx
logs(timestamp level endpoint statusCode responseTime error(message retryable))[
"2025-01-15T10:23:45Z" info /api/users 200 45
"2025-01-15T10:24:12Z" error /api/orders 500 120 ("Database timeout" true)
"2025-01-15T10:25:03Z" info /api/products 200 32
"2025-01-15T10:26:47Z" warn /api/payment 429 5 ("Rate limit exceeded" true)]
```

### Example 3: Deep Nesting with Embedded Arrays
```dx
orders(orderId customer(name email) items(sku quantity price)[] total status)[
(ORD-001 ("Alice Chen" alice@example.com) [(WIDGET-A 2 29.99)(GADGET-B 1 49.99)] 109.97 shipped)
(ORD-002 ("Bob Smith" bob@example.com) [(THING-C 3 15)] 45 delivered)]
```

### Example 4: Simple Config
```dx
config[host=localhost port=8080 debug=true maxConnections=100]
database[url=postgres://localhost:5432/mydb pool=10 timeout=30]
```

---

## 🆚 Token Comparison

```
┌─────────────────────────────────────────────────────────────┐
│  key = value    →  3+ tokens  (key, space, =, space, value) │
│  key=value      →  1-2 tokens (often single token!)         │
│                                                             │
│  Savings: ~50% on key-value pairs                           │
└─────────────────────────────────────────────────────────────┘
```

---

## 🚀 Installation

```toml
[dependencies]
dx-serializer = "0.1"
```

---

## 📄 License

MIT License

---

<p align="center">
  <b>dx-serializer</b> — Tight binding. Space-separated. Token-efficient.
</p>
```




And also in our dx serializer we also have token counter for cladue, openai, gemini and other models so please use our crate serializer rust code to show the token in the status bar - And in dx config and all dxs files where we show human verison in those files at status bar first convert the llm version of the dx serializer to json and then count its token across models and then count the token in llm version of our dx seriliazer and and in put all details about dx serializer llm version how much token efficient than the json version of ther serializer!!!
So, in here at status bar we will show json code of our llm verison and so we can copy them and also put ll version to be copyed in the status bar followed by the percentance dx serilaizer llm verison is better than json version with 4 token couner with openai, claude, gemini and other with token ids
And in the dx serializer put all of those json, token ids and how much better in the cli too and also make sure in the dx serializer cli there is commands to converts multiple json, yml, toml, csv to dx serilaizer llm version in buik too!!!

