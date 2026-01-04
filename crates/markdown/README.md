# DX Markdown (DXM)

**Context Compiler for the AI Era — Token-optimized documentation for LLMs.**

[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT%2FApache--2.0-blue.svg)](LICENSE)

DXM is a **Context Compiler** that transforms standard Markdown into token-optimized output for LLMs. It achieves **25-50% token reduction** on typical documentation through semantic deduplication, table conversion, URL stripping, and code minification.

## Why DXM?

In the era of AI-assisted development, token efficiency matters. Standard Markdown wastes tokens on verbose syntax that doesn't add semantic value. DXM solves this with:

| Optimization | Typical Savings |
|--------------|-----------------|
| Tables → TSV | 40-60% per table |
| URL stripping | 30-50% per link |
| Badge removal | 100% per badge |
| Dictionary | 10-30% on verbose docs |
| Code minification | 20-35% per block |
| Whitespace collapse | 5-10% |
| **Combined** | **25-50%** |

## Quick Start

```rust
use dx_markdown::compiler::DxMarkdown;
use dx_markdown::types::CompilerConfig;

// Create compiler with default settings
let compiler = DxMarkdown::default_compiler()?;

// Compile markdown
let result = compiler.compile(input)?;

println!("Before: {} tokens", result.tokens_before);
println!("After: {} tokens", result.tokens_after);
println!("Saved: {:.1}%", result.savings_percent());
```

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
dx-markdown = { path = "crates/markdown" }
```

## Context Compiler Features

### Optimization Modes

```rust
use dx_markdown::types::{CompilerConfig, CompilerMode};

// Full optimization (default)
let config = CompilerConfig::default();

// Code-focused: keep code, minimal prose
let config = CompilerConfig::code();

// Docs-focused: keep explanations, minimal code
let config = CompilerConfig::docs();

// Data-focused: keep tables/lists, strip narrative
let config = CompilerConfig::data();

// Aggressive: maximum compression
let config = CompilerConfig::aggressive();
```

### Table Conversion

Tables are converted to TSV format for 40-60% token savings:

**Input (67 tokens):**
```markdown
| Name | Role | Salary |
|------|------|--------|
| Alice | Engineer | 150000 |
| Bob | Designer | 120000 |
```

**Output (24 tokens):**
```
<DX_DATA>
Name	Role	Salary
Alice	Engineer	150000
Bob	Designer	120000
</DX_DATA>
```

### URL Stripping

URLs are stripped from links, keeping only the text:

**Input:** `Check the [documentation](https://docs.example.com/guides/installation/v2)`
**Output:** `Check the documentation`

### Semantic Deduplication (Dictionary)

Repeated phrases are replaced with variables:

**Input:**
```
The AuthenticationMiddleware handles all authentication.
When AuthenticationMiddleware receives a request...
```

**Output:**
```
$A="AuthenticationMiddleware"
The $A handles all authentication.
When $A receives a request...
```

### Code Minification

Code blocks are minified by language:

```rust
let config = CompilerConfig {
    minify_code: true,
    ..Default::default()
};
```

Supports: JavaScript, TypeScript, Python, Rust, JSON

### Streaming Support

Process large files efficiently:

```rust
use std::io::Cursor;

let reader = Cursor::new(large_input);
let mut output = Vec::new();
let result = compiler.compile_streaming(reader, &mut output)?;
```

### Git Repository Processing

Process entire repositories:

```rust
use dx_markdown::git::{process_directory, bundle_directory};

// Process all markdown files
let result = process_directory(path, &config)?;

// Bundle into single file
let bundle = bundle_directory(path, &config)?;
```

### WASM Support

Use in browsers with WebAssembly:

```javascript
import init, { optimize, optimize_with_stats } from 'dx-markdown';

await init();

const output = optimize(markdownInput, 'full');
const result = optimize_with_stats(markdownInput, 'full');
console.log(`Saved ${result.savings_percent}% tokens`);
```

## Three Formats, One Document

DXM also provides three interchangeable formats optimized for different audiences:

| Format | Audience | Use Case |
|--------|----------|----------|
| **LLM Format** | AI Systems | Token-optimized text for minimal context usage |
| **Human Format** | Developers | Beautiful, readable format with Unicode tables |
| **Machine Format** | Runtime | Zero-copy binary with sub-nanosecond access |

## Quick Start

```rust
use dx_markdown::{DxmParser, LlmSerializer, HumanFormatter};
use dx_markdown::{llm_to_human, human_to_llm, llm_to_machine};

// Parse DXM LLM format
let input = "1|Hello World\nThis is a paragraph.";
let doc = DxmParser::parse(input)?;

// Convert between formats
let human = llm_to_human(input)?;      // LLM → Human
let llm = human_to_llm(&human)?;       // Human → LLM
let binary = llm_to_machine(input)?;   // LLM → Binary

// Serialize with options
let serializer = LlmSerializer::new()
    .with_brain_header()
    .with_auto_refs();
let output = serializer.serialize(&doc);
```

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
dx-markdown = { path = "crates/markdown" }
```

## Format Syntax

### LLM Format (Token-Optimized)

Uses DX Serializer LLM format - the most token-efficient serialization:

```
1|Document Title !!!
#:doc|docs.example.com

This is a paragraph with bold! and italic/ text.

@rust
fn main() {
    println!("Hello, DXM!");
}
@

t:2(id,name,score)[
1,Alice,95.5
2,Bob,87.0]

#!This is a warning block
#?This is a FAQ block
#>This is a quote

*item1,item2,item3
```

### Syntax Reference

| Element | LLM Syntax | Markdown Equivalent |
|---------|------------|---------------------|
| Header Level 1-6 | `1\|Title` to `6\|Title` | `# Title` to `###### Title` |
| Bold | `word!` | `**word**` |
| Italic | `word/` | `*word*` |
| Strikethrough | `word~` | `~~word~~` |
| Inline Code | `word@` | `` `word` `` |
| Reference Def | `#:key\|value` | `[key]: value` |
| Reference Use | `^key` | `[key]` |
| Code Block | `@lang ... @` | ` ```lang ... ``` ` |
| Table | `t:N(cols)[rows]` | GFM table |
| Warning | `#!text` | `> **Warning:** text` |
| FAQ | `#?text` | `> **FAQ:** text` |
| Quote | `#>text` | `> text` |
| Info | `#itext` | `> **Note:** text` |
| Example | `#xtext` | `> **Example:** text` |
| List (compressed) | `*a,b,c` | `- a\n- b\n- c` |
| Priority Critical | `!!!` | N/A |
| Priority Important | `!!` | N/A |
| Priority Low | `!` | N/A |

## Features

### Brain Header (AI Query Planning)

The Brain Header provides document topology for LLMs to plan their reading strategy:

```
@dxm|1.0
@meta|tokens:150|sections:5|refs:3
@priority|!!!:2|!!:3|!:1
```

### Priority-Based Content Filtering

Filter content by importance level for context-aware AI consumption:

```rust
let serializer = LlmSerializer::new()
    .with_priority_filter(Priority::Important);
let filtered = serializer.serialize(&doc);
// Low-priority content is collapsed to summaries
```

### Reference Hoisting

Automatically deduplicate repeated URLs:

```rust
let serializer = LlmSerializer::new().with_auto_refs();
// Repeated URLs become references: ^A, ^B, etc.
```

### Token Efficiency Analysis

Compare DXM vs Markdown token counts:

```rust
use dx_markdown::{compare_efficiency, TokenDistribution};

let efficiency = compare_efficiency(&doc);
println!("DXM: {} tokens", efficiency.dxm_tokens);
println!("Markdown: {} tokens", efficiency.markdown_tokens);
println!("Reduction: {:.1}%", efficiency.reduction_percent);

let dist = TokenDistribution::analyze(&doc);
println!("Headers: {} tokens", dist.headers);
println!("Code blocks: {} tokens", dist.code_blocks);
```

### Markdown Interoperability

Seamlessly convert between DXM and CommonMark/GFM:

```rust
use dx_markdown::{MarkdownParser, to_markdown};

// Markdown → DXM
let doc = MarkdownParser::parse("# Hello\n\nWorld")?;

// DXM → Markdown
let markdown = to_markdown(&doc);
```

### Binary Format (Zero-Copy)

Sub-nanosecond field access with the machine format:

```rust
use dx_markdown::{BinaryBuilder, BinaryReader};

// Build binary
let binary = BinaryBuilder::build(&doc);

// Read with zero-copy access
let mut reader = BinaryReader::new(&binary)?;
let doc = reader.read_document()?;
```

### SIMD-Accelerated Parsing

Optimized byte scanning using SIMD instructions:

```rust
use dx_markdown::simd::{find_byte, find_delimiter, is_simd_available};

if is_simd_available() {
    // Uses AVX2/SSE on x86_64, NEON on ARM
    let pos = find_delimiter(input.as_bytes());
}
```

### Unicode Table Rendering

Beautiful tables with box-drawing characters:

```rust
use dx_markdown::{TableRenderer, TableRendererConfig};

let renderer = TableRenderer::with_config(TableRendererConfig {
    unicode: true,
    padding: 1,
    align_numbers_right: true,
});
let output = renderer.render(&table);
```

Output:
```
┌────┬───────┬───────┐
│ id │ name  │ score │
├────┼───────┼───────┤
│  1 │ Alice │  95.5 │
│  2 │ Bob   │  87.0 │
└────┴───────┴───────┘
```

### Holographic Git Integration

Work with rich `.dxm` files locally while GitHub sees standard `.md`:

```bash
# Initialize DXM support in a repository
dx dxm init

# Git automatically uses filters
git add README.dxm  # Clean filter: DXM → MD
git checkout        # Smudge filter: MD → DXM
```

## API Reference

### Core Types

| Type | Description |
|------|-------------|
| `DxmDocument` | Internal AST representation |
| `DxmParser` | LLM format parser |
| `HumanParser` | Human format parser |
| `MarkdownParser` | CommonMark/GFM parser |
| `LlmSerializer` | Token-optimized serializer |
| `HumanFormatter` | Human-readable formatter |
| `BinaryBuilder` | Binary format writer |
| `BinaryReader` | Zero-copy binary reader |
| `TableRenderer` | Unicode/ASCII table renderer |
| `TokenCounter` | Token counting utility |

### Conversion Functions

```rust
// Direct conversions
llm_to_human(input: &str) -> Result<String>
human_to_llm(input: &str) -> Result<String>
llm_to_machine(input: &str) -> Result<Vec<u8>>
machine_to_llm(input: &[u8]) -> Result<String>
human_to_machine(input: &str) -> Result<Vec<u8>>
machine_to_human(input: &[u8]) -> Result<String>

// Document-based conversions
doc_to_llm(doc: &DxmDocument) -> String
doc_to_human(doc: &DxmDocument) -> String
doc_to_machine(doc: &DxmDocument) -> Vec<u8>

// Auto-detection
detect_format(input: &[u8]) -> FormatType
auto_parse(input: &[u8]) -> Result<DxmDocument>
```

### Node Types

| Node | Description |
|------|-------------|
| `Header` | Headers with level 1-6 and optional priority |
| `Paragraph` | Text with inline formatting |
| `CodeBlock` | Fenced code with language annotation |
| `Table` | Typed schema with data rows |
| `List` | Ordered/unordered with nesting support |
| `SemanticBlock` | Warning, FAQ, Quote, Info, Example |
| `HorizontalRule` | Section separator |

### Inline Types

| Inline | Description |
|--------|-------------|
| `Text` | Plain text |
| `Bold` | Bold formatting |
| `Italic` | Italic formatting |
| `Strikethrough` | Strikethrough formatting |
| `Code` | Inline code |
| `Reference` | Reference usage (`^key`) |
| `Link` | Hyperlink with optional title |
| `Image` | Image with alt text |

## Error Handling

DXM provides detailed error messages with location information:

```rust
use dx_markdown::ParseError;

match DxmParser::parse(input) {
    Ok(doc) => { /* success */ }
    Err(e) => {
        println!("Error at {}:{}: {}", e.line, e.column, e.message);
        for hint in &e.suggestions {
            println!("  hint: {}", hint);
        }
    }
}
```

### Error Types

| Error | Description |
|-------|-------------|
| `ParseError` | Parse failure with location and suggestions |
| `ConvertError` | Format conversion failure |
| `BinaryError` | Binary format corruption or version mismatch |

## Security Limits

| Limit | Value | Purpose |
|-------|-------|---------|
| `MAX_INPUT_SIZE` | 100 MB | Prevents memory exhaustion |
| `MAX_RECURSION_DEPTH` | 1000 | Prevents stack overflow |
| `MAX_TABLE_ROWS` | 10 million | Prevents DoS attacks |

## Property-Based Testing

DXM includes comprehensive property-based tests using `proptest`:

```rust
// Example: Unicode table structure property
proptest! {
    fn prop_unicode_table_structure(table in arb_table()) {
        let output = renderer.render(&table);
        assert!(output.contains('┌')); // Top-left corner
        assert!(output.contains('┘')); // Bottom-right corner
    }
}
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `dx-serializer` | Core serialization infrastructure |
| `thiserror` | Error type derivation |
| `memchr` | SIMD-accelerated byte searching |
| `proptest` | Property-based testing (dev) |

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](../../CONTRIBUTING.md) for guidelines.
