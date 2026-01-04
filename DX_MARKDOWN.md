# DX Markdown — Context Compiler for the AI Era
DX Markdown (DXM) is a Context Compiler that transforms standard Markdown into token-optimized output for LLMs. While TOON optimizes structured data (JSON), DX Markdown optimizes unstructured context (documentation, codebases, wikis) — which represents 90% of what we feed to LLMs.
## The Problem
Traditional Markdown was designed for human readability and HTML rendering. Every badge, table border, URL, and indentation costs tokens. This "token tax" adds up quickly:
- A typical README with badges: 40-60% wasted tokens
- Documentation with tables: 30-50% wasted tokens
- Code-heavy docs: 20-35% wasted tokens
## The Solution
DX Markdown compiles "Source Markdown" into "Machine Markdown" — stripping visual formatting overhead while preserving 100% semantic content.
Target Savings: 25-50% token reduction on typical documentation.
## Quick Example
Input (150 tokens):
```markdown

[![Build](https:
[![License](https:

Check the [installation guide](https:

| Name | Role | Salary |
|------|------|--------|
| Alice | Engineer | 150000 |
| Bob | Designer | 120000 |
```
Output (55 tokens):
```
# MyLib

Check the installation guide for details.

<DX_DATA>
Name	Role	Salary
Alice	Engineer	150000
Bob	Designer	120000
</DX_DATA>
```
Savings: 63%
## Optimizations
## Usage
### Rust API
```rust
use dx_markdown::compiler::DxMarkdown;use dx_markdown::types::CompilerConfig;let compiler =DxMarkdown::default_compiler()?;let result =compiler.compile(input)?;println!("Saved {}% tokens",result.savings_percent());
```
### Optimization Modes
```rust
let config =CompilerConfig::default();let config =CompilerConfig::code();let config =CompilerConfig::docs();let config =CompilerConfig::data();let config =CompilerConfig::aggressive();
```
### WASM (Browser)
```javascript
import init,{optimize,optimize_with_stats }from 'dx-markdown';await init();const output =optimize(markdownInput,'full');const result =optimize_with_stats(markdownInput,'full');console.log(`Saved ${result.savings_percent}% tokens`);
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
## Security
## Integration
### Git Repository Processing
```rust
use dx_markdown::git::{process_directory,bundle_directory};let result =process_directory(path,&config)?;let bundle =bundle_directory(path,&config)?;
```
### Streaming for Large Files
```rust
let reader =File::open("large.md")?;let mut output =File::create("optimized.md")?;let result =compiler.compile_streaming(reader,&mut output)?;
```
## Crate Location
The DX Markdown crate is located at `crates/markdown/`.
See the crate README for detailed API documentation.
## License
MIT / Apache-2.0