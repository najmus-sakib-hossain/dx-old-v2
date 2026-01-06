# Implementation Tasks

## Task 1: Complete Format Command Implementation
- [x] 1.1 Implement `run_format` function in `main.rs` to process files
- [x] 1.2 Add file discovery logic using existing `discover_files` method
- [x] 1.3 Implement parallel file processing with rayon
- [x] 1.4 Add diff output for `--check` mode (no write)
- [x] 1.5 Implement `--write` flag to write formatted content to disk
- [x] 1.6 Add progress reporting for large file sets
- [x] 1.7 Write unit tests for format command logic
- [x] 1.8 Write integration tests for format CLI command

## Task 2: Complete Lint Command Implementation
- [x] 2.1 Implement `run_lint` function in `main.rs`
- [x] 2.2 Integrate with `RuleRegistry` to get enabled rules
- [x] 2.3 Implement rule execution pipeline
- [x] 2.4 Add `--fix` flag implementation to apply auto-fixes
- [x] 2.5 Implement fix conflict resolution (overlapping fixes)
- [x] 2.6 Add diagnostic filtering by severity
- [x] 2.7 Write unit tests for lint command logic
- [x] 2.8 Write integration tests for lint CLI command

## Task 3: Implement AST Cache Persistence
- [x] 3.1 Define `CacheIndex` and `CacheEntry` serializable structs
- [x] 3.2 Implement `load_index` to deserialize cache index from disk
- [x] 3.3 Implement `persist_index` to serialize cache index to disk
- [x] 3.4 Add cache version checking and migration
- [x] 3.5 Implement LRU eviction when cache exceeds max size
- [x] 3.6 Add blake3 content hashing for cache keys
- [x] 3.7 Implement graceful shutdown hook to persist cache
- [x] 3.8 Write unit tests for cache persistence
- [x] 3.9 Write property tests for cache eviction logic

## Task 4: Expand Built-in Rule Set
- [x] 4.1 Create rule directory structure (`src/rules/builtin/`)
- [x] 4.2 Implement `LintRule` trait with full interface
- [x] 4.3 Implement correctness rules (no-empty, no-duplicate-keys, no-unreachable, no-constant-condition, no-unsafe-finally, no-sparse-arrays)
- [x] 4.4 Implement style rules (consistent-quotes, indent, max-line-length, trailing-comma, semicolons) - partial
- [x] 4.5 Implement security rules (no-eval, no-alert)
- [x] 4.6 Implement performance rules (no-console, no-debugger, prefer-const)
- [x] 4.7 Add rule configuration schema validation
- [x] 4.8 Write tests for each rule
- [x] 4.9 Add rule documentation

## Task 5: Complete Multi-Language Handler Support
- [x] 5.1 Complete Python language handler with formatting
- [x] 5.2 Complete Go language handler with gofmt integration
- [x] 5.3 Complete Rust language handler with rustfmt integration
- [x] 5.4 Complete Markdown language handler with linting
- [x] 5.5 Complete TOML language handler with formatting
- [x] 5.6 Add external tool detection and installation guidance
- [x] 5.7 Implement graceful fallback when external tools unavailable
- [x] 5.8 Write integration tests for each language handler

## Task 6: Implement LSP Server
- [x] 6.1 Set up tower-lsp infrastructure
- [x] 6.2 Implement `initialize` with full capabilities
- [x] 6.3 Implement `textDocument/didOpen` with diagnostics
- [x] 6.4 Implement `textDocument/didChange` with debounced updates
- [x] 6.5 Implement `textDocument/didClose` cleanup
- [x] 6.6 Implement `textDocument/codeAction` for quick fixes
- [x] 6.7 Implement `textDocument/hover` for rule documentation
- [x] 6.8 Implement configuration file watching and reload
- [x] 6.9 Add graceful shutdown handling
- [x] 6.10 Write LSP integration tests

## Task 7: Implement Plugin System
- [x] 7.1 Define `Plugin` trait and `PluginMetadata` struct
- [x] 7.2 Implement `PluginManager` with plugin discovery
- [x] 7.3 Implement native plugin loading (dynamic libraries)
- [x] 7.4 Implement WASM plugin loading with wasmtime
- [x] 7.5 Add plugin sandboxing for WASM plugins
- [x] 7.6 Implement plugin rule registration with `RuleRegistry`
- [x] 7.7 Add `dx-check plugins list` command
- [x] 7.8 Add `dx-check plugins install` command
- [x] 7.9 Write plugin system tests
- [x] 7.10 Create example plugin template

## Task 8: Fix Documentation
- [x] 8.1 Rewrite ARCHITECTURE.md with accurate dx-check architecture
- [x] 8.2 Remove all Biome/Taplo references from documentation
- [x] 8.3 Run benchmarks against ESLint, Biome, and other tools
- [x] 8.4 Update README.md with accurate performance claims
- [x] 8.5 Add benchmark methodology documentation
- [x] 8.6 Mark experimental features clearly in docs
- [x] 8.7 Update configuration documentation with working examples
- [x] 8.8 Add troubleshooting guide
- [x] 8.9 Review and update all doc comments in code

## Task 9: Comprehensive Error Handling
- [x] 9.1 Audit all `unwrap()` and `expect()` calls
- [x] 9.2 Replace panics with proper error propagation using `?` operator
- [x] 9.3 Implement `CheckError` enum with all error variants
- [x] 9.4 Add context to errors using `anyhow` or custom error types
- [x] 9.5 Implement panic catching for rule execution
- [x] 9.6 Add file path context to all file-related errors
- [x] 9.7 Implement graceful degradation for non-critical failures
- [x] 9.8 Write tests for error handling paths

## Task 10: Production-Quality Testing
- [x] 10.1 Add unit tests for all public functions
- [x] 10.2 Add property-based tests using proptest for parsers
- [x] 10.3 Add integration tests for all CLI commands
- [x] 10.4 Add benchmark tests using criterion
- [x] 10.5 Set up code coverage reporting
- [x] 10.6 Add snapshot tests for formatter output
- [x] 10.7 Add fuzz tests for parser edge cases
- [x] 10.8 Ensure test suite runs under 5 minutes

## Task 11: CI/CD Integration Features
- [x] 11.1 Implement `--format github` for GitHub Actions annotations
- [x] 11.2 Implement `--format gitlab` for GitLab CI format
- [x] 11.3 Implement `--format junit` for JUnit XML output
- [x] 11.4 Implement `--format json` for machine-readable output
- [x] 11.5 Add `dx-check ci generate github` command
- [x] 11.6 Add `dx-check ci generate gitlab` command
- [x] 11.7 Ensure proper exit codes for CI integration
- [x] 11.8 Write integration tests for CI output formats

## Task 12: Performance Optimization
- [x] 12.1 Profile current implementation to identify bottlenecks
- [x] 12.2 Optimize file discovery with parallel directory walking
- [x] 12.3 Implement incremental checking (only changed files)
- [x] 12.4 Optimize memory usage for large file sets
- [x] 12.5 Add SIMD optimizations for pattern scanning
- [x] 12.6 Benchmark against ESLint, Biome, and document results
- [x] 12.7 Add performance regression tests
