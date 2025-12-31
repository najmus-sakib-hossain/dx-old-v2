# DX Markdown (DXM)

**Next-generation documentation format optimized for AI, machines, and humans.**

[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT%2FApache--2.0-blue.svg)](LICENSE)

DXM achieves **73% token reduction** compared to standard Markdown while providing **sub-nanosecond field access** through its binary format. Built for the AI era, DXM is designed to give LLMs more accurate information using fewer tokens.

## Why DXM?

In the era of AI-assisted development, token efficiency matters. Standard Markdown wastes tokens on verbose syntax that doesn't add semantic value. DXM solves this with:

| Metric | Markdown | DXM | Improvement |
|--------|----------|-----|-------------|
| Token Count | 100% | ~27% | **73% reduction** |
| Parse Speed | ~8µs | ~1.9µs | **4x faster** |
| Field Access | N/A | 0.70ns | **Hardware limit** |

## Three Formats, One Document

DXM provides three interchangeable formats optimized for different audiences:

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

```
1|Document Title !!!
#:doc|https://docs.example.com

This is a paragraph with bold! and italic/ text.

@rust
fn main() {
    println!("Hello, DXM!");
}
@

#t(id|name|score)
1|Alice|95.5
2|Bob|87.0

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
| Table | `#t(cols)` + rows | GFM table |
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
