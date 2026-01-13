# Implementation Plan: Serializer Production Hardening

## Overview

Transform dx-serializer from alpha to production-ready (10/10 quality) through systematic fixes, cleanup, and hardening. Tasks are ordered to fix critical issues first, then clean up, then add polish.

## Tasks

- [ ] 1. Fix all failing tests
  - [ ] 1.1 Fix `llm::convert::tests::test_llm_human_round_trip`
    - Debug the LLM to Human format conversion
    - Ensure boolean markers (`|+`, `|-`) are preserved
    - _Requirements: 1.2, 1.3_
  - [ ] 1.2 Fix `llm::convert::tests::test_special_values_conversion`
    - Fix boolean marker preservation through format conversion
    - _Requirements: 1.3_
  - [ ] 1.3 Fix `wasm::tests::test_serializer_to_dense`
    - Fix WASM dense output generation
    - Verify expected markers are present
    - _Requirements: 1.4_
  - [ ] 1.4 Fix `wasm::property_tests::prop_llm_round_trip_context`
    - Fix context key-value preservation in WASM round-trip
    - _Requirements: 1.5_
  - [ ] 1.5 Fix `wasm::property_tests::prop_llm_round_trip_booleans`
    - Fix boolean preservation in WASM LLM round-trip
    - _Requirements: 1.6_

- [ ] 2. Checkpoint - Verify all tests pass
  - Run `cargo test --package dx-serializer --lib`
  - Ensure all 490+ tests pass with zero failures
  - Ask user if questions arise

- [ ] 3. Remove dead code and fix warnings
  - [ ] 3.1 Remove `#![allow(dead_code)]` if present at crate root
    - Check `src/lib.rs` for blanket allowances
    - Replace with targeted `#[allow(dead_code)]` where needed
    - _Requirements: 5.2, 5.3_
  - [ ] 3.2 Fix all clippy warnings
    - Run `cargo clippy -- -D warnings`
    - Fix all warnings without suppressing them
    - _Requirements: 5.4_
  - [ ] 3.3 Fix all compiler warnings
    - Run `cargo build --release`
    - Ensure zero warnings
    - _Requirements: 5.1_

- [ ] 4. Clean up documentation and marketing language
  - [ ] 4.1 Update README.md
    - Remove "world's best" and "world's most" claims
    - Add reproducible benchmark commands
    - Document limitations and known issues
    - Clearly recommend LLM vs Machine format use cases
    - _Requirements: 3.1, 3.2, 3.3, 4.3_
  - [ ] 4.2 Update lib.rs doc comments
    - Remove marketing superlatives
    - Add accurate performance claims with methodology
    - _Requirements: 3.1, 3.2_

- [ ] 5. Establish proper versioning
  - [ ] 5.1 Update CHANGELOG.md
    - Document all changes since inception
    - Use Keep a Changelog format
    - Mark breaking changes with "BREAKING"
    - _Requirements: 2.1, 2.2_
  - [ ] 5.2 Verify Cargo.toml version
    - Ensure version is 0.1.0 (not workspace reference)
    - Verify semantic versioning compliance
    - _Requirements: 2.3, 2.4_

- [ ] 6. Ensure standalone publishability
  - [ ] 6.1 Verify no path-only dependencies
    - Check Cargo.toml for path dependencies
    - Ensure dx-safety is inlined (already done per lib.rs)
    - _Requirements: 6.1, 6.2_
  - [ ] 6.2 Test minimal feature build
    - Build with `--no-default-features`
    - Verify core serialize/deserialize works
    - _Requirements: 6.4_

- [ ] 7. Checkpoint - Verify clean build
  - Run `cargo build --release` with zero warnings
  - Run `cargo clippy -- -D warnings` with zero errors
  - Run `cargo test` with all tests passing
  - Ask user if questions arise

- [ ] 8. Add/verify property tests for correctness properties
  - [ ] 8.1 Write property test for LLM round-trip (Property 1)
    - **Property 1: LLM Format Round-Trip Preservation**
    - For any valid DxDocument, serialize then deserialize preserves content
    - **Validates: Requirements 1.2, 1.3, 1.5, 1.6**
  - [ ] 8.2 Write property test for error location context (Property 2)
    - **Property 2: Error Messages Contain Location Context**
    - For any invalid input, error contains line, column, offset, snippet
    - **Validates: Requirements 7.1, 7.2, 7.3**
  - [ ] 8.3 Write property test for resource limits (Property 4)
    - **Property 4: Resource Limits Are Enforced**
    - For oversized inputs, appropriate error is returned
    - **Validates: Requirements 15.1, 15.2, 15.3**
  - [ ] 8.4 Write property test for UTF-8 validation (Property 6)
    - **Property 6: Invalid UTF-8 Returns Error with Offset**
    - For invalid UTF-8, error contains byte offset
    - **Validates: Requirements 15.5**

- [ ] 9. Document unsafe code
  - [ ] 9.1 Audit all unsafe blocks
    - Search for `unsafe` in codebase
    - Add `// SAFETY:` comments where missing
    - _Requirements: 9.1_
  - [ ] 9.2 Add Safety section to lib.rs docs
    - List all unsafe operations
    - Document invariants and justifications
    - _Requirements: 9.4_

- [ ] 10. Add integration examples
  - [ ] 10.1 Create `examples/basic.rs`
    - Simple serialize/deserialize example
    - _Requirements: 12.1_
  - [ ] 10.2 Create `examples/json_conversion.rs`
    - JSON to DX conversion example
    - _Requirements: 12.2_
  - [ ] 10.3 Create `examples/streaming.rs`
    - Large file handling example
    - _Requirements: 12.3_

- [ ] 11. Add fuzzing infrastructure
  - [ ] 11.1 Create `fuzz/fuzz_targets/fuzz_parse.rs`
    - Fuzz the main `parse()` function
    - _Requirements: 10.1, 10.3_
  - [ ] 11.2 Create `fuzz/fuzz_targets/fuzz_llm.rs`
    - Fuzz `llm_to_document()` function
    - _Requirements: 10.1, 10.3_
  - [ ] 11.3 Create `fuzz/Cargo.toml`
    - Configure cargo-fuzz
    - _Requirements: 10.1_

- [ ] 12. Add CI configuration
  - [ ] 12.1 Create `.github/workflows/ci.yml`
    - Test on Linux, macOS, Windows
    - Test with MSRV (1.85) and stable
    - Run clippy, fmt, doc checks
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ] 13. Final checkpoint
  - Run full test suite
  - Verify all examples compile and run
  - Verify CI configuration is valid
  - Ask user if questions arise

## Notes

- All tasks are required for comprehensive production readiness
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
