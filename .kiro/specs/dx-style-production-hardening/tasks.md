# Implementation Plan: dx-style Production Hardening

## Overview

This implementation plan transforms the dx-style codebase from a working prototype into a production-ready, professional codebase. The work is organized into phases that can be completed incrementally while maintaining a working build at each step.

## Tasks

- [-] 1. Safe CSS Property Conversion
  - [x] 1.1 Implement TryFrom<u8> for CssProperty
    - Add `InvalidPropertyError` error type to `binary/values.rs`
    - Implement `TryFrom<u8>` with explicit match on all valid bytes (0x01-0x25)
    - Implement `From<CssProperty>` for u8
    - Remove the unsafe `std::mem::transmute` call
    - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.2 Write property test for CssProperty round-trip
    - **Property 1: CssProperty Round-Trip Conversion**
    - Generate all valid CssProperty variants
    - Verify `CssProperty::try_from(u8::from(prop)) == Ok(prop)`
    - **Validates: Requirements 1.4**

  - [x] 1.3 Write property test for invalid bytes
    - **Property 2: Invalid Property Bytes Return Errors**
    - Generate bytes outside valid range (0x00, 0x26-0xFF)
    - Verify `CssProperty::try_from(byte).is_err()`
    - **Validates: Requirements 1.2**

  - [x] 1.4 Update apply_binary_css to use safe conversion
    - Replace `unsafe { std::mem::transmute }` with `CssProperty::try_from`
    - Handle conversion errors by skipping invalid properties or returning error
    - _Requirements: 1.1, 1.2_

- [x] 2. Configuration Manager
  - [x] 2.1 Create RebuildConfig struct
    - Create new file `crates/style/src/config/rebuild_config.rs`
    - Define `RebuildConfig` struct with all configuration fields
    - Implement `Default` trait
    - Implement `from_env()` method for CLI compatibility
    - _Requirements: 2.1, 2.4_

  - [x] 2.2 Implement RebuildConfigBuilder
    - Add builder pattern with fluent API
    - Add methods for each configuration option
    - Add `build()` method returning `RebuildConfig`
    - _Requirements: 2.3_

  - [x] 2.3 Update config module exports
    - Add `pub mod rebuild_config` to `config/mod.rs`
    - Re-export `RebuildConfig` and `RebuildConfigBuilder`
    - _Requirements: 2.1_

- [x] 3. Checkpoint - Verify configuration compiles
  - Ensure `cargo build` passes
  - Ensure `cargo test` passes
  - Ask user if questions arise

- [x] 4. Pipeline Data Structures
  - [x] 4.1 Create pipeline types module
    - Create `crates/style/src/core/pipeline/types.rs`
    - Define `ExtractedContent` struct
    - Define `GroupAnalysis` struct
    - Define `RewritePlan` struct
    - Define `GeneratedCss` and `CssRule` structs
    - Define `RebuildResult` and `RebuildStats` structs
    - Define `WriteMode` enum
    - _Requirements: 3.2, 3.3, 3.4, 3.5, 3.6_

  - [x] 4.2 Create pipeline module structure
    - Create `crates/style/src/core/pipeline/mod.rs`
    - Add submodule declarations
    - Re-export key types
    - _Requirements: 3.1_

- [x] 5. Pipeline Phase Implementations
  - [x] 5.1 Implement html_parser phase
    - Create `crates/style/src/core/pipeline/html_parser.rs`
    - Extract HTML parsing logic from `rebuild_styles`
    - Implement `parse_html()` function returning `ExtractedContent`
    - _Requirements: 3.2, 7.1_

  - [x] 5.2 Write property test for HTML parsing
    - **Property 3: HTML Parsing Preserves Content**
    - Generate HTML with escaped quotes, UTF-8, multiline classes
    - Verify all class names are preserved in output
    - **Validates: Requirements 7.2, 7.3, 7.4**

  - [x] 5.3 Implement group_analyzer phase
    - Create `crates/style/src/core/pipeline/group_analyzer.rs`
    - Extract group analysis logic from `rebuild_styles`
    - Implement `analyze_groups()` function returning `GroupAnalysis`
    - Implement `compute_suggested_renames()` helper
    - _Requirements: 3.3_

  - [x] 5.4 Implement html_rewriter phase
    - Create `crates/style/src/core/pipeline/html_rewriter.rs`
    - Extract HTML rewriting logic from `rebuild_styles`
    - Implement `rewrite_html()` function returning `Option<RewritePlan>`
    - _Requirements: 3.4_

  - [x] 5.5 Implement css_generator phase
    - Create `crates/style/src/core/pipeline/css_generator.rs`
    - Extract CSS generation logic from `rebuild_styles`
    - Implement `generate_css()` function returning `GeneratedCss`
    - _Requirements: 3.5_

  - [x] 5.6 Implement output_writer phase
    - Create `crates/style/src/core/pipeline/output_writer.rs`
    - Extract output writing logic from `rebuild_styles`
    - Implement `write_output()` function
    - Support both `Full` and `Incremental` write modes
    - _Requirements: 3.6_

- [x] 6. Checkpoint - Verify pipeline phases compile
  - Ensure `cargo build` passes
  - Ensure `cargo test` passes
  - Ask user if questions arise

- [x] 7. Pipeline Orchestrator
  - [x] 7.1 Implement new rebuild_styles orchestrator
    - Create orchestrator in `crates/style/src/core/pipeline/mod.rs`
    - Coordinate all phases in sequence
    - Accept `RebuildConfig` parameter instead of reading env vars
    - Return `RebuildResult` with modification flag
    - Keep function under 100 lines
    - _Requirements: 3.1, 3.7, 3.8, 4.4_

  - [x] 7.2 Write property test for RebuildResult
    - **Property 4: RebuildResult Indicates HTML Modification**
    - Generate scenarios with/without HTML modification
    - Verify `html_modified` flag matches actual behavior
    - **Validates: Requirements 4.4**

  - [x] 7.3 Update core/mod.rs to use new pipeline
    - Replace old `rebuild_styles` with call to pipeline orchestrator
    - Maintain backward compatibility for existing callers
    - _Requirements: 3.1_

- [x] 8. Eliminate Global State
  - [x] 8.1 Move AtomicBool flags to AppState
    - Add `base_layer_present: bool` to `AppState`
    - Add `properties_layer_present: bool` to `AppState`
    - Add `first_log_done: bool` to `AppState`
    - Remove static `AtomicBool` declarations
    - _Requirements: 4.1, 4.2, 4.3_

  - [x] 8.2 Update all flag access to use AppState
    - Replace `BASE_LAYER_PRESENT.load()` with `state.base_layer_present`
    - Replace `PROPERTIES_LAYER_PRESENT.load()` with `state.properties_layer_present`
    - Replace `FIRST_LOG_DONE.load()` with `state.first_log_done`
    - Remove `SUPPRESS_NEXT_LOG` - use `RebuildResult.html_modified` instead
    - _Requirements: 4.1, 4.5_

  - [x] 8.3 Update main.rs to handle RebuildResult
    - Check `RebuildResult.html_modified` to decide on log suppression
    - Remove env var manipulation for state passing
    - _Requirements: 4.5_

- [x] 9. Checkpoint - Verify state changes work
  - Ensure `cargo build` passes
  - Ensure `cargo test` passes
  - Ask user if questions arise

- [x] 10. Safe Mutex Handling
  - [x] 10.1 Create MutexExt trait
    - Create `crates/style/src/core/mutex_ext.rs`
    - Define `MutexExt<T>` trait with `lock_or_recover()` method
    - Implement for `Mutex<T>`
    - Log poison events with tracing
    - _Requirements: 5.1, 5.2_

  - [x] 10.2 Add MutexPoisoned error variant
    - Add `MutexPoisoned` variant to `StyleError`
    - Include descriptive error message
    - _Requirements: 5.4_

  - [x] 10.3 Replace .unwrap() on mutex locks
    - Find all `state.lock().unwrap()` calls in library code
    - Replace with `state.lock_or_recover()?`
    - Ensure error propagation is correct
    - _Requirements: 5.3_

- [x] 11. Enhanced Error Types
  - [x] 11.1 Add new StyleError variants
    - Add `InvalidPropertyByte(u8)` variant
    - Add `ConfigError { message: String }` variant
    - Add `HtmlParseError { message: String }` variant
    - Ensure all variants have descriptive Display implementations
    - _Requirements: 8.1, 8.3_

  - [x] 11.2 Write property test for error context
    - **Property 5: Errors Include Sufficient Context**
    - Generate errors with file paths
    - Verify path appears in `error.to_string()`
    - **Validates: Requirements 8.4**

  - [x] 11.3 Update main.rs error handling
    - Replace `Box<dyn std::error::Error>` with `StyleError`
    - Implement proper error conversion at boundaries
    - _Requirements: 8.5_

- [x] 12. Checkpoint - Verify error handling works
  - Ensure `cargo build` passes
  - Ensure `cargo test` passes
  - Ask user if questions arise

- [x] 13. Reduce Clippy Suppressions
  - [x] 13.1 Fix collapsible_if warnings
    - Search for nested if statements that can be combined
    - Refactor to use `&&` conditions or early returns
    - Remove `#![allow(clippy::collapsible_if)]`
    - _Requirements: 6.2_

  - [x] 13.2 Fix question_mark warnings
    - Search for manual `match` on `Option`/`Result` that can use `?`
    - Refactor to use `?` operator
    - Remove `#![allow(clippy::question_mark)]`
    - _Requirements: 6.3_

  - [x] 13.3 Fix manual_map warnings
    - Search for manual `match` that can use `Option::map`
    - Refactor to use combinators
    - Remove `#![allow(clippy::manual_map)]`
    - _Requirements: 6.4_

  - [x] 13.4 Audit remaining suppressions
    - Review each remaining `#![allow(clippy::...)]`
    - Add justification comment for each that must remain
    - Remove any that can be fixed
    - Target: fewer than 10 suppressions
    - _Requirements: 6.1, 6.5_

- [-] 14. Update main.rs Entry Point
  - [x] 14.1 Consolidate env var reading
    - Move all `std::env::var` calls to start of main()
    - Create `RebuildConfig::from_env()` once
    - Pass config to all functions that need it
    - _Requirements: 2.4, 2.5_

  - [-] 14.2 Remove unsafe env var manipulation
    - Remove `unsafe { std::env::set_var(...) }` blocks
    - Pass configuration through function parameters instead
    - _Requirements: 2.5_

- [ ] 15. Architecture Documentation
  - [ ] 15.1 Create ARCHITECTURE.md
    - Create `crates/style/ARCHITECTURE.md`
    - Document module structure and responsibilities
    - Include data flow diagram (Mermaid)
    - Document pipeline phases with inputs/outputs
    - _Requirements: 9.1, 9.2, 9.4_

  - [ ] 15.2 Verify module documentation
    - Ensure each public module has doc comment
    - Add missing documentation where needed
    - _Requirements: 9.3_

- [ ] 16. Final Validation
  - [ ] 16.1 Run full test suite
    - Execute `cargo test --all-features`
    - Verify all tests pass
    - _Requirements: All_

  - [ ] 16.2 Run clippy with strict settings
    - Execute `cargo clippy -- -D warnings`
    - Verify no warnings
    - _Requirements: 6.1_

  - [ ] 16.3 Verify documentation builds
    - Execute `cargo doc --no-deps`
    - Verify no documentation warnings
    - _Requirements: 9.3_

  - [ ] 16.4 Final checkpoint
    - Ensure all requirements are met
    - Ask user for final review

## Notes

- All tasks including property-based tests are required for comprehensive coverage
- Each checkpoint ensures the codebase remains in a working state
- The pipeline refactoring (Tasks 4-7) is the largest change and should be done carefully
- Clippy fixes (Task 13) may reveal additional issues that need addressing

