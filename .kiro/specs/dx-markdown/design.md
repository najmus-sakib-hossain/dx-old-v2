# Design Document: DX Markdown Context Compiler

## Overview

DX Markdown is a **Context Compiler** that transforms standard Markdown into token-optimized output for LLMs. Unlike formatters that make things pretty for humans, DX Markdown compiles "Source Markdown" into "Machine Markdown" — achieving 25-50% token savings while preserving 100% semantic content.

**The Insight:** 90% of what we feed LLMs is unstructured context (docs, code, wikis). TOON optimizes the 10% (structured data). DX Markdown optimizes the 90%.

**The Architecture:** Three-pass compiler with AST-based transformation, semantic deduplication, and language-aware code minification.

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    DX Markdown Context Compiler                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                        PASS 1: ANALYSIS                              │   │
│  │  • Parse Markdown to AST (pulldown-cmark)                           │   │
│  │  • Build frequency map of words/phrases                             │   │
│  │  • Detect heavy structures (tables, badge blocks)                   │   │
│  │  • Calculate token costs using tiktoken-rs                          │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                    │                                        │
│                                    ▼                                        │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                     PASS 2: OPTIMIZATION                             │   │
│  │  • Calculate dictionary hoisting (semantic deduplication)           │   │
│  │  • Generate variable definitions ($A, $B, $C...)                    │   │
│  │  • Plan table conversions (Markdown → TSV)                          │   │
│  │  • Plan code minification by language                               │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                    │                                        │
│                                    ▼                                        │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                      PASS 3: CODE GENERATION                         │   │
│  │  • Emit dictionary header                                           │   │
│  │  • Transform AST nodes with optimizations                           │   │
│  │  • Strip URLs, images, badges                                       │   │
│  │  • Convert tables to TSV                                            │   │
│  │  • Minify code blocks                                               │   │
│  │  • Collapse whitespace                                              │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                    │                                        │
│                                    ▼                                        │
│                         Token-Optimized Output                              │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Core Types (`src/types.rs`)

```rust
/// Compiler configuration
pub struct Config {
    /// Optimization mode
    pub mode: Mode,
    /// Strip URLs from links
    pub strip_urls: bool,
    /// Strip images entirely
    pub strip_images: bool,
    /// Strip badge patterns
    pub strip_badges: bool,
    /// Convert tables to TSV
    pub tables_to_tsv: bool,
    /// Enable semantic deduplication
    pub dictionary: bool,
    /// Minify code blocks
    pub minify_code: bool,
    /// Collapse whitespace
    pub collapse_whitespace: bool,
    /// Strip filler phrases
    pub strip_filler: bool,
    /// Tokenizer for counting
    pub tokenizer: TokenizerType,
}

/// Optimization modes
pub enum Mode {
    /// Strip obvious waste (badges, images, URLs)
    Full,
    /// Keep code, minimal prose
    Code,
    /// Keep explanations, minimal code
    Docs,
    /// Keep tables/lists, strip narrative
    Data,
    /// Maximum compression
    Aggressive,
}

/// Tokenizer types
pub enum TokenizerType {
    /// GPT-4, Claude (cl100k_base)
    Cl100k,
    /// GPT-4o, GPT-5 (o200k_base)
    O200k,
    /// GPT-3.5 (p50k_base)
    P50k,
}

/// Compilation result
pub struct CompileResult {
    /// Optimized output
    pub output: String,
    /// Token count before optimization
    pub tokens_before: usize,
    /// Token count after optimization
    pub tokens_after: usize,
    /// Savings breakdown by type
    pub breakdown: SavingsBreakdown,
}

/// Savings breakdown
pub struct SavingsBreakdown {
    pub tables: usize,
    pub urls: usize,
    pub images: usize,
    pub dictionary: usize,
    pub code: usize,
    pub whitespace: usize,
    pub filler: usize,
}
```

### Compiler Module (`src/compiler.rs`)

```rust
/// The main compiler
pub struct DxMarkdown {
    config: Config,
    tokenizer: Tokenizer,
}

impl DxMarkdown {
    /// Create compiler with config
    pub fn new(config: Config) -> Self;
    
    /// Compile markdown to optimized output
    pub fn compile(&self, input: &str) -> CompileResult;
    
    /// Compile with streaming for large files
    pub fn compile_streaming<R: Read, W: Write>(
        &self,
        reader: R,
        writer: &mut W,
    ) -> io::Result<CompileResult>;
}
```

### Analysis Pass (`src/analysis.rs`)

```rust
/// Analysis result from pass 1
pub struct Analysis {
    /// AST from markdown parser
    pub ast: Vec<Event>,
    /// Word/phrase frequency map
    pub frequencies: HashMap<String, usize>,
    /// Detected tables
    pub tables: Vec<TableInfo>,
    /// Detected code blocks
    pub code_blocks: Vec<CodeBlockInfo>,
    /// Detected badges/images
    pub badges: Vec<BadgeInfo>,
    /// Total token count
    pub token_count: usize,
}

/// Analyze markdown input
pub fn analyze(input: &str, tokenizer: &Tokenizer) -> Analysis;
```

### Dictionary Module (`src/dictionary.rs`)

```rust
/// Semantic deduplication dictionary
pub struct Dictionary {
    /// Variable definitions ($A -> "AuthenticationMiddleware")
    definitions: HashMap<String, String>,
    /// Reverse lookup (phrase -> $A)
    reverse: HashMap<String, String>,
    /// Next variable name
    next_var: VarGenerator,
}

impl Dictionary {
    /// Build dictionary from frequency analysis
    pub fn build(frequencies: &HashMap<String, usize>, tokenizer: &Tokenizer) -> Self;
    
    /// Check if phrase should be replaced
    pub fn should_replace(&self, phrase: &str) -> Option<&str>;
    
    /// Generate dictionary header
    pub fn header(&self) -> String;
}

/// Variable name generator ($A, $B, ... $Z, $AA, $AB, ...)
struct VarGenerator {
    current: usize,
}
```

### Table Converter (`src/table.rs`)

```rust
/// Convert markdown table to TSV
pub fn table_to_tsv(table: &TableInfo) -> String;

/// Table information
pub struct TableInfo {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub start_line: usize,
    pub end_line: usize,
}
```

### Code Minifier (`src/minify.rs`)

```rust
/// Minify code block by language
pub fn minify_code(code: &str, language: &str) -> String;

/// JavaScript/TypeScript minification
fn minify_js(code: &str) -> String;

/// Python minification (preserve indentation)
fn minify_python(code: &str) -> String;

/// JSON minification
fn minify_json(code: &str) -> String;

/// Rust minification
fn minify_rust(code: &str) -> String;

/// Generic comment stripping
fn strip_comments(code: &str) -> String;
```

### Tokenizer Module (`src/tokenizer.rs`)

```rust
use tiktoken_rs::{cl100k_base, o200k_base, p50k_base};

/// Tokenizer wrapper
pub struct Tokenizer {
    bpe: CoreBPE,
}

impl Tokenizer {
    /// Create tokenizer by type
    pub fn new(typ: TokenizerType) -> Self;
    
    /// Count tokens in text
    pub fn count(&self, text: &str) -> usize;
    
    /// Count tokens for a phrase (for dictionary decisions)
    pub fn count_phrase(&self, phrase: &str) -> usize;
}
```

### Filler Detection (`src/filler.rs`)

```rust
/// Filler phrases to strip
const FILLER_PATTERNS: &[&str] = &[
    "in this section",
    "as mentioned",
    "please note",
    "it is important to",
    "it's worth noting",
    "let's take a look",
    "we will discuss",
    "as you can see",
    "for more information",
    "refer to the documentation",
    "in order to",
    "at the end of the day",
    "that being said",
    "first and foremost",
];

/// Check if sentence is filler
pub fn is_filler(sentence: &str) -> bool;

/// Strip filler sentences from text
pub fn strip_filler(text: &str) -> String;
```

### Git Integration (`src/git.rs`)

```rust
use git2::Repository;

/// Process git repository
pub fn process_repo(
    path: &Path,
    config: &Config,
    diff_ref: Option<&str>,
) -> io::Result<CompileResult>;

/// Bundle all markdown files
pub fn bundle_repo(
    path: &Path,
    config: &Config,
) -> io::Result<String>;
```

### WASM Bindings (`src/wasm.rs`)

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn optimize(input: &str, mode: &str) -> String;

#[wasm_bindgen]
pub fn optimize_with_stats(input: &str, mode: &str) -> JsValue;

#[wasm_bindgen]
pub fn count_tokens(input: &str, tokenizer: &str) -> usize;
```

## Data Flow Examples

### Example 1: Table Conversion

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

**Savings: 64%**

### Example 2: URL Stripping

**Input (31 tokens):**
```markdown
Check the [installation guide](https://docs.example.com/guides/installation/v2) for details.
```

**Output (8 tokens):**
```
Check the installation guide for details.
```

**Savings: 74%**

### Example 3: Semantic Deduplication

**Input (150 tokens):**
```markdown
The AuthenticationMiddleware handles all authentication.
When AuthenticationMiddleware receives a request...
The AuthenticationMiddleware validates tokens...
Configure AuthenticationMiddleware in your app...
```

**Output (55 tokens):**
```
$A="AuthenticationMiddleware"
The $A handles all authentication.
When $A receives a request...
The $A validates tokens...
Configure $A in your app...
```

**Savings: 63%**

### Example 4: Code Minification

**Input (38 tokens):**
```javascript
// Fetch user data from API
async function fetchUser(userId) {
  const response = await fetch(`/api/users/${userId}`);
  return response.json();
}
```

**Output (26 tokens):**
```javascript
async function fetchUser(id){return(await fetch(`/api/users/${id}`)).json()}
```

**Savings: 32%**

### Example 5: Mode-Based Optimization

**Input (500 tokens):**
```markdown
# MyLib

MyLib is a powerful library for doing things efficiently.

## Installation

To install, run the following command:

```bash
npm install mylib
```

## Usage

Here's how to use it:

```js
import { thing } from 'mylib'
thing()
```
```

**Output with `--mode=code` (85 tokens):**
```markdown
# MyLib
## Installation
npm install mylib
## Usage
import{thing}from'mylib';thing()
```

**Savings: 83%**

## Correctness Properties

### Property 1: Semantic Preservation

*For any* valid Markdown input, the compiled output SHALL contain all semantic content (text, headers, code logic) from the input.

### Property 2: Token Reduction

*For any* Markdown input with tables, URLs, or repeated phrases, the compiled output SHALL have fewer tokens than the input.

### Property 3: Dictionary Correctness

*For any* dictionary variable `$X` in the output, there SHALL exist a definition `$X="value"` in the dictionary header.

### Property 4: Table Integrity

*For any* table converted to TSV, the output SHALL contain the same number of rows and columns as the input.

### Property 5: Code Validity

*For any* minified code block, the output SHALL be syntactically valid in the source language (where determinable).

### Property 6: Idempotence

*For any* input, compiling twice SHALL produce the same output as compiling once.

### Property 7: UTF-8 Preservation

*For any* UTF-8 input, the output SHALL be valid UTF-8 with all non-ASCII characters preserved.

## Error Handling

```rust
pub enum CompileError {
    /// Input too large
    InputTooLarge { size: usize, max: usize },
    /// Invalid UTF-8
    InvalidUtf8 { position: usize },
    /// IO error
    Io(std::io::Error),
    /// Git error
    Git(git2::Error),
}
```

## File Structure

```
crates/markdown/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs           # Public API
│   ├── compiler.rs      # Main compiler
│   ├── analysis.rs      # Pass 1: Analysis
│   ├── dictionary.rs    # Semantic deduplication
│   ├── table.rs         # Table → TSV conversion
│   ├── minify.rs        # Code minification
│   ├── tokenizer.rs     # Token counting
│   ├── filler.rs        # Filler phrase detection
│   ├── git.rs           # Git integration
│   ├── wasm.rs          # WASM bindings
│   └── error.rs         # Error types
├── tests/
│   ├── compiler_tests.rs
│   ├── dictionary_tests.rs
│   ├── table_tests.rs
│   ├── minify_tests.rs
│   └── props/           # Property tests
└── benches/
    └── compiler_bench.rs
```

## CLI Design

```
dxmd 1.0.0
Token-optimized markdown for LLMs

USAGE:
    dxmd [OPTIONS] [INPUT]

ARGS:
    <INPUT>    Input file (or stdin if omitted)

OPTIONS:
    -o, --output <FILE>      Output file (stdout if omitted)
    -m, --mode <MODE>        Optimization mode [default: full]
                             [possible values: full, code, docs, data, aggressive]
    -t, --tokenizer <TOK>    Tokenizer for counting [default: cl100k]
                             [possible values: cl100k, o200k, p50k]
        --stats              Show before/after token counts
        --stream             Stream processing for large files
        --git <PATH>         Process git repository
        --git-diff <REF>     Process only changed files since ref
        --bundle             Bundle all files into single output
        --keep-urls          Keep URLs in links
        --no-dictionary      Disable semantic deduplication
        --no-minify-code     Keep code blocks as-is
        --keep-filler        Keep filler phrases
    -v, --verbose            Verbose output
    -h, --help               Print help
    -V, --version            Print version

EXAMPLES:
    dxmd README.md --stats
    dxmd --mode=code src/ --bundle -o context.md
    cat docs.md | dxmd --mode=aggressive | llm
    dxmd --git . --git-diff main --bundle | pbcopy
```

## Benchmarks

### Target Performance

| Operation | Target | Measurement |
|-----------|--------|-------------|
| Parse throughput | 100 MB/s | criterion |
| Compile throughput | 50 MB/s | criterion |
| Token counting | 10 MB/s | criterion |
| Memory usage | 2x input | heaptrack |

### Token Savings Targets

| Optimization | Typical Savings |
|--------------|-----------------|
| Tables → TSV | 40-60% per table |
| URL stripping | 30-50% per link |
| Image/badge removal | 100% per badge |
| Dictionary | 10-30% on verbose docs |
| Code minification | 20-35% per block |
| Whitespace collapse | 5-10% |
| Filler removal | 5-15% |
| **Combined** | **25-50%** |

## Integration with DX Ecosystem

- **dx-cli**: Add `dx markdown` subcommand
- **dx-serializer**: Share tokenizer utilities
- **VS Code extension**: Real-time token count display
- **CI/CD**: Pre-commit hook for context optimization
