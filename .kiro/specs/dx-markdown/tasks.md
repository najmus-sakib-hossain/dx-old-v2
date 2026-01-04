# Implementation Plan: DX Markdown Context Compiler

## Overview

This implementation plan builds DX Markdown as a Context Compiler for the AI era. The compiler transforms standard Markdown into token-optimized output, achieving 25-50% savings through semantic deduplication, table conversion, URL stripping, and code minification.

## Tasks

- [ ] 1. Project Setup
  - [ ] 1.1 Create crate structure at crates/markdown/
  - [ ] 1.2 Implement core types in src/types.rs
  - [ ] 1.3 Implement error types in src/error.rs

- [ ] 2. Tokenizer Integration
  - [ ] 2.1 Implement tokenizer wrapper in src/tokenizer.rs
  - [ ] 2.2 Write unit tests for tokenizer

- [ ] 3. Markdown Parser Integration
  - [ ] 3.1 Implement analysis pass in src/analysis.rs
  - [ ] 3.2 Write unit tests for analysis

- [ ] 4. Table Conversion
  - [ ] 4.1 Implement table converter in src/table.rs
  - [ ] 4.2 Write property test for table conversion
  - [ ] 4.3 Write unit tests for table conversion

- [ ] 5. URL and Image Stripping
  - [ ] 5.1 Implement URL stripper in src/compiler.rs
  - [ ] 5.2 Write unit tests for URL stripping

- [ ] 6. Semantic Deduplication (Dictionary)
  - [ ] 6.1 Implement dictionary in src/dictionary.rs
  - [ ] 6.2 Write property test for dictionary
  - [ ] 6.3 Write unit tests for dictionary

- [ ] 7. Code Minification
  - [ ] 7.1 Implement code minifier in src/minify.rs
  - [ ] 7.2 Write property test for code minification
  - [ ] 7.3 Write unit tests for code minification

- [ ] 8. Whitespace and Filler
  - [ ] 8.1 Implement whitespace collapse
  - [ ] 8.2 Implement filler detection in src/filler.rs
  - [ ] 8.3 Write unit tests for whitespace/filler

- [ ] 9. Main Compiler
  - [ ] 9.1 Implement compiler in src/compiler.rs
  - [ ] 9.2 Write property tests for compiler
  - [ ] 9.3 Write integration tests

- [ ] 10. Checkpoint - Core Compiler Complete

- [ ] 11. Streaming Support
  - [ ] 11.1 Implement streaming compiler
  - [ ] 11.2 Write tests for streaming

- [ ] 12. Git Integration
  - [ ] 12.1 Implement git processing in src/git.rs
  - [ ] 12.2 Write tests for git integration

- [ ] 13. CLI Implementation
  - [ ] 13.1 Implement CLI in src/main.rs
  - [ ] 13.2 Write CLI integration tests

- [ ] 14. WASM Build
  - [ ] 14.1 Implement WASM bindings in src/wasm.rs
  - [ ] 14.2 Test WASM build

- [ ] 15. Performance Optimization
  - [ ] 15.1 Implement SIMD acceleration
  - [ ] 15.2 Write benchmarks

- [ ] 16. Security Hardening
  - [ ] 16.1 Implement input limits
  - [ ] 16.2 Fuzz testing

- [ ] 17. Documentation
  - [ ] 17.1 Write README.md
  - [ ] 17.2 Write MARKDOWN.md at repo root

- [ ] 18. dx-cli Integration
  - [ ] 18.1 Add dx markdown subcommand

- [ ] 19. Multi-Tokenizer Benchmarks
  - [ ] 19.1 Implement benchmark suite for all major LLM tokenizers
    - OpenAI: cl100k_base (GPT-4), o200k_base (GPT-4o/GPT-5), p50k_base (GPT-3.5)
    - Anthropic: Claude tokenizer
    - Google: Gemini tokenizer
    - Meta: LLaMA tokenizer
    - Mistral: Mistral tokenizer
    - Cohere: Command tokenizer
  - [ ] 19.2 Create benchmark datasets
    - Badge-heavy READMEs (10 files)
    - Table-heavy documentation (10 files)
    - Code-heavy documentation (10 files)
    - Prose-heavy documentation (10 files)
    - Mixed real-world files (20 files from popular repos)
  - [ ] 19.3 Implement benchmark runner
    - Measure tokens before/after for each tokenizer
    - Calculate savings percentage per tokenizer
    - Generate comparison tables
    - Output JSON results for CI integration
  - [ ] 19.4 Create benchmark report generator
    - Generate markdown report with tables
    - Generate ASCII charts for CLI output
    - Compare savings across tokenizers
    - Identify tokenizer-specific optimizations
  - [ ] 19.5 Add benchmark CLI command
    - `dxmd benchmark <input>` - Run all tokenizers
    - `dxmd benchmark --tokenizer=openai,claude` - Specific tokenizers
    - `dxmd benchmark --output=json` - Machine-readable output
  - [ ] 19.6 Document tokenizer differences
    - Which optimizations work best for each tokenizer
    - Tokenizer-specific recommendations
    - Cost calculations per provider

- [ ] 20. Final Checkpoint

## Token Savings Targets

| File Type | Expected Savings |
|-----------|-----------------|
| Badge-heavy README | 40-60% |
| Table-heavy docs | 30-50% |
| Code-heavy docs | 20-35% |
| Prose-heavy docs | 15-25% |
| Mixed documentation | 25-40% |
