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
# MyLib

[![Build](https://img.shields.io/badge/build-passing-green)](https://ci.example.com)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Check the [installation guide](https://docs.example.com/guides/installation/v2) for details.

| Name | Role | Salary |
|------|------|--------|
| Alice | Engineer | 150000 |
| Bob | Designer | 120000 |
```
Output (55 tokens):
```
# MyLib

Check the installation guide for details.

#t(Name|Role|Salary)
Alice|Engineer|150000
Bob|Designer|120000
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