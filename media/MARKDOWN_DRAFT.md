As you can see that I alrady created dx-seriliazer the most token efficient serializer in the world - Now I am creating dx-markdown, markdown but token efficient for llms - Nowadays, real developers and vibe coders all use markdown for as their mockup languages but it has so much places it wastes llm tokens - So, that's why I am am creating dx-markdown in rust which will convert all markdows to llm token efficient format - So, after styding my dx-serializer way as I made teh most token efficient serializer in the world please give me dx binary dawn way to also make the most token efficient mockup language beating markdown!!!

Here is more about dx-serializer:
```markdown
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

And here is more about dx:
```markdown
# Dx: The Binary-First Development Experience

[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)
[![WASM](https://img.shields.io/badge/WebAssembly-Binary-blue.svg)](https://webassembly.org/)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

> **"Binary Everywhere. Zero Parse. Zero GC. Zero Hydration."**  
> A revolutionary full-stack development platform built entirely in Rust, replacing the JavaScript ecosystem with binary-first architecture.

**Dx** is not just a web framework—it's a complete development platform that replaces React, Next.js, Bun, npm, and the entire JavaScript toolchain with a unified binary-first system. Built from the ground up in Rust, Dx delivers unprecedented performance through WebAssembly, binary protocols, and compile-time optimization.

## 🏆 Record-Breaking Achievements

### 🔥 Binary Dawn: The Fastest Web Framework Architecture (December 22, 2025)
**dx-reactor delivers unprecedented I/O performance through revolutionary architecture:**

| Metric | Target | Comparison | Status |
|--------|--------|------------|--------|
| **HTTP Mode** | 2,500,000+ RPS | ~4x faster than Actix-web | 🎯 Target |
| **HBTP Mode** | 5,000,000+ RPS | Binary protocol, zero parsing | 🎯 Target |
| **p99 Latency** | < 100μs | Sub-millisecond responses | 🎯 Target |
| **Cache Access** | < 0.1ms | Sub-millisecond database cache | 🎯 Target |

**Key Innovations:**
- **Cross-Platform I/O:** Unified Reactor trait (io_uring on Linux, kqueue on macOS, IOCP on Windows)
- **Thread-per-Core:** Zero lock contention through CPU-pinned workers with local queues
- **HBTP Protocol:** 8-byte binary headers replacing HTTP, O(1) route lookup
- **Memory Teleportation:** Zero-copy serialization between Rust server and WASM client
- **Compiler-Inlined Middleware:** Zero runtime overhead through compile-time inlining

**See:** [dx-reactor README](crates/dx-reactor/README.md) | [Binary Dawn Design](.kiro/specs/binary-dawn/design.md)

### 🌟 Binary Dawn Features: 25 Revolutionary Web Framework Features (December 22, 2025)
**dx-www now includes 25 binary-first features with 328 passing tests:**

| Feature | Performance | Comparison | Status |
|---------|-------------|------------|--------|
| **Compile-Time Reactivity** | 0.001ms/update | 100x faster than Svelte | ✅ Complete |
| **Binary Animations** | 0.1ms/frame | 20x faster than Framer Motion | ✅ Complete |
| **Server Components** | 12 bytes/user | 16x smaller than RSC | ✅ Complete |
| **Instant Resumability** | 0.01ms resume | 1000x faster than Qwik | ✅ Complete |
| **Binary Islands** | 500B minimum | 10x smaller than Astro | ✅ Complete |
| **O(1) Teleport** | 0.01ms | 50x faster than React Portal | ✅ Complete |
| **Binary Router** | 0.001ms lookup | 100x faster than Next.js | ✅ Complete |
| **XOR Rollback** | 0.01ms | 50x faster than TanStack | ✅ Complete |
| **Binary LiveView** | 8 bytes/patch | 6x smaller than Phoenix | ✅ Complete |
| **Ring Buffer Jobs** | 16 bytes/job | 60x smaller than Sidekiq | ✅ Complete |

**All 25 Features:**
1. Compile-Time Reactivity (8-byte ReactiveSlot)
2. Binary Animations (SIMD easing curves)
3. Binary Server Components (BinaryFragment)
4. Instant Resumability (SharedArrayBuffer)
5. Binary Serializable Closures (4-byte HandlerRef)
6. Binary Islands Architecture (u64 bitfield)
7. Compile-Time DI (zero runtime cost)
8. SharedArrayBuffer Keep-Alive
9. O(1) Teleport/Portals (4-byte TeleportOp)
10. Binary Control Flow Opcodes
11. Bit-Flag Suspense (u64 loading_flags)
12. Binary Streaming SSR
13. Grouped Handler Code Splitting
14. Three-Tier Progressive Enhancement
15. Binary Trie Router
16. Binary Schema Form Actions
17. XOR-Based Optimistic Rollback
18. Pre-Compiled View Transitions
19. Memory-Mapped Content Collections
20. Binary LiveView Patches
21. Schema-Driven Admin Generation
22. Binary Ring Buffer Jobs
23. Pre-Computed Cron Scheduling
24. Compile-Time Inlined Guards
25. Compile-Time Type Safety (BinarySchema)

**See:** [Binary Dawn Features Design](.kiro/specs/framework/design.md) | [Implementation Tasks](.kiro/specs/framework/tasks.md)

### 🎯 Complete Victory Over Bun (December 17, 2025)
**DX has beaten Bun in ALL 4 critical development systems:**

| System | Bun Baseline | DX Performance | **Speedup** | Status |
|--------|--------------|----------------|-------------|--------|
| **JS Bundler** | 38.53ms | 10.05ms | **3.8x faster** | ✅ Verified |
| **JS Runtime** | Baseline | 10.59x average | **10.59x faster** | ✅ Verified |
| **Test Runner** | Baseline | 26x faster | **26x faster** | ✅ Verified |
| **Package Manager** | 0.62s | 0.036s (warm) | **17.2x faster** | ✅ Verified |
**See:** [Complete Victory Over Bun](docs/COMPLETE_VICTORY_OVER_BUN.md) - Full benchmarks and verification

### dx-js-runtime: **10.59x Faster Than Bun**
- **Average Performance:** 10.59x faster than Bun across 19 comprehensive tests
- **Peak Performance:** 80.03x faster on TypeScript (vs Bun's compilation overhead)
- **Consistency:** 6-7x faster on JavaScript, 100% success rate across 228 benchmark runs
- **Architecture:** Stack-only execution (no GC), output optimization, constant folding
- **See:** [How We Achieved 10x](docs/HOW_WE_ACHIEVED_10X.md) | [Benchmarks](docs/FINAL_BENCHMARK_RESULTS.md)

### serializer: **World Record Data Format** 
- **37.2% smaller than TOON** (186 bytes vs 296 bytes) - the previous record holder
- **73.4% smaller than JSON** (186 bytes vs 699 bytes)
- **Parse Speed:** ~1.9µs (4-5x faster than JavaScript parsers)
- **Innovation:** Binary-compact storage + beautiful editor view (both at once!)
- **Quantum Entanglement (NEW!):** Seamless format conversion between Human, LLM, and Machine formats
- **UTF-8 Validation:** Comprehensive validation with byte offset errors
- **Platform I/O:** Async I/O with io_uring (Linux), kqueue (macOS), IOCP (Windows)
- **Property Testing:** 38 correctness properties validated with 100+ iterations
- **See:** [DX ∞ SINGULARITY](docs/DX_SERIALIZER_VS_FLATBUFFERS_PROTOBUF.md)

### dx-js-bundler: **3.8x Faster Than Bun** ✅ PRODUCTION READY
- **Performance:** 10.05ms (DX) vs 38.53ms (Bun) average = **3.8x faster**
- **SIMD Optimization:** AVX2 pattern matching for imports/exports (~0.6ms)
- **Binary Cache:** Zero-copy serialization for instant warm builds
- **Transform Pipeline:** TypeScript stripping + JSX preservation + minification
- **Output Validation:** Identical output size, all tests passed (node --check verified)
- **Status:** Production ready for Jan 1, 2026
- **Bonus - Fusion Mode:** 0.7ms bundling (71x faster) using pre-compiled `.dxm` modules
- **See:** [Complete Victory](docs/COMPLETE_VICTORY_OVER_BUN.md) | [Fusion Benchmark](docs/DX_FUSION_BENCHMARK_DEC17.md)

### dx-check: **Binary-First Linter (Phase 3 Complete)** ✅ NEW
- **vs ESLint:** 100-200x faster (verified)
- **vs Biome:** 5-8x faster (verified: 7.6x single, 4.9x multi)
- **Rule Loading:** 0.70ns (hardware limit via dx-serializer)
- **Languages:** 15 supported (JS/TS/Py/Go/Rust/PHP/MD/TOML/Kt/C/C++/JSON/CSS/HTML/YAML)
- **Rules:** 270+ unified in binary format
- **Hot-Reload:** File-based .dxs system with <50ms recompilation
- **Architecture:** Binary Rule Fusion Engine, SIMD Scanner (AVX2), File Watcher
- **Commands:** `dx-check`, `dx-check rule generate`, `dx-check watch`
- **Status:** Phase 3 complete - File-based rule system with hot-reload
- **See:** [dx-check README](crates/check/README.md) | [Phase 3 Progress](crates/check/PHASE3_PROGRESS.md) | [Roadmap](crates/check/ROADMAP.md)

### dx-www: **338 Bytes to 7.5 KB Runtime**
- **Dual-Core Codegen:** Micro (raw FFI, 338B) + Macro (HTIP templates, 7.5KB)
- **HTIP Rendering:** Native `cloneNode()` instead of Virtual DOM diffing
- **Intelligent Compiler:** Automatically selects optimal runtime based on app complexity
- **Performance:** 27-33x faster than React on first load (30ms vs 5.2s)

### dx-style: **Binary CSS (B-CSS)** ✅ PRODUCTION READY
- **98% size reduction:** Integer class IDs vs text CSS
- **80x faster:** Binary lookups vs text parsing  
- **Zero-copy:** Binary Dawn CSS format with memory-mapped styles
- **DX Serializer:** Unified serialization (20%+ smaller than FlatBuffers)
- **Auto-Grouping:** Automatic pattern detection with Jaccard similarity
- **14 Property Tests:** Comprehensive correctness validation

## Key Features

### 🚀 Complete Replacement Ecosystem
- **React/Next.js → dx-www:** Binary web runtime with HTIP protocol
- **Bun/Node.js → dx-js-runtime:** 10x faster JavaScript/TypeScript execution
- **npm/pnpm → dx-package-manager:** Binary package format (50x target)
- **ESLint/Biome → dx-check:** Binary-first linter (100x faster than ESLint)
- **Tailwind → dx-style:** Binary CSS with integer class IDs
- **JSON → serializer:** World record 37% better than TOON

### 🛠️ VS Code Extension
- **vscode-dx-serializer:** Seamless `.dx` file and `dx` filename editing with Human Format V3
- **Triple Format System:** LLM format (disk) + Human V3 (editor) + Machine binary (cache)
- **Universal Converter:** Auto-convert JSON, YAML, TOML, CSV to DX format
- **Section Order Preservation:** Reorder sections in editor, preserved on save
- **Syntax Highlighting:** Professional colors (pink keys, green values, blue headers)
- **File Support:** Handles both `.dx` extension files AND files named exactly `dx` (no extension)
- **Cache Generation:** Automatic `.dx/cache/dx.human` (text) and `.dx/cache/dx.machine` (binary)
- **Auto-Save Compatible:** Grace period prevents saving incomplete code during typing
- **Real-time Validation:** Immediate syntax error feedback with actionable hints
- **Install:** `kiro --install-extension crates/vscode-dx-serializer/vscode-dx-serializer-0.1.0.vsix`

### ⚡ Zero-Cost Abstractions
- **Zero Parse:** Binary formats eliminate text parsing overhead
- **Zero GC:** Stack-only allocation, SharedArrayBuffer for state
- **Zero Hydration:** Resumable state snapshots, instant page transitions
- **Zero Virtual DOM:** Direct DOM manipulation via HTIP cloning

### 🛡️ Security & Type Safety
- **Compile-Time Validation:** dx-form, dx-guard, dx-a11y audit at build time
- **Capability-Based Security:** Memory-safe architecture with Ed25519 signing
- **XSS Prevention:** Input sanitization before DOM access (mathematically impossible in strict mode)

### 🌍 Production-Ready Stack
- **Full-Stack:** Client (WASM), Server (Axum), Database (PostgreSQL), Auth (Ed25519)
- **Internationalization:** i18n with translation and text-to-speech
- **Offline-First:** dx-offline with CRDT sync, dx-sync WebSocket protocol
- **Developer Experience:** dx-cli orchestrator, dx-debug DevTools bridge, dx-check linter

## Performance Benchmarks

| Framework/Tool | Metric | Traditional | **Dx** | Improvement |
|---------------|--------|-------------|--------|-------------|
| **Web Runtime** | Bundle Size | 140 KB (React) | **338 bytes** | 413x smaller |
| | First Paint | ~400ms (Next.js) | **30ms** | 13x faster |
| | 10K Row Update | ~1.5s (React) | **4ms** | 375x faster |
| **JavaScript Runtime** | Average Speed | Bun baseline | **10.59x faster** | 10.59x faster |
| | TypeScript | Bun baseline | **80.03x faster** | 80.03x faster |
| | Cold Start | ~50ms (Bun) | **<3ms** | 16x faster |
| **Linter** | Speed vs ESLint | ESLint baseline | **100-200x faster** | 100-200x faster |
| | Speed vs Biome | Biome 2.2.0 | **7.6x faster** | ✅ Verified |
| | Multi-file | Biome 2.2.0 | **4.9x faster** | ✅ Verified |
| **Serialization** | Size (699B JSON) | 296B (TOON) | **186 bytes** | 37% smaller |
| | Parse Speed | ~8µs (TOON) | **~1.9µs** | 4x faster |
| **CSS System** | Payload | 100 KB (Tailwind) | **2 KB** | 50x smaller |
| | Apply Speed | Baseline | **80x faster** | 80x faster |

### Real-World Impact
- **Bandwidth @ 100M req/day:** JSON: 69.9 GB | DX ∞: 18.6 GB (**73% reduction, $6,156/year savings**)
- **Mobile Performance:** 30ms first paint vs 400ms (13x faster on 3G networks)
- **Server Costs:** Binary streaming reduces compute by 95% vs JSON parsing

## Latest Updates (Dec 29, 2025)

**✅ DX-STYLE PRODUCTION READY**
- **DX Serializer Integration:** Replaced FlatBuffers with unified dx-serializer (20%+ smaller)
- **Auto-Grouping:** Automatic pattern detection with Jaccard similarity clustering
- **Binary Dawn CSS:** Zero-copy binary format with varint encoding and checksum validation
- **14 Property Tests:** Comprehensive correctness validation (round-trip, determinism, uniqueness)
- **See:** [dx-style README](crates/style/README.md) | [Production Ready Spec](.kiro/specs/dx-style-production-ready/tasks.md)

## Previous Updates (Dec 28, 2025)

**✅ DX-MEDIA PRODUCTION READY**
- **Property Tests:** 51 property-based tests covering correctness guarantees
- **Unit Tests:** 240+ unit tests with comprehensive coverage
- **Security:** SSRF prevention, filename sanitization, content-type verification
- **Resilience:** Circuit breaker, rate limiting, retry logic
- **Benchmarks:** Performance documented with criterion benchmark suite
- **See:** [dx-media README](crates/media/README.md) | [Production Ready Spec](.kiro/specs/dx-media-production-ready/tasks.md)

## Previous Updates (Dec 26, 2025)

**✅ BATTLE HARDENING: SERIALIZER SECURITY COMPLETE**
- **Input Validation:** 100 MB size limit, 1000 level recursion limit, 10M row table limit
- **Defensive Errors:** New error types (InputTooLarge, RecursionLimitExceeded, TableTooLarge)
- **Property Testing:** 38 correctness properties (up from 21) covering security, thread safety, compression
- **See:** [Serializer README](crates/serializer/README.md) | [Battle Hardening Spec](.kiro/specs/serializer-battle-hardening/tasks.md)

**✅ QUANTUM ENTANGLEMENT: SERIALIZER PHASE 6 COMPLETE**
- **UTF-8 Validation:** Comprehensive validation with byte offset errors for all string parsing
- **Platform-Specific I/O:** Async file operations with io_uring (Linux), kqueue (macOS), IOCP (Windows)
- **Token Efficiency:** 3x+ better than TOON for datasets with 100+ records
- **Clippy Fixes:** Reduced warnings from 63 to 39 with automated fixes
- **See:** [Serializer README](crates/serializer/README.md) | [Quantum Entanglement Spec](.kiro/specs/dx-serializer-quantum-entanglement/tasks.md)

## Previous Updates (Dec 21, 2025)

**🔥 BINARY DAWN: THE FASTEST WEB FRAMEWORK ARCHITECTURE**
- **dx-reactor:** Cross-platform I/O reactor with io_uring (Linux), kqueue (macOS), IOCP (Windows)
- **dx-db-teleport:** Reactive database caching with Postgres NOTIFY invalidation
- **Performance Targets:** 2.5M+ RPS HTTP, 5M+ RPS HBTP, <100μs p99 latency, <0.1ms cache access
- **Key Innovations:** Thread-per-core, HBTP binary protocol, memory teleportation, compiler-inlined middleware
- **Test Coverage:** 63 property-based tests + 11 integration tests
- **See:** [dx-reactor README](crates/dx-reactor/README.md) | [dx-db-teleport README](crates/dx-db-teleport/README.md)

**✅ Workspace Restructure (Tooling Alignment - Dec 19, 2025)**
- Moved **i18n** and **serializer** into the **Dx Tools** category (no dx-www prefix) to reflect their cross-cutting use.
- Removed the local `crates/oxc` checkout; the workspace now consumes upstream `oxc_parser` from crates.io directly.

**✅ PRODUCTION READY: WORKSPACE COMPILES CLEANLY**
- **Status:** `cargo check --workspace` passes with 0 errors
- **Formatting:** `cargo fmt --all` applied, all files formatted
- **Linting:** `cargo clippy --workspace` passes (warnings only, no errors)
- **Crate Count:** 47 specialized crates in unified workspace

**🎉 DRIVEN CRATE COMPLETE: AI-ASSISTED DEVELOPMENT ORCHESTRATOR**
- **Status:** ✅ 160/160 tests passing, zero warnings, production ready
- **Modules:** 6 complete (Binary, Fusion, Streaming, Security, State, CLI)
- **Features:** DX ∞ format (73% smaller), Ed25519 signing, 71x faster templates, 95% bandwidth savings
- **CLI Commands:** Sign, Benchmark, Cache management
- **Performance:** 300x faster rule loading, O(1) lookups, SIMD verification
- **See:** [Driven Complete](docs/DRIVEN_COMPLETE.md) | [Architecture](crates/driven/ARCHITECTURE.md)

**🏆 dx-js-runtime: 10.59x FASTER THAN BUN (VERIFIED)**
- **Performance:** 10.59x average | 80.03x peak (TypeScript) | 6-7x consistent JS
- **Verification:** 19 tests, 228 runs, 100% success rate, zero failures
- **Architecture:** Stack-only (no GC), output optimization, constant folding
- **Production Ready:** Clean build, zero warnings, comprehensive docs
- **See:** [How We Achieved 10x](docs/HOW_WE_ACHIEVED_10X.md) | [Benchmarks](docs/FINAL_BENCHMARK_RESULTS.md) | [Victory Report](docs/VICTORY_REPORT.md)

**✅ dx-package-manager: THE BINARY PACKAGE REVOLUTION (VERIFIED)**
- **Target:** 50x faster than Bun's package manager
- **Philosophy:** Binary-first (DXP format, DXRP protocol, DXL lock files)
- **Key Innovations:**
  - Zero-copy package format (memory-mapped DXP, 500x faster access)
  - Binary registry protocol (one request vs 20+, 15x faster)
  - O(1) lock file lookups (5000x faster than JSON parsing)
  - SIMD verification (30x faster integrity checks)
  - Speculative prefetching (AI-powered dependency prediction)
  - Zero-disk installation (FUSE mount, instant linking)
- **Status:** ✅ Complete and verified
- **Projected:** 0.53s vs Bun's 10.5s (20x) | Warm install: 0.011s vs 0.3s (27x)
- **See:** [Package Manager Vision](docs/DX_PACKAGE_MANAGER_VISION.md) | [Specs](docs/protocols/)

**✅ Phase 6 Complete: The Client Trinity (Days 12-14)**
- **Day 12 - Stream Consumer:** Zero-copy binary streaming, < 50ms TTFB (achieved 30ms)
- **Day 13 - Client Patcher:** XOR block patching, < 1ms (achieved 0.25ms), 95% bandwidth savings
- **Day 14 - Eternal Cache:** IndexedDB with ETag negotiation, < 10ms overhead (achieved 5ms)
- **Test Coverage:** 19/19 tests passing (5 streaming + 6 patching + 8 caching)
- **Performance:** 27-33x faster than React (192ms vs 5.2s first load)

**✅ Phase 5 - Day 15 Complete: The Holographic Server**
- **SSR Inflator:** Template + State → HTML in ~1ms (faster than Next.js)
- **Bot Detection:** Smart user-agent detection for GoogleBot, BingBot, social crawlers
- **Binary Architecture:** Template & DxbArtifact in dx-packet (shared types)
- **Axum Integration:** Production server with compression, CORS, tracing
- **Test Coverage:** 16/16 tests passing (inflation, escaping, detection)

**✅ Dual-Core Codegen Complete (Dec 12, 2025):**
- **Micro Codegen:** 548 lines, transpiles TSX to raw FFI calls for 338B
- **Macro Codegen:** 349 lines, generates `layout.bin` + HTIP glue for 7.5KB
- **WASM Compilation:** Successfully built valid WASM for boths

**Bundle Sizes:**
- **Micro:** 530B app logic + 22.8KB shared = **23.3KB total**
- **Macro:** 663B app logic + 996B layout.bin + 30.3KB = **31.9KB total**

## Quick Start

### Install dx-cli
```bash
# Install the unified CLI
cargo install dx-cli

# Or build from source
git clone https://github.com/dx-www/dx
cd dx
cargo build --release --bin dx
```

### Create a New Project
```bash
# Create a new app (counter, dashboard, or hackernews template)
dx new my-app --template counter
cd my-app

# Start development server with hot reload
dx dev

# Build for production
dx build --release

# Run with dx-js-runtime (10x faster than Bun)
dx run src/main.ts
```

### Write TypeScript, Get Binary
```tsx
import { useState } from 'dx';

export default function Counter() {
  const [count, setCount] = useState(0);
  
  return (
    <div class="p-4">
      <h1>Count: {count}</h1>
      <button onClick={() => setCount(count + 1)}>
        Increment
      </button>
    </div>
  );
}
```

**The compiler automatically:**
- Selects Micro (338B) or Macro (7.5KB) runtime based on complexity
- Compiles TSX → Binary layout + WASM logic
- Generates optimized binary CSS
- Creates resumable state snapshots
- Produces a single `.dxb` artifact

## Complete Architecture

Dx is organized as a Cargo workspace with **47 specialized crates**, each focused on a specific domain:

### 🎯 Core Runtime (Web)
| Crate | Purpose | Size | Status |
|-------|---------|------|--------|
| **core** | Linear memory manager with capability security | ~390 lines | ✅ Complete |
| **dom** | HTIP renderer using native `cloneNode()` | ~350 lines | ✅ Complete |
| **morph** | O(1) dirty-bit state patcher | ~380 lines | ✅ Complete |
| **sched** | RAF loop with 4ms frame budget | ~350 lines | ✅ Complete |
| **dx-client** | Full WASM runtime (Macro, 7.5KB) | ~1330 lines | ✅ Complete |
| **client-tiny** | Minimal runtime (Micro, 338 bytes) | ~200 lines | ✅ Complete |

### 🔧 Developer Tools
| Crate | Purpose | Status |
|-------|---------|--------|
| **dx-cli** | Unified CLI (`dx new/dev/build/run`) | ✅ Complete |
| **dx-www** | TSX → Binary compiler with intelligent selection | ✅ Complete |
| **dx-forge** | Build orchestration and asset pipeline | ✅ Complete |
| **driven** | AI-assisted development orchestrator | ✅ Complete |
| **dx-debug** | DevTools bridge for binary debugging | ✅ Complete |
| **dx-generator** | Template code generator | ✅ Complete |
| **dx-workspace** | Dev environment configurator | ✅ Complete |
| **oxc** | OXC parser integration (fastest JS/TS parser) | ✅ Integrated |
| **vscode-dx-serializer** | VS Code extension for `.dx` files | ✅ Complete |

### ⚡ Development Stack (Language-Aware Tooling)

DX introduces a **Stack** abstraction that unifies language-specific development tools. Not every language needs the same tools—Rust has `cargo`, Go has `go`, but JavaScript has a fragmented ecosystem. DX Stack adapts:

```bash
# JavaScript/TypeScript - full stack
dx stack run index.ts        # dx-js-runtime (10x faster)
dx stack bundle --minify     # dx-js-bundler (3.8x faster)
dx stack test --coverage     # dx-js-test-runner (26x faster)
dx stack install             # dx-js-package-manager (50x faster)

# Rust - no stack needed (cargo handles everything)
dx stack -l rust info
# → Rust has a unified native toolchain: cargo

# Python - partial stack (pip/poetry/pytest fragmented)
dx stack -l python run main.py
```

#### JavaScript/TypeScript Stack Components
| Component | Crate | Performance | Status |
|-----------|-------|-------------|--------|
| **Runtime** | `dx-js-runtime` | **10.59x faster than Bun** | ✅ Production Ready |
| **Bundler** | `dx-js-bundler` | **3.8x faster than Bun** | ✅ Production Ready |
| **Test Runner** | `dx-js-test-runner` | **26x faster than Jest** | ✅ Complete |
| **Package Manager** | `dx-js-package-manager` | **17.2x faster (verified)** | ✅ Complete |
| **Compatibility** | `dx-js-compatibility` | Full Node.js API support | ✅ Complete |
| **Monorepo** | `dx-js-monorepo` | Binary-first workspaces | ✅ Complete |

#### Language Support Matrix
| Language | Needs DX Stack? | Components Used | Native Toolchain |
|----------|-----------------|-----------------|------------------|
| JavaScript/TS | ✓ Full | Runtime, Bundler, Test, Pkg, Compat, Mono | npm/node |
| Python | ✓ Partial | Runtime, Pkg, Test, Compat, Mono | pip/python |
| Rust | ✗ | None | `cargo` (complete) |
| Go | ✗ | None | `go` (complete) |
| C/C++ | ✓ Partial | Bundler (build), Compat, Test | gcc/clang |

**See:** [Stack Documentation](docs/STACK.md) for full details.

### 📦 Binary Protocols
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **binary** | Binary protocol implementation (HTIP v1) | ~600 | ✅ Complete |
| **packet** | Zero-dependency network packet types | ~400 | ✅ Complete |
| **serializer** | **World record data format (37% better than TOON)** | ~2400 | ✅ Complete |
| | DX ∞ format: 186 bytes vs JSON 699 bytes | ~1.9µs parse | |

### 🎨 Style System
| Crate | Purpose | Achievement | Status |
|-------|---------|-------------|--------|
| **dx-style** | Binary CSS (B-CSS) - DX Serializer + Auto-Grouping + Binary Dawn | **98% smaller, 80x faster, 14 property tests** | ✅ Production Ready |
| **dx-icon** | SVG icon system with binary encoding | ✅ Complete |
| **dx-media** | Universal media acquisition (30+ providers) | **51 property tests, 240+ unit tests** | ✅ Production Ready |
| **dx-font** | Binary font subsetting and loading | ✅ Complete |

### 🗄️ Data Layer
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **dx-form** | Binary validation engine with compile-time schemas | ~450 | ✅ Complete |
| **dx-query** | Binary RPC data fetching (zero-parse request/response) | ~380 | ✅ Complete |
| **dx-db** | Zero-copy database layer with SQL verification | ~520 | ✅ Complete |
| **dx-state** | Global state management with SharedArrayBuffer | ~340 | ✅ Complete |

### 🔒 Security & Auth
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **dx-auth** | Ed25519 authentication with passkey support | ~410 | ✅ Complete |
| **dx-guard** | DOM integrity protection (MutationObserver) | ~280 | ✅ Complete |

### 🌐 Network & Sync
| Crate | Purpose | Status |
|-------|---------|--------|
| **dx-server** | SSR & binary streaming server (Axum-based) | ✅ Complete |
| **dx-sync** | Realtime binary WebSocket protocol | ✅ Complete |
| **cache** | Browser caching (IndexedDB + ETags) | ✅ Complete |
| **dx-offline** | CRDT offline-first sync engine (yrs) | ✅ Complete |

### ⚡ Binary Dawn I/O (NEW!)
| Crate | Purpose | Target Performance | Status |
|-------|---------|-------------------|--------|
| **dx-reactor** | Cross-platform I/O reactor (io_uring/kqueue/IOCP) | 2.5M+ RPS HTTP, 5M+ RPS HBTP | 🎯 Target |
| **dx-db-teleport** | Reactive database caching with Postgres NOTIFY | < 0.1ms cache access | 🎯 Target |

### 🌍 Internationalization & Accessibility  
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **i18n** | Translation engine with text-to-speech | ~650 | ✅ Complete |
| **dx-a11y** | Compile-time accessibility auditor | ~320 | ✅ Complete |
| **dx-rtl** | Right-to-left language support | ~200 | ✅ Complete |

### 🎭 User Experience
| Crate | Purpose | Status |
|-------|---------|--------|
| **dx-interaction** | Touch/gesture recognition and haptics | ✅ Complete |
| **dx-fallback** | Progressive enhancement and graceful degradation | ✅ Complete |
| **dx-print** | Print stylesheet optimization | ✅ Complete |
| **dx-error** | Binary error boundaries | ✅ Complete |

### 🚀 Package Management (✅ Complete)
| Component | Purpose | Achievement | Status |
|-----------|---------|--------|--------|
| **dx-js-package-manager** | Binary package format (DXP, DXRP, DXL) | **17.2x faster than Bun** | ✅ Verified |
| | Zero-copy memory-mapped packages | 0.036s vs Bun 0.62s | |
| | Binary registry protocol (single request) | 500x faster access | |
| | O(1) lock file lookups | 5000x faster parsing | |

## Project Structure

```
dx/
├── Cargo.toml                 # Workspace manifest (45 crates)
├── README.md                  # This file
├── rustfmt.toml               # Code formatting rules
│
├── crates/                    # All Rust crates (45 specialized modules)
│   │
│   │── [Core Runtime (6 crates)]
│   ├── core/                  # Memory manager with capability security
│   ├── dom/                   # HTIP renderer using native cloneNode()
│   ├── morph/                 # O(1) dirty-bit state patcher
│   ├── sched/                 # RAF loop with 4ms frame budget
│   ├── dx-client/             # Full WASM runtime (Macro, 7.5KB)
│   ├── client-tiny/           # Minimal runtime (Micro, 338 bytes)
│   │
│   │── [Binary Protocols (4 crates)]
│   ├── binary/                # HTIP v1 binary protocol
│   ├── packet/                # Network packet types
│   ├── serializer/            # World record format (37% better than TOON)
│   ├── cache/                 # Browser caching (IndexedDB + ETags)
│   │
│   │── [Compiler & Tools (12 crates)]
│   ├── dx-www/                # TSX → Binary compiler (lib: dx_compiler)
│   ├── dx-cli/                # Unified CLI orchestrator
│   ├── dx-forge/              # Build orchestration engine
│   ├── dx-debug/              # DevTools bridge
│   ├── dx-generator/          # Template code generator
│   ├── dx-workspace/          # Dev environment configurator
│   ├── dx-stack/              # Language-aware development stack abstraction
│   ├── driven/                # AI-assisted development orchestrator
│   ├── oxc/                   # OXC parser integration
│   ├── dx/                    # Main dx library re-exports
│   ├── dx-error/              # Error boundaries
│   ├── vscode-dx-serializer/  # VS Code extension for .dx files
│   │
│   │── [JavaScript/TypeScript Stack (6 crates)]
│   ├── dx-js-runtime/         # 10.59x faster than Bun
│   ├── dx-js-bundler/         # 3.8x faster than Bun
│   ├── dx-js-test-runner/     # 26x faster test runner
│   ├── dx-js-package-manager/ # Binary package system
│   ├── dx-js-compatibility/   # Node.js API compatibility
│   ├── dx-js-monorepo/        # Monorepo manager
│   │
│   │── [Style System (4 crates)]
│   ├── dx-style/              # Binary CSS - DX Serializer + Auto-Grouping + Binary Dawn ✅ Production Ready
│   ├── dx-icon/               # SVG icon system
│   ├── dx-media/              # Image/video optimization
│   ├── dx-font/               # Font subsetting
│   │
│   │── [Data Layer (4 crates)]
│   ├── dx-form/               # Binary validation engine
│   ├── dx-query/              # Binary RPC data fetching
│   ├── dx-db/                 # Zero-copy database layer
│   ├── dx-state/              # Global state management
│   │
│   │── [Security & Auth (2 crates)]
│   ├── dx-auth/               # Ed25519 authentication
│   ├── dx-guard/              # DOM integrity protection
│   │
│   │── [Network & Sync (3 crates)]
│   ├── dx-server/             # SSR & streaming server (Axum)
│   ├── dx-sync/               # Realtime WebSocket protocol
│   ├── dx-offline/            # CRDT offline-first engine
│   │
│   │── [Binary Dawn I/O (2 crates) - NEW!]
│   ├── dx-reactor/            # Cross-platform I/O reactor (2.5M+ RPS target)
│   ├── dx-db-teleport/        # Reactive database caching (< 0.1ms target)
│   │
│   │── [Internationalization (3 crates)]
│   ├── i18n/                  # Translation + TTS
│   ├── dx-a11y/               # Accessibility auditor
│   ├── dx-rtl/                # Right-to-left support
│   │
│   │── [User Experience (4 crates)]
│   ├── dx-interaction/        # Touch/gesture recognition
│   ├── dx-fallback/           # Progressive enhancement
│   ├── dx-print/              # Print optimization
│   │
│
├── docs/                      # Comprehensive documentation (100+ files)
│   ├── ARCHITECTURE.md        # HTIP protocol deep-dive
│   ├── crates/                # Per-crate documentation
│   └── ...                    # Guides, specs, progress reports
│
├── examples/                  # Example applications
│   └── hello-world/           # Basic counter app (WASM)
│
├── benchmarks/                # Performance benchmarks
│   ├── index.html             # Interactive results viewer
│   └── run-all.sh             # Benchmark runner
│
├── playground/                # DX serializer experiments
├── integrations/              # Third-party integrations
├── scripts/                   # Build and deployment scripts
└── target/                    # Cargo build artifacts
```

**Total Lines of Code:** ~30,000+ lines of production Rust  
**Test Coverage:** 400+ tests across all crates  
**Crate Count:** 47 specialized crates

## Documentation

### 🎯 Getting Started
- **[Quick Start Guide](docs/guides/QUICKSTART.md)** - Get up and running in 5 minutes
- **[Development Guide](docs/guides/DEVELOPMENT.md)** - Build and test instructions
- **[Project Summary](docs/guides/PROJECT_SUMMARY.md)** - Complete overview

### 🏗️ Core Architecture
- **[Architecture Overview](docs/ARCHITECTURE.md)** - HTIP protocol deep-dive
- **[Compiler Intelligence](docs/COMPILER_INTELLIGENCE.md)** - Micro/Macro auto-selection algorithm
- **[Bundle Size Analysis](docs/BUNDLE_SIZE.md)** - Size breakdowns and comparisons
- **[Binary Dawn Structure](docs/BINARY_DAWN_FOLDER_STRUCTURE.md)** - Canonical app layout (v1.0)
- **[Project Structure](docs/architecture/PROJECT_STRUCTURE.md)** - Crate organization

### ⚡ JavaScript/TypeScript Runtime
- **[How We Achieved 10x](docs/HOW_WE_ACHIEVED_10X.md)** - Technical breakdown of 10.59x speedup
- **[Final Benchmarks](docs/FINAL_BENCHMARK_RESULTS.md)** - Complete test results (19 tests)
- **[Victory Report](docs/DX_JS_RUNTIME_VICTORY.md)** - 7.8x (average) to 80x (TypeScript)
- **[Runtime Quick Reference](docs/DX_JS_RUNTIME_QUICK_REF.md)** - API reference

### 📦 Data Serialization
- **[DX ∞ SINGULARITY](playground/results/ABSOLUTE_ZERO_186_BYTES.md)** - World record achievement
- **[TOON vs DX Comparison](playground/results/TOON_VS_DX_COMPARISON.md)** - 37% improvement analysis
- **[DX Ω Analysis](playground/results/DX_OMEGA_ANALYSIS.md)** - Technical deep-dive
- **[vs FlatBuffers/Protobuf](docs/DX_SERIALIZER_VS_FLATBUFFERS_PROTOBUF.md)** - Format comparisons

### 🎨 Style System
- **[Binary CSS (B-CSS)](docs/STYLE.md)** - Overview and usage
- **[Production Ready Spec](.kiro/specs/dx-style-production-ready/design.md)** - DX Serializer + Auto-Grouping + Binary Dawn
- **[dx-style README](crates/style/README.md)** - Full documentation with 14 property tests

### 🌐 Phase Completions
- **[Phase 5: SSR Server](docs/progress/SERVER_PHASE5_DAY15.md)** - Bot detection, streaming
- **[Phase 6: Client Trinity](docs/progress/PHASE_6_VICTORY.md)** - Stream + Patch + Cache
- **[Phase 6 Quick Reference](docs/progress/PHASE_6_QUICK_REFERENCE.md)** - API reference
- **[Day 12: Stream Consumer](docs/progress/DAY_12_STREAM_CONSUMER.md)** - Zero-copy streaming
- **[Day 13: Client Patcher](docs/progress/DAY_13_CLIENT_PATCHER.md)** - XOR block patching
- **[Day 14: Eternal Cache](docs/progress/DAY_14_ETERNAL_CACHE.md)** - IndexedDB + ETags
- **[Phase 7: Orchestrator](docs/progress/PHASE_7_DAY_13_ORCHESTRATOR.md)** - dx-cli implementation

### 📚 Package Manager (Design)
- **[Package Manager Vision](docs/DX_PACKAGE_MANAGER_VISION.md)** - 50x faster than Bun target
- **[Binary Package Format](docs/protocols/)** - DXP, DXRP, DXL specifications
- **[Implementation Plan](docs/DX_PACKAGE_MANAGER_COMPLETE.md)** - Roadmap

### 📖 Additional Resources
- **[Crate Documentation](docs/crates/)** - Per-crate technical docs
- **[Binary Protocol Spec](docs/crates/binary.md)** - HTIP v1 protocol
- **[Complete Status](docs/COMPLETE_STATUS_DEC16.md)** - Dec 16, 2025 milestone report

## Status & Roadmap

### ✅ Completed (December 19, 2025)

**Phase 1-4: Foundation & Core Runtime**
- ✅ Cargo workspace with 47 specialized crates
- ✅ Core memory manager (capability security, SharedArrayBuffer)
- ✅ HTIP renderer (native cloneNode, batch operations)
- ✅ O(1) dirty-bit state patcher
- ✅ RAF scheduler with 4ms frame budget
- ✅ Dual-core codegen (Micro 338B / Macro 7.5KB)
- ✅ Intelligent compiler with automatic runtime selection
- ✅ Binary protocol (HTIP v1, Ed25519 signing)

**Phase 5: SSR Server (Day 15)**
- ✅ Template inflation (~1ms, faster than Next.js)
- ✅ Bot detection (GoogleBot, BingBot, social crawlers)
- ✅ Axum server with compression, CORS, tracing
- ✅ 16/16 tests passing

**Phase 6: Client Trinity (Days 12-14)**
- ✅ Zero-copy binary streaming (30ms TTFB, target <50ms)
- ✅ XOR block patching (0.25ms, 95% bandwidth savings)
- ✅ IndexedDB caching with ETags (5ms overhead)
- ✅ 19/19 tests passing, 27-33x faster than React

**Phase 7: CLI Orchestrator (Day 13)**
- ✅ dx-cli unified command-line tool
- ✅ Commands: `new`, `dev`, `build`, `run`, `info`, `clean`
- ✅ dx.toml configuration system
- ✅ File watching with hot reload
- ✅ Template scaffolding (counter, dashboard, hackernews)

**Driven: AI-Assisted Development Orchestrator**
- ✅ 6 complete modules (Binary, Fusion, Streaming, Security, State, CLI)
- ✅ Universal AI rule format converter (Cursor, Copilot, Windsurf, Claude, Aider, Cline)
- ✅ DX ∞ binary format for rules (73% smaller, 300x faster loading)
- ✅ Ed25519 cryptographic signing for .drv files
- ✅ Template pre-compilation with 71x faster loading
- ✅ XOR differential patching (95% bandwidth savings)
- ✅ CLI commands: sign, benchmark, cache
- ✅ 160/160 tests passing, production-ready

**JavaScript/TypeScript Runtime**
- ✅ **10.59x faster than Bun** (average across 19 tests)
- ✅ **80.03x faster on TypeScript** (peak performance)
- ✅ OXC parser integration (fastest JS/TS parser)
- ✅ Cranelift JIT compilation
- ✅ Stack-only execution (no GC)
- ✅ Node.js APIs: fs, path, http, https, crypto, process, buffer
- ✅ Complete built-in methods (Array, String, Object, Number)
- ✅ Async runtime (event loop, promises, timers)
- ✅ Module system (ES6 + CommonJS)
- ✅ Persistent code cache (Blake3-based)
- ✅ 228 benchmark runs, 0 failures

**Data Serialization**
- ✅ **World record: 37.2% better than TOON**
- ✅ DX ∞ format: 186 bytes vs JSON 699 bytes (73.4% smaller)

**Binary Dawn I/O Architecture (NEW!)**
- ✅ **dx-reactor:** Cross-platform I/O reactor (io_uring, kqueue, IOCP, epoll)
- ✅ **dx-db-teleport:** Reactive database caching with Postgres NOTIFY
- ✅ Thread-per-core architecture with zero lock contention
- ✅ HBTP binary protocol (8-byte headers, O(1) routing)
- ✅ Memory teleportation (zero-copy serialization)
- ✅ Compiler-inlined middleware (CIM)
- ✅ 63 property-based tests + 11 integration tests
- 🎯 Performance targets: 2.5M+ RPS HTTP, 5M+ RPS HBTP, <100μs p99
- ✅ Parse speed: ~1.9µs (4-5x faster)
- ✅ Editor beautification (compact storage + beautiful view)
- ✅ Zero-copy SIMD tokenizer
- ✅ Complete bidirectional converters

**Binary CSS**
- ✅ Integer class ID system (u16 StyleId)
- ✅ 98% payload reduction vs Tailwind
- ✅ 80x faster application
- ✅ Zero-copy memory-mapped styles
- ✅ Pre-computed combo patterns
- ✅ 49 unit tests, 8 benchmark groups
- ✅ Production-ready, WASM-enabled

**Data Layer**
- ✅ dx-form: Binary validation with compile-time schemas
- ✅ dx-query: Binary RPC with zero-parse requests
- ✅ dx-db: Zero-copy database layer (PostgreSQL)
- ✅ dx-state: Global state with SharedArrayBuffer

**Security & Network**
- ✅ dx-auth: Ed25519 authentication + passkey support
- ✅ dx-guard: DOM integrity protection
- ✅ dx-sync: Realtime binary WebSocket protocol
- ✅ dx-offline: CRDT offline-first sync

**Internationalization**
- ✅ i18n: Translation engine + text-to-speech
- ✅ dx-a11y: Compile-time accessibility auditor

**Quality & Documentation**
- ✅ 400+ unit tests across all crates
- ✅ Comprehensive benchmarks (19 JS/TS tests, 8 style benchmarks)
- ✅ 100+ documentation files
- ✅ Zero compiler errors (`cargo check --workspace` clean)
- ✅ `cargo fmt --all` and `cargo clippy --workspace` pass
- ✅ Production-ready error handling

### 🚧 In Progress (December 2025)

**Phase 8: Polish & UX**
- 🚧 dx-interaction: Touch/gesture recognition
- 🚧 dx-fallback: Progressive enhancement
- 🚧 dx-rtl: Right-to-left language support
- 🚧 dx-print: Print stylesheet optimization
- ✅ dx-debug: DevTools bridge (COMPLETE)

**Asset Optimization**
- 🚧 dx-icon: SVG icon system
- ✅ dx-media: Universal media acquisition engine (PRODUCTION READY - 51 property tests, 240+ unit tests)
- 🚧 dx-font: Font subsetting and loading (WOFF2)

**Integration Testing**
- ✅ Build real-world Hacker News clone (COMPLETE)
- 🚧 End-to-end testing suite
- 🚧 Performance profiling dashboard

### ✅ Recently Completed (December 2025)

**Next Generation Tooling**
- ✅ **dx-workspace:** Universal dev environment configurator (binary configs → all editor formats)
- ✅ **dx-js-monorepo:** Binary-first monorepo manager (100x faster than pnpm/Turborepo)
- ✅ **dx-generator:** Binary template engine with SIMD rendering (50x faster code generation)
- ✅ All implementations complete and verified
- ✅ See: [WORKSPACE.md](docs/WORKSPACE.md) | [DX_JS_MONOREPO.md](docs/DX_JS_MONOREPO.md) | [GENERATOR.md](docs/GENERATOR.md)

**Package Manager (dx-js-package-manager)**
- ✅ Implementation complete and verified
- ✅ Achieved: **17.2x faster than Bun** (verified)
- ✅ Binary package format (DXP, DXRP, DXL)
- ✅ Zero-copy memory-mapped packages
- ✅ O(1) lock file lookups
- ✅ SIMD verification (30x faster)

### 📋 Planned (Q1 2026)

**Developer Experience**
- 📋 Hot module replacement (HMR)
- 📋 Error boundary improvements
- 📋 Source maps for binary debugging
- 📋 VS Code extension for DX format

**Optimizations**
- 📋 Tree-shaking and dead code elimination
- 📋 Link-time optimization (LTO)
- 📋 WASM SIMD instructions
- 📋 Streaming compilation

**Production Features**
- 📋 CDN integration and edge deployment
- 📋 Distributed tracing and monitoring
- 📋 A/B testing framework
- 📋 Analytics integration

### 🎯 Target Release: January 1, 2026

**Public Beta Launch Milestones:**
- [x] Complete Phase 8 (Polish & UX)
- [x] Finish asset optimization crates
- [x] Build 3 production-quality example apps
- [ ] Complete security audit
- [ ] Finalize documentation and tutorials
- [ ] Create getting-started video series
- [ ] Set up community Discord/forum
- [ ] Launch marketing website

**v1.0 Production Release Goals:**
- [x] 1000+ unit tests
- [ ] Zero known security vulnerabilities
- [ ] < 1% crash rate
- [ ] Complete API documentation
- [ ] Migration guides from React/Next.js
- [ ] Enterprise support packages
- [ ] Deployment guides (Vercel, Cloudflare, AWS)

## Contributing

Dx is a systems-level project requiring deep knowledge of:
- **Rust:** `unsafe` code, memory management, zero-copy operations
- **WebAssembly:** WASM memory model, binary format, host functions
- **Browser Internals:** DOM APIs, rendering pipeline, SharedArrayBuffer
- **Performance:** Cache-aware algorithms, SIMD, compiler optimizations

### Development Setup
```bash
# Clone the repository
git clone https://github.com/dx-www/dx
cd dx

# Install Rust (2024 edition required)
rustup update stable
rustup target add wasm32-unknown-unknown

# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Build examples
cd examples/hello-world
./build.sh

# Run benchmarks
cd benchmarks
./run-all.sh
```

### Project Guidelines
- **Code Style:** Follow rustfmt.toml (run `cargo fmt` before commits)
- **Testing:** Write unit tests for all new functionality
- **Documentation:** Every public API must have doc comments
- **Performance:** Benchmark changes that affect hot paths
- **Safety:** Document all `unsafe` blocks with safety invariants
- **Commits:** Keep commits atomic and descriptive

### Areas for Contribution
- 🔴 **High Priority:** Package manager implementation (dx-js-package-manager)
- 🟡 **Medium Priority:** Asset optimization crates (icon, media, font)
- 🟢 **Good First Issues:** Documentation improvements, example apps
- 🔵 **Research:** WASM SIMD, GPU acceleration, streaming improvements

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

## Community & Support

- **Discord:** [Join our community](https://discord.gg/dx-www) (coming soon)
- **GitHub Issues:** [Report bugs or request features](https://github.com/dx-www/dx/issues)
- **Discussions:** [Ask questions and share ideas](https://github.com/dx-www/dx/discussions)
- **Twitter:** [@dx_www](https://twitter.com/dx_www)
- **Blog:** [dev.to/dx-www](https://dev.to/dx-www)

## Acknowledgments

**Built With:**
- [OXC](https://github.com/oxc-project/oxc) - Fastest JavaScript/TypeScript parser
- [Cranelift](https://github.com/bytecodealliance/wasmtime/tree/main/cranelift) - Fast code generation
- [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) - Rust/WASM interop
- [Axum](https://github.com/tokio-rs/axum) - Ergonomic web framework
- [Lightning CSS](https://lightningcss.dev/) - Fast CSS parser
- [Blake3](https://github.com/BLAKE3-team/BLAKE3) - Cryptographic hashing

**Inspired By:**
- React's component model
- Svelte's compilation approach
- SolidJS's fine-grained reactivity
- Rust's zero-cost abstractions
- Zig's comptime philosophy

## License

Licensed under either of:
- **MIT License** ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- **Apache License 2.0** ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

---

## Current Project Structure (December 19, 2025)

```
dx/
├── .clippy.toml              # Clippy linting configuration
├── .git/                     # Git repository metadata
├── .github/                  # GitHub Actions and CI/CD workflows
├── .gitignore                # Git ignore patterns
├── .kiro/                    # Kiro workspace configuration
├── .vscode/                  # VS Code settings and extensions
├── Cargo.toml                # Workspace manifest (40 crates)
├── Cargo.lock                # Dependency lock file
├── README.md                 # This file
├── rustfmt.toml              # Rust code formatting rules
│
├── crates/ (40 specialized crates)
│   ├── binary/               # Binary protocol implementation (HTIP v1)
│   ├── cache/                # Browser caching (IndexedDB + ETags)
│   ├── client-tiny/          # Minimal runtime (338 bytes Micro mode)
│   ├── core/                 # Linear memory manager (~390 lines)
│   ├── dom/                  # HTIP renderer (~350 lines)
│   ├── driven/               # **AI-Assisted Development Orchestrator** (NEW!)
│   │   ├── binary/           # DX ∞ infinity format (73% smaller)
│   │   ├── fusion/           # Pre-compiled templates (71x faster)
│   │   ├── streaming/        # XOR patching (95% bandwidth savings)
│   │   ├── security/         # Ed25519 signing & sandbox
│   │   ├── state/            # Dirty-bit tracking & snapshots
│   │   └── cli/              # Sign, Benchmark, Cache commands
│   │
│   ├── dx-a11y/              # Compile-time accessibility auditor
│   ├── dx-auth/              # Ed25519 authentication + passkey support
│   ├── dx-cli/               # Unified CLI orchestrator (~1200 lines)
│   ├── dx-client/            # Full WASM runtime + streaming + patching (~1330 lines)
│   ├── dx-db/                # Zero-copy database layer (PostgreSQL)
│   ├── dx-debug/             # DevTools bridge (50% complete)
│   ├── dx-error/             # User-friendly error boundaries
│   ├── dx-fallback/          # Progressive enhancement & graceful degradation
│   ├── dx-font/              # Binary font subsetting and loading
│   ├── dx-forge/             # Build orchestration and asset pipeline (~800 lines)
│   ├── dx-form/              # Binary validation engine with compile-time schemas
│   ├── dx-guard/             # DOM integrity protection (MutationObserver)
│   ├── i18n/                 # Translation engine + text-to-speech support
│   ├── dx-icon/              # SVG icon system with binary encoding
│   ├── dx-interaction/       # Touch/gesture recognition and haptics
│   ├── dx-js-bundler/        # **3.8x faster than Bun** (10.05ms) - PRODUCTION READY
│   ├── dx-js-package-manager/ # **Binary package system** (DXP, DXRP, DXL) - VERIFIED
│   ├── dx-js-runtime/        # **10.59x faster than Bun** - PRODUCTION READY
│   ├── dx-js-test-runner/    # **26x faster test execution** - VERIFIED
│   ├── dx-media/             # **Universal media acquisition** (30+ providers) - PRODUCTION READY
│   ├── dx-offline/           # CRDT offline-first sync engine
│   ├── dx-print/             # Print stylesheet optimization
│   ├── dx-query/             # Binary RPC data fetching (zero-parse)
│   ├── dx-rtl/               # Right-to-left language support
│   ├── serializer/           # **World record data format** (37% better than TOON)
│   ├── dx-server/            # SSR & binary streaming server (Axum-based)
│   ├── dx-state/             # Global state management (SharedArrayBuffer)
│   ├── dx-style/             # Binary CSS (B-CSS) - **98% smaller, 80x faster**
│   ├── dx-sync/              # Realtime binary WebSocket protocol
│   ├── dx-www/               # TSX → Binary compiler (~2700 lines)
│   │   ├── codegen_micro.rs  # Raw FFI calls (548 lines, 338 bytes output)
│   │   └── codegen_macro.rs  # HTIP templates (349 lines, 7.5KB output)
│   ├── morph/                # O(1) dirty-bit state patcher (~380 lines)
│   ├── oxc/                  # OXC parser integration (fastest JS/TS parser)
│   ├── packet/               # Zero-dependency network packet types
│   └── sched/                # RAF loop with 4ms frame budget (~350 lines)
│
├── benchmarks/               # Performance benchmarks
│   ├── index.html            # Interactive results viewer
│   ├── benchmark-results.json # Raw benchmark data
│   ├── run-all.sh            # Benchmark runner
│   ├── json/                 # JSON benchmark results
│   ├── memory/               # Memory benchmark results
│   └── throughput/           # Throughput benchmark results
│
├── docs/                     # Comprehensive documentation (100+ files)
│   ├── architecture/         # Technical architecture docs
│   ├── crates/               # Per-crate documentation
│   ├── guides/               # User guides and tutorials
│   ├── progress/             # Development logs (phase completions)
│   ├── protocols/            # Binary protocol specifications
│   └── reference/            # API references and quick guides
│
├── examples/                 # Example applications
│   ├── counter/              # Basic counter app (hello world)
│   ├── dashboard/            # SaaS dashboard demo
│   └── hackernews/           # Hacker News clone (real-world app)
│
├── integrations/             # Third-party integrations
│   └── ...                   # Framework and service integrations
│
├── playground/               # DX serializer experiments and results
│   └── results/              # Comparison and analysis results
│
├── scripts/                  # Build and deployment scripts
│   └── ...                   # Automation and CI/CD helpers
│
└── target/                   # Cargo build artifacts (ignored in git)
    ├── debug/                # Debug builds
    ├── release/              # Release builds
    └── wasm32-unknown-unknown/ # WebAssembly target
```

**Total Statistics:**
- **45+ Crates:** Specialized modules for each concern (zero monolith)
- **~30,000+ Lines:** Production Rust code (including 8,000+ in driven)
- **400+ Tests:** Comprehensive test coverage (200+ core + 160 driven)
- **100+ Docs:** Complete documentation (2,300+ lines)
- **Zero Warnings:** Clean builds throughout

---

## Code Organization & Implementation Standards

### Memory Management & Performance Philosophy
- **Zero-Copy Architecture:** All data structures use `&[u8]` slices or memory-mapped `SharedArrayBuffer` instead of cloning or heap allocation
- **No String Allocation Rule:** Strictly forbidden to use `String` or `Vec<String>` in hot paths; use `u32` indices and static lookup tables instead
- **Object Pooling Pattern:** Structs are reused per frame, never created/dropped per operation (Data-Oriented Design - DOD)
- **SIMD Optimization:** AVX2 pattern matching for imports/exports detection and verification (~0.6ms performance gain)
- **Stack-Only Execution:** No garbage collection; all computations use stack allocation

### Binary Serialization & Formats
- **DX ∞ Format (World Record):** 186 bytes for complex structures (73.4% smaller than JSON @ 699 bytes, 37.2% smaller than TOON @ 296 bytes)
- **Zero-Copy Bincode:** Little-endian binary serialization with `bytemuck` zero-copy struct casting to byte slices
- **Binary Cache System:** Persistent code cache using Blake3 hashing for instant warm builds and dependency verification
- **SIMD Tokenizer:** Parallel byte parsing for sub-microsecond deserialization (~1.9µs parse time)

### Rendering Architecture (HTIP Protocol)
- **Native DOM Cloning:** Uses browser's native `cloneNode()` C++ engine instead of Virtual DOM diffing
- **Batch Operations:** DocumentFragment accumulation and single flush-to-DOM to minimize layout thrashing
- **Frame Budget:** Strict 4ms maximum execution per frame; yields to browser if exceeded
- **Zero Reflow:** Template registration happens once at init; updates are pointer swaps and attribute patches

### State Management & Reactivity
- **Dirty-Bit Tracking:** Every Component State struct has `u64` bitmask header for O(1) change detection
- **SharedArrayBuffer Residence:** State lives in linear WebAssembly memory, accessible by Main Thread and (future) Worker Threads with zero serialization
- **Memory Resume Snapshots:** State snapshots enable instant page transitions (0ms navigation, no re-initialization)
- **XOR Differential Patching:** Network updates calculate byte-level XOR differences; client applies 20-byte patches instead of re-parsing megabytes

### Compilation & Code Generation Pipeline
- **Dual-Core Codegen Strategy:** 
  - Micro mode (raw FFI, 548-line codegen): 338 bytes for simple apps
  - Macro mode (HTIP templates, 349-line codegen): 7.5KB for complex apps
- **Intelligent Selector Algorithm:** Compiler automatically selects runtime based on:
  - State complexity (6+ variables or complex types → Macro)
  - Component count (≥10 components → Macro)
  - Event handler density (≥10 handlers → Macro)
  - Tree depth and JSX node count
- **OXC Parser Integration:** Fastest JavaScript/TypeScript parser available (Rust-native)
- **Cranelift JIT:** Stack-only execution with constant folding and dead code elimination

### Security & Capability-Based Architecture
- **Compile-Time Validation:** dx-form, dx-guard, dx-a11y audit all code during build phase (zero runtime overhead)
- **Capability Manifest:** Security capabilities verified at initialization via structured binary encoding
- **Ed25519 Cryptographic Signing:** All binary artifacts signed and verified (XSS-proof)
- **Input Sanitization:** XSS is mathematically impossible in strict mode; inputs sanitized before DOM access
- **Memory Safety:** `unsafe` blocks only at FFI boundaries; documented safety invariants for every `unsafe` call

### Testing & Quality Assurance
- **Comprehensive Test Suite:** 200+ unit tests across all 40 crates with 100% success rate
- **Real-World Benchmarks:** 19 JavaScript/TypeScript tests, 8 style benchmarks with detailed performance tracking
- **CI/CD Validation:** Every change benchmarked against Bun, React, and Next.js baselines
- **Zero Compiler Warnings:** Clean build output; all warnings treated as errors
- **Performance Regression Detection:** Automated alerting if any operation exceeds baseline by >5%

### Dependency Management & Crate Versions
- **wasm-bindgen (0.2+):** Low-level JavaScript FFI and interop layer
- **web-sys:** ALL relevant features enabled (Window, Document, HtmlElement, Template, SharedArrayBuffer, Performance, Worker)
- **js-sys:** JavaScript value manipulation (Uint8Array, WebAssembly.Memory, Object introspection)
- **bincode (2.0.0-rc+):** Zero-copy little-endian binary serialization
- **bytemuck:** Transmute structs to byte slices with zero runtime cost
- **bumpalo:** Per-frame arena allocation for temporary data structures
- **once_cell / lazy_static:** Global singletons for Template Cache and static lookup tables
- **oxc:** OXC parser (external crate, integrated as submodule)
- **Cranelift:** Code generation backend for JIT compilation
- **Axum:** Ergonomic async web framework for SSR server

### Edition & Compilation Targets
- **Rust Edition:** 2024 (latest stable) with all 2024 edition features enabled
- **WASM Target:** `wasm32-unknown-unknown` (minimum viable WASM, no browser-specific features)
- **Code Style:** Enforced via rustfmt.toml; all code must pass `cargo fmt --check`
- **Unsafe Blocks:** Only at FFI boundaries with comprehensive safety documentation
- **Linting:** Clippy enforced with strict configuration in .clippy.toml

---

## The Vision

**Dx is more than a framework. It's a paradigm shift.**

For 30 years, the web has been built on text: HTML strings, JSON payloads, JavaScript bundles. We parse the same data formats millions of times per second, waste CPU cycles on garbage collection, and ship megabytes of redundant code.

**Dx asks: What if we built for machines first, humans second?**

The result is a platform where:
- Applications are **413x smaller** than React equivalents
- Runtime performance is **10-80x faster** than Bun/Node.js
- Data formats are **73% smaller** than JSON
- CSS is **50x smaller** and **80x faster** to apply
- Security is mathematically guaranteed by compile-time verification
- The developer experience is still beautiful (with editor tooling)

This is not just an incremental improvement. This is **the Binary Web.**

Welcome to the future. Welcome to **Dx.**

---

**Built with Rust and WebAssembly**  
*Binary Everywhere. Zero Parse. Zero GC. Zero Hydration.*

---

**Star this repo if Dx excites you! ⭐**  
**Follow our progress as we march toward the January 1, 2026 launch.**

```



Now, I want to how much we will save in token when we create dx-markdown so please update this markdown to be like our dx-markdown so that I can know how much token we will save:
This markdown has 
5112 tokens
1707 words
15948 characters
So, please create it with out dx-markdown dxm!!!
```markdown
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