# DX Markdown — Context Compiler for the AI Era

DX Markdown (DXM) is a **Context Compiler** that transforms standard Markdown into token-optimized output for LLMs. While TOON optimizes structured data (JSON), DX Markdown optimizes **unstructured context** (documentation, codebases, wikis) — which represents 90% of what we feed to LLMs.

## The Problem

Traditional Markdown was designed for human readability and HTML rendering. Every badge, table border, URL, and indentation costs tokens. This "token tax" adds up quickly:

- A typical README with badges: 40-60% wasted tokens
- Documentation with tables: 30-50% wasted tokens
- Code-heavy docs: 20-35% wasted tokens

## The Solution

DX Markdown compiles "Source Markdown" into "Machine Markdown" — stripping visual formatting overhead while preserving 100% semantic content.

**Target Savings:** 25-50% token reduction on typical documentation.

## Quick Example

**Input (150 tokens):**
```markdown
# MyLib

[![Build](https://img.shields.io/badge/build-passing-green)](https://ci.example.com)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Check the [installation guide](https://docs.example.com/guides/installation/v2) for details.

| Name | Role | Salary |
|------|------|--------|
| Alice | Engineer | 150000 |
| Bob | Designer | 120000 |
```

**Output (55 tokens):**
```
# MyLib

Check the installation guide for details.

<DX_DATA>
Name	Role	Salary
Alice	Engineer	150000
Bob	Designer	120000
</DX_DATA>
```

**Savings: 63%**

## Optimizations

| Optimization | Typical Savings | Description |
|--------------|-----------------|-------------|
| Tables → TSV | 40-60% | Remove borders, alignment, padding |
| URL stripping | 30-50% | Keep link text, remove URLs |
| Badge removal | 100% | Remove CI/status badges entirely |
| Dictionary | 10-30% | Replace repeated phrases with variables |
| Code minification | 20-35% | Remove comments, collapse whitespace |
| Whitespace collapse | 5-10% | Remove excessive newlines |
| Filler removal | 5-15% | Remove "In this section..." phrases |

## Usage

### Rust API

```rust
use dx_markdown::compiler::DxMarkdown;
use dx_markdown::types::CompilerConfig;

// Default optimization
let compiler = DxMarkdown::default_compiler()?;
let result = compiler.compile(input)?;

println!("Saved {}% tokens", result.savings_percent());
```

### Optimization Modes

```rust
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

### WASM (Browser)

```javascript
import init, { optimize, optimize_with_stats } from 'dx-markdown';

await init();

const output = optimize(markdownInput, 'full');
const result = optimize_with_stats(markdownInput, 'full');
console.log(`Saved ${result.savings_percent}% tokens`);
```

## Architecture

DX Markdown uses a three-pass compiler:

```
┌─────────────────────────────────────────────────────────────────┐
│                    DX Markdown Context Compiler                  │
├─────────────────────────────────────────────────────────────────┤
│  PASS 1: ANALYSIS                                               │
│  • Parse Markdown to AST (pulldown-cmark)                       │
│  • Build frequency map of words/phrases                         │
│  • Detect heavy structures (tables, badge blocks)               │
│  • Calculate token costs using tiktoken-rs                      │
├─────────────────────────────────────────────────────────────────┤
│  PASS 2: OPTIMIZATION                                           │
│  • Calculate dictionary hoisting (semantic deduplication)       │
│  • Generate variable definitions ($A, $B, $C...)                │
│  • Plan table conversions (Markdown → TSV)                      │
│  • Plan code minification by language                           │
├─────────────────────────────────────────────────────────────────┤
│  PASS 3: CODE GENERATION                                        │
│  • Emit dictionary header                                       │
│  • Transform AST nodes with optimizations                       │
│  • Strip URLs, images, badges                                   │
│  • Convert tables to TSV                                        │
│  • Minify code blocks                                           │
│  • Collapse whitespace                                          │
└─────────────────────────────────────────────────────────────────┘
```

## Performance

| Metric | Target | Notes |
|--------|--------|-------|
| Parse throughput | 100 MB/s | SIMD-accelerated |
| Compile throughput | 50 MB/s | Single thread |
| Token counting | 10 MB/s | tiktoken-rs |
| Memory usage | 2x input | Streaming available |

## Security

| Limit | Value | Purpose |
|-------|-------|---------|
| Max input size | 100 MB | Prevent memory exhaustion |
| Max recursion | 1000 levels | Prevent stack overflow |
| UTF-8 validation | Always | Prevent encoding attacks |

## Integration

### Git Repository Processing

```rust
use dx_markdown::git::{process_directory, bundle_directory};

// Process all markdown files in a repo
let result = process_directory(path, &config)?;

// Bundle into single optimized file
let bundle = bundle_directory(path, &config)?;
```

### Streaming for Large Files

```rust
let reader = File::open("large.md")?;
let mut output = File::create("optimized.md")?;
let result = compiler.compile_streaming(reader, &mut output)?;
```

## Crate Location

The DX Markdown crate is located at `crates/markdown/`.

See the [crate README](crates/markdown/README.md) for detailed API documentation.

## License

MIT / Apache-2.0
