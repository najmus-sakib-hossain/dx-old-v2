# Implementation Plan: Serializer Production Hardening

## Overview

This plan transforms dx-serializer from alpha to production-ready through systematic fixes, consolidation, and documentation improvements. Tasks are ordered to fix critical issues first, then improve quality.

## Tasks

- [x] 1. Fix failing tests
  - [x] 1.1 Fix `test_llm_human_round_trip` test
    - Update `is_llm_format()` in `src/llm/convert.rs` to recognize root-level `key|value` format
    - Ensure LlmParser handles input without `#c:` prefix
    - _Requirements: 1.2_
  - [x] 1.2 Fix `test_special_values_conversion` test
    - Ensure HumanFormatter outputs `true`/`false` for boolean values
    - Ensure HumanParser converts `true`/`false` back to `+`/`-` markers
    - Update LlmSerializer to output `|+` and `|-` for booleans
    - _Requirements: 1.3_
  - [x] 1.3 Fix `test_serializer_to_dense` test
    - Update test assertion to match new format behavior (may not include `#c:`)
    - Verify dense output contains expected boolean markers or key-value pairs
    - _Requirements: 1.4_
  - [x] 1.4 Fix `prop_llm_round_trip_context` property test
    - Same root cause as 1.1 - format detection
    - Verify context key-value pairs are preserved through round-trip
    - _Requirements: 1.5_
  - [x] 1.5 Fix `prop_llm_round_trip_booleans` property test
    - Same root cause as 1.2 - boolean marker preservation
    - Verify `+`/`-` markers survive Human format round-trip
    - _Requirements: 1.6_
  - [x] 1.6 Write property test for comprehensive round-trip
    - **Property 1: Round-Trip Preservation**
    - **Validates: Requirements 1.2, 1.3, 1.5, 1.6**

- [x] 2. Checkpoint - Verify all tests pass
  - Run `cargo test --package dx-serializer --lib`
  - Ensure all 490+ tests pass with zero failures
  - Ask user if questions arise

- [x] 3. Remove dead code and fix warnings
  - [x] 3.1 Remove `#![allow(dead_code)]` from crate root
    - Edit `src/lib.rs` to remove the blanket allowance
    - Add targeted `#[allow(dead_code)]` with comments where needed
    - _Requirements: 5.2, 5.3_
  - [x] 3.2 Fix all compiler warnings
    - Run `cargo build --release` and fix any warnings
    - Run `cargo clippy -- -D warnings` and fix any lints
    - _Requirements: 5.1, 5.4_

- [x] 4. Inline dx-safety dependency
  - [x] 4.1 Copy dx-safety utilities into serializer
    - Create `src/safety.rs` with SafeSlice and SafeString implementations
    - Add attribution comment referencing original dx-safety crate
    - _Requirements: 6.1, 6.2_
  - [x] 4.2 Update imports throughout codebase
    - Replace `use dx_safety::` with `use crate::safety::`
    - Remove dx-safety from Cargo.toml dependencies
    - _Requirements: 6.1_
  - [x] 4.3 Verify standalone compilation
    - Run `cargo build` without path dependencies
    - Ensure all features compile correctly
    - _Requirements: 6.3, 6.4_

- [x] 5. Checkpoint - Verify clean build
  - Run `cargo build --release` with zero warnings
  - Run `cargo clippy -- -D warnings` with zero errors
  - Ask user if questions arise

- [x] 6. Enhance error types
  - [x] 6.1 Add location info to parse errors
    - Update DxError::Parse to include line, column, byte_offset, snippet
    - Modify parser to track position during parsing
    - _Requirements: 7.1, 7.3_
  - [x] 6.2 Add type mismatch error variant
    - Add DxError::TypeMismatch with expected and actual fields
    - Use in conversion functions where type errors occur
    - _Requirements: 7.2_
  - [x] 6.3 Implement std::error::Error properly
    - Ensure source() chaining works for wrapped errors
    - Add Display implementations with actionable messages
    - _Requirements: 7.4_
  - [x] 6.4 Write property test for error diagnostics
    - **Property 3: Error Diagnostics Quality**
    - **Validates: Requirements 7.1, 7.2, 7.3**

- [-] 7. Consolidate format proliferation
  - [x] 7.1 Create legacy feature flag
    - Add `legacy` feature to Cargo.toml
    - Move DX-Ultra, DX-Hyper, DX-Apex to `src/legacy/` module
    - Gate legacy module with `#[cfg(feature = "legacy")]`
    - _Requirements: 4.1, 4.2_
  - [x] 7.2 Simplify public API
    - Add `serialize()` and `deserialize()` convenience functions
    - Ensure only DX_LLM_Format and DX_Machine_Format are primary exports
    - _Requirements: 4.1, 11.1_
  - [x] 7.3 Add builder pattern for advanced options
    - Create SerializerBuilder with fluent API
    - Support options like indent_size, preserve_comments, etc.
    - _Requirements: 11.2_

- [x] 8. Security hardening
  - [x] 8.1 Enforce input size limits
    - Add check at parse entry points for MAX_INPUT_SIZE
    - Return SecurityLimit error without allocating
    - _Requirements: 15.1_
  - [x] 8.2 Enforce recursion depth limits
    - Add recursion counter to parser state
    - Return SecurityLimit error at MAX_RECURSION_DEPTH
    - _Requirements: 15.2_
  - [x] 8.3 Enforce table row limits
    - Add row counter during table parsing
    - Return SecurityLimit error at MAX_TABLE_ROWS
    - _Requirements: 15.3_
  - [x] 8.4 Add billion-laughs protection
    - Detect and reject exponential expansion patterns
    - Limit reference expansion depth
    - _Requirements: 15.4_
  - [x] 8.5 Improve UTF-8 validation
    - Return InvalidUtf8 error with byte offset for invalid sequences
    - _Requirements: 15.5_
  - [x] 8.6 Write property tests for security limits
    - **Property 4: Security Limits Enforcement**
    - **Property 7: UTF-8 Validation**
    - **Validates: Requirements 15.1, 15.2, 15.3, 15.4, 15.5**

- [x] 9. Checkpoint - Verify security
  - Run all tests including new security property tests
  - Verify no panics on malicious input
  - Ask user if questions arise

- [x] 10. Clean up documentation
  - [x] 10.1 Remove marketing language from README
    - Remove "world's best", "world's most" claims
    - Replace with factual, verifiable statements
    - _Requirements: 3.1_
  - [x] 10.2 Add benchmark methodology
    - Document how to reproduce benchmarks
    - Include source data and commands
    - _Requirements: 3.2, 3.4_
  - [x] 10.3 Document limitations and known issues
    - Add "Limitations" section to README
    - Document DX-Apex decoder not implemented
    - _Requirements: 3.3, 4.4_
  - [x] 10.4 Add format recommendation guide
    - Document when to use LLM vs Machine format
    - Include use case examples
    - _Requirements: 4.3_

- [x] 11. Establish versioning
  - [x] 11.1 Set concrete version in Cargo.toml
    - Change `version.workspace = true` to `version = "0.1.0"`
    - _Requirements: 2.3, 2.4_
  - [x] 11.2 Populate CHANGELOG.md
    - Document all changes since project inception
    - Use Keep a Changelog format
    - Mark breaking changes with "BREAKING" label
    - _Requirements: 2.1, 2.2_

- [x] 12. Add integration examples
  - [x] 12.1 Create basic.rs example
    - Show simple serialize/deserialize usage
    - _Requirements: 12.1_
  - [x] 12.2 Create json_conversion.rs example
    - Show JSON to DX conversion
    - _Requirements: 12.2_
  - [x] 12.3 Create streaming.rs example
    - Show large file handling
    - _Requirements: 12.3_
  - [x] 12.4 Verify examples compile and run
    - Run `cargo run --example basic`
    - Run `cargo run --example json_conversion`
    - Run `cargo run --example streaming`
    - _Requirements: 12.4_

- [x] 13. Document thread safety
  - [x] 13.1 Add Send/Sync documentation
    - Document which types implement Send and Sync
    - Explain thread safety guarantees
    - _Requirements: 13.1, 13.2_
  - [x] 13.2 Verify parser is stateless
    - Ensure parse() can be called from multiple threads
    - _Requirements: 13.3_
  - [x] 13.3 Write property test for thread safety
    - **Property 6: Thread Safety**
    - **Validates: Requirements 13.3**

- [x] 14. Document unsafe code
  - [x] 14.1 Add SAFETY comments to all unsafe blocks
    - Review zero/ and simd/ modules
    - Add `// SAFETY:` comments explaining invariants
    - _Requirements: 9.1_
  - [x] 14.2 Isolate unsafe code
    - Ensure unsafe is only in zero/ and simd/ modules
    - Mark functions with caller invariants as `unsafe fn`
    - _Requirements: 9.2, 9.3_
  - [x] 14.3 Add Safety section to documentation
    - List all unsafe operations
    - Document justifications
    - _Requirements: 9.4_

- [x] 15. Add fuzzing infrastructure
  - [x] 15.1 Create fuzz targets
    - Create `fuzz/fuzz_targets/parse.rs`
    - Create `fuzz/fuzz_targets/llm_to_doc.rs`
    - Create `fuzz/fuzz_targets/machine_to_doc.rs`
    - _Requirements: 10.1, 10.3_
  - [x] 15.2 Configure cargo-fuzz
    - Add fuzz/ directory structure
    - Create Cargo.toml for fuzz targets
    - _Requirements: 10.1_

- [x] 16. Add CI pipeline configuration
  - [x] 16.1 Create GitHub Actions workflow
    - Test on Linux, macOS, Windows
    - Test with MSRV (1.85) and stable
    - Run clippy, fmt, doc checks
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_
  - [x] 16.2 Add benchmark comparison
    - Run benchmarks in CI
    - Warn on >10% regression
    - _Requirements: 14.1, 14.2_
  - [x] 16.3 Verify benchmark coverage
    - Ensure benchmarks cover parsing, encoding, round-trip, conversion
    - _Requirements: 14.3_

- [x] 17. Final checkpoint - Production ready
  - Run full test suite: `cargo test --all-features`
  - Run clippy: `cargo clippy -- -D warnings`
  - Run fmt check: `cargo fmt -- --check`
  - Build docs: `cargo doc --no-deps`
  - Verify all examples run
  - Ask user for final review

## Notes

- All tasks are required for comprehensive production readiness
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
