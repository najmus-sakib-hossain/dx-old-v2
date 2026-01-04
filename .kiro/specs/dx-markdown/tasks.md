# Implementation Plan: DX Markdown Context Compiler

## Overview

This implementation plan builds DX Markdown as a Context Compiler for the AI era. The compiler transforms standard Markdown into token-optimized output, achieving 25-50% savings through semantic deduplication, table conversion, URL stripping, and code minification.

## Tasks

- [x] 1. Project Setup
  - [x] 1.1 Create crate structure at crates/markdown/
  - [x] 1.2 Implement core types in src/types.rs
  - [x] 1.3 Implement error types in src/error.rs

- [x] 2. Tokenizer Integration
  - [x] 2.1 Implement tokenizer wrapper in src/tokenizer.rs
  - [x] 2.2 Write unit tests for tokenizer

- [x] 3. Markdown Parser Integration
  - [x] 3.1 Implement analysis pass in src/analysis.rs
  - [x] 3.2 Write unit tests for analysis

- [x] 4. Table Conversion
  - [x] 4.1 Implement table converter in src/table.rs
  - [x] 4.2 Write property test for table conversion
  - [x] 4.3 Write unit tests for table conversion

- [x] 5. URL and Image Stripping
  - [x] 5.1 Implement URL stripper in src/compiler.rs
  - [x] 5.2 Write unit tests for URL stripping

- [x] 6. Semantic Deduplication (Dictionary)
  - [x] 6.1 Implement dictionary in src/dictionary.rs
  - [x] 6.2 Write property test for dictionary
  - [x] 6.3 Write unit tests for dictionary

- [x] 7. Code Minification
  - [x] 7.1 Implement code minifier in src/minify.rs
  - [x] 7.2 Write property test for code minification
  - [x] 7.3 Write unit tests for code minification

- [x] 8. Whitespace and Filler
  - [x] 8.1 Implement whitespace collapse
  - [x] 8.2 Implement filler detection in src/filler.rs
  - [x] 8.3 Write unit tests for whitespace/filler

- [x] 9. Main Compiler
  - [x] 9.1 Implement compiler in src/compiler.rs
  - [x] 9.2 Write property tests for compiler
  - [x] 9.3 Write integration tests

- [x] 10. Checkpoint - Core Compiler Complete

- [x] 11. Streaming Support
  - [x] 11.1 Implement streaming compiler
  - [x] 11.2 Write tests for streaming

- [x] 12. Git Integration
  - [x] 12.1 Implement git processing in src/git.rs
  - [x] 12.2 Write tests for git integration

- [x] 13. CLI Implementation
  - [x] 13.1 Implement CLI in src/main.rs
  - [x] 13.2 Write CLI integration tests

- [x] 14. WASM Build
  - [x] 14.1 Implement WASM bindings in src/wasm.rs
  - [x] 14.2 Test WASM build

- [x] 15. Performance Optimization
  - [x] 15.1 Implement SIMD acceleration
  - [x] 15.2 Write benchmarks

- [x] 16. Security Hardening
  - [x] 16.1 Implement input limits
  - [x] 16.2 Fuzz testing

- [x] 17. Documentation
  - [x] 17.1 Write README.md
  - [x] 17.2 Write MARKDOWN.md at repo root

- [x] 18. dx-cli Integration
  - [x] 18.1 Add dx markdown subcommand

- [x] 19. Multi-Tokenizer Benchmarks
  - [x] 19.1 Implement benchmark suite for all major LLM tokenizers
    - OpenAI: cl100k_base (GPT-4), o200k_base (GPT-4o/GPT-5), p50k_base (GPT-3.5)
    - Anthropic: Claude tokenizer
    - Google: Gemini tokenizer
    - Meta: LLaMA tokenizer
    - Mistral: Mistral tokenizer
    - Cohere: Command tokenizer
  - [x] 19.2 Create benchmark datasets
    - Badge-heavy READMEs (10 files)
    - Table-heavy documentation (10 files)
    - Code-heavy documentation (10 files)
    - Prose-heavy documentation (10 files)
    - Mixed real-world files (20 files from popular repos)
  - [x] 19.3 Implement benchmark runner
    - Measure tokens before/after for each tokenizer
    - Calculate savings percentage per tokenizer
    - Generate comparison tables
    - Output JSON results for CI integration
  - [x] 19.4 Create benchmark report generator
    - Generate markdown report with tables
    - Generate ASCII charts for CLI output
    - Compare savings across tokenizers
    - Identify tokenizer-specific optimizations
  - [x] 19.5 Add benchmark CLI command
    - `dxmd benchmark <input>` - Run all tokenizers
    - `dxmd benchmark --tokenizer=openai,claude` - Specific tokenizers
    - `dxmd benchmark --output=json` - Machine-readable output
  - [x] 19.6 Document tokenizer differences
    - Which optimizations work best for each tokenizer
    - Tokenizer-specific recommendations
    - Cost calculations per provider

- [x] 20. Final Checkpoint

## Token Savings Targets

| File Type | Expected Savings |
|-----------|-----------------|
| Badge-heavy README | 40-60% |
| Table-heavy docs | 30-50% |
| Code-heavy docs | 20-35% |
| Prose-heavy docs | 15-25% |
| Mixed documentation | 25-40% |
