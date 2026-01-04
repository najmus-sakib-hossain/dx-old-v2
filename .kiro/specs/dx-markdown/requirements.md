# Requirements Document: DX Markdown Context Compiler

## Introduction

DX Markdown is a **Context Compiler** for the AI era. While TOON optimizes structured data (JSON), DX Markdown optimizes **unstructured context** (documentation, codebases, wikis) — which represents 90% of what we feed to LLMs.

Traditional Markdown was designed for human readability and HTML rendering. DX Markdown compiles "Source Markdown" into "Machine Markdown" — stripping visual formatting overhead while preserving 100% semantic content.

**Key Insight:** Markdown is the "lingua franca" of LLM communication. Every badge, table border, URL, and indentation costs tokens. DX Markdown eliminates this "token tax" through multi-pass compilation.

**Target Savings:** 25-50% token reduction on typical documentation, up to 63% on badge/table-heavy READMEs.

## Glossary

- **DXM**: DX Markdown Context Compiler
- **Source Markdown**: Standard CommonMark/GFM input
- **Machine Markdown**: Token-optimized output for LLMs
- **Dictionary**: Variable definitions for repeated phrases (semantic deduplication)
- **Token Tax**: Overhead from visual formatting that provides no semantic value to LLMs
- **Brain Header**: Optional metadata section for LLM query planning
- **Mode**: Optimization profile (full, code, docs, data, aggressive)

## Requirements

### Requirement 1: Markdown Input Parsing

**User Story:** As a developer, I want to feed any standard Markdown file to DX Markdown, so that I can optimize my existing documentation without rewriting.

#### Acceptance Criteria

1. WHEN a valid CommonMark document is provided, THE DXM_Parser SHALL parse it into an AST
2. WHEN a GitHub Flavored Markdown (GFM) document is provided, THE DXM_Parser SHALL handle tables, task lists, strikethrough, and autolinks
3. WHEN parsing code blocks, THE DXM_Parser SHALL preserve language annotations
4. WHEN parsing nested structures, THE DXM_Parser SHALL maintain hierarchy up to 100 levels deep
5. IF invalid Markdown syntax is encountered, THEN THE DXM_Parser SHALL pass through content unchanged (graceful degradation)

### Requirement 2: Table to TSV/CSV Conversion

**User Story:** As an LLM consumer, I want tables converted to compact format, so that I save 40-60% tokens on tabular data.

#### Acceptance Criteria

1. WHEN a Markdown table is encountered, THE DXM_Compiler SHALL convert it to tab-separated values (TSV)
2. WHEN converting tables, THE DXM_Compiler SHALL remove alignment row (`|---|:---:|---:|`)
3. WHEN converting tables, THE DXM_Compiler SHALL remove cell padding whitespace
4. WHEN converting tables, THE DXM_Compiler SHALL preserve header row as first line
5. WHEN a table has fewer than 3 rows, THE DXM_Compiler SHALL keep inline format
6. THE TSV output SHALL use `<DX_DATA>` markers for explicit LLM parsing signals

### Requirement 3: URL and Image Stripping

**User Story:** As an LLM consumer, I want URLs and images removed when not needed, so that I save 30-50% tokens on link-heavy documents.

#### Acceptance Criteria

1. WHEN a Markdown link `[text](url)` is encountered, THE DXM_Compiler SHALL output only `text` (strip URL)
2. WHEN a Markdown image `![alt](url)` is encountered, THE DXM_Compiler SHALL remove it entirely
3. WHEN a badge pattern `[![...](...)` is encountered, THE DXM_Compiler SHALL remove it entirely
4. WHEN `--keep-urls` flag is set, THE DXM_Compiler SHALL preserve URLs
5. WHEN a reference-style link is encountered, THE DXM_Compiler SHALL strip the reference definition

### Requirement 4: Semantic Deduplication (Dictionary)

**User Story:** As an LLM consumer, I want repeated phrases compressed, so that I save tokens on verbose documentation.

#### Acceptance Criteria

1. WHEN a word/phrase appears 3+ times AND is longer than 5 characters, THE DXM_Compiler SHALL consider it for dictionary hoisting
2. WHEN dictionary hoisting is beneficial (saves tokens), THE DXM_Compiler SHALL define `$A="phrase"` and replace occurrences with `$A`
3. THE DXM_Compiler SHALL use single-character variables ($A-$Z, then $AA-$ZZ)
4. THE DXM_Compiler SHALL output dictionary definitions at document start
5. WHEN `--no-dictionary` flag is set, THE DXM_Compiler SHALL skip deduplication
6. THE DXM_Compiler SHALL use actual tokenizer (tiktoken) to calculate savings, not character count

### Requirement 5: Code Block Minification

**User Story:** As an LLM consumer, I want code blocks minified, so that I save 20-35% tokens on code-heavy documentation.

#### Acceptance Criteria

1. WHEN a code block with language annotation is encountered, THE DXM_Compiler SHALL apply language-aware minification
2. FOR JavaScript/TypeScript code, THE DXM_Compiler SHALL remove comments and collapse whitespace
3. FOR Python code, THE DXM_Compiler SHALL remove comments and docstrings (preserve indentation)
4. FOR JSON code, THE DXM_Compiler SHALL minify to single line
5. FOR Rust code, THE DXM_Compiler SHALL remove comments and collapse whitespace
6. WHEN `--no-minify-code` flag is set, THE DXM_Compiler SHALL preserve code as-is
7. THE DXM_Compiler SHALL preserve triple backticks (helps LLM parse code context)

### Requirement 6: Whitespace Collapse

**User Story:** As an LLM consumer, I want unnecessary whitespace removed, so that I save 5-10% tokens.

#### Acceptance Criteria

1. WHEN multiple consecutive newlines are encountered, THE DXM_Compiler SHALL collapse to single newline
2. WHEN trailing whitespace is encountered, THE DXM_Compiler SHALL remove it
3. WHEN horizontal rules (`---`, `***`, `___`) are encountered, THE DXM_Compiler SHALL replace with single newline
4. THE DXM_Compiler SHALL preserve single newlines between paragraphs

### Requirement 7: Filler Phrase Removal

**User Story:** As an LLM consumer, I want filler phrases removed, so that I get higher signal-to-noise ratio.

#### Acceptance Criteria

1. WHEN sentences starting with filler phrases are encountered, THE DXM_Compiler SHALL remove them
2. Filler phrases include: "In this section", "As mentioned", "Please note", "It is important to", "Let's take a look", "As you can see", "For more information"
3. WHEN `--keep-filler` flag is set, THE DXM_Compiler SHALL preserve filler phrases
4. THE DXM_Compiler SHALL not remove filler phrases inside code blocks

### Requirement 8: Mode-Based Optimization

**User Story:** As a developer, I want different optimization profiles, so that I can optimize for my specific use case.

#### Acceptance Criteria

1. WHEN `--mode=full` is set, THE DXM_Compiler SHALL apply all optimizations except aggressive ones
2. WHEN `--mode=code` is set, THE DXM_Compiler SHALL keep code blocks, strip prose to headers only
3. WHEN `--mode=docs` is set, THE DXM_Compiler SHALL keep explanations, strip code examples
4. WHEN `--mode=data` is set, THE DXM_Compiler SHALL keep tables/lists, strip narrative
5. WHEN `--mode=aggressive` is set, THE DXM_Compiler SHALL apply maximum compression

### Requirement 9: Token Counting and Statistics

**User Story:** As a developer, I want to see token savings, so that I can verify the optimization is working.

#### Acceptance Criteria

1. WHEN `--stats` flag is set, THE DXM_Compiler SHALL output before/after token counts
2. THE DXM_Compiler SHALL use tiktoken-compatible tokenizer (cl100k_base, o200k_base)
3. THE DXM_Compiler SHALL report savings percentage
4. THE DXM_Compiler SHALL report breakdown by optimization type (tables, URLs, dictionary, etc.)

### Requirement 10: Streaming and Large File Support

**User Story:** As a developer, I want to process large files efficiently, so that I can optimize entire codebases.

#### Acceptance Criteria

1. WHEN `--stream` flag is set, THE DXM_Compiler SHALL process input in chunks
2. THE DXM_Compiler SHALL handle files up to 100MB
3. THE DXM_Compiler SHALL use no more than 2x input size in memory
4. THE DXM_Compiler SHALL process at least 50MB/s throughput

### Requirement 11: Git Repository Processing

**User Story:** As a developer, I want to process entire repositories, so that I can create optimized context bundles.

#### Acceptance Criteria

1. WHEN `--git <path>` is provided, THE DXM_Compiler SHALL process all Markdown files in repository
2. WHEN `--git-diff <ref>` is provided, THE DXM_Compiler SHALL process only changed files since ref
3. WHEN `--bundle` flag is set, THE DXM_Compiler SHALL output single concatenated file
4. THE DXM_Compiler SHALL include file paths as headers in bundle output

### Requirement 12: CLI Interface

**User Story:** As a developer, I want a simple CLI, so that I can integrate DX Markdown into my workflow.

#### Acceptance Criteria

1. THE CLI SHALL accept input file as positional argument or stdin
2. THE CLI SHALL output to stdout by default, or file with `-o` flag
3. THE CLI SHALL support `--mode`, `--stats`, `--stream`, `--git`, `--bundle` flags
4. THE CLI SHALL support `--tokenizer` flag to select tokenizer (cl100k, o200k, p50k)
5. THE CLI SHALL support `--keep-urls`, `--no-dictionary`, `--no-minify-code`, `--keep-filler` flags

### Requirement 13: WASM Build

**User Story:** As a web developer, I want to use DX Markdown in the browser, so that I can build web-based tools.

#### Acceptance Criteria

1. THE DXM_Compiler SHALL compile to WebAssembly
2. THE WASM build SHALL expose `optimize(input, mode)` function
3. THE WASM build SHALL expose `optimize_with_stats(input, mode)` function
4. THE WASM build SHALL be under 500KB gzipped

### Requirement 14: Performance Requirements

**User Story:** As a platform operator, I want DX Markdown to be extremely fast, so that it never becomes a bottleneck.

#### Acceptance Criteria

1. THE DXM_Compiler SHALL process at least 50MB/s on single thread
2. THE DXM_Compiler SHALL use SIMD acceleration when available (AVX2 on x86_64)
3. THE DXM_Compiler SHALL complete in under 100ms for typical README files (<50KB)
4. THE DXM_Compiler SHALL support parallel processing for repository bundles

### Requirement 15: Security and Safety

**User Story:** As a platform operator, I want DX Markdown to be secure, so that malicious input cannot exploit the compiler.

#### Acceptance Criteria

1. THE DXM_Compiler SHALL reject inputs larger than 100MB
2. THE DXM_Compiler SHALL limit recursion depth to 1000 levels
3. THE DXM_Compiler SHALL validate UTF-8 encoding
4. THE DXM_Compiler SHALL not execute any code from input
5. THE DXM_Compiler SHALL handle malformed Markdown gracefully (no panics)

### Requirement 16: Multi-Tokenizer Benchmarks

**User Story:** As a developer, I want to see token savings across all major LLM providers, so that I can make informed decisions about optimization.

#### Acceptance Criteria

1. THE DXM_Benchmark SHALL support OpenAI tokenizers (cl100k_base, o200k_base, p50k_base)
2. THE DXM_Benchmark SHALL support Anthropic Claude tokenizer
3. THE DXM_Benchmark SHALL support Google Gemini tokenizer
4. THE DXM_Benchmark SHALL support Meta LLaMA tokenizer
5. THE DXM_Benchmark SHALL support Mistral tokenizer
6. THE DXM_Benchmark SHALL support Cohere Command tokenizer
7. WHEN running `dxmd benchmark <input>`, THE CLI SHALL output token counts for all supported tokenizers
8. WHEN running `dxmd benchmark --tokenizer=openai,claude`, THE CLI SHALL output only specified tokenizers
9. THE DXM_Benchmark SHALL generate comparison tables showing savings per tokenizer
10. THE DXM_Benchmark SHALL output JSON format with `--output=json` flag
11. THE DXM_Benchmark SHALL include cost estimates based on provider pricing
12. THE DXM_Benchmark SHALL identify which optimizations are most effective per tokenizer
