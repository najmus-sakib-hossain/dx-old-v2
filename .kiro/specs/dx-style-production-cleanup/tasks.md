# Tasks

## Task Group 1: Warning Elimination

### Task 1.1: Capture Current Warning State
- [x] Run `cargo build 2>&1 | Select-String "warning:"` and document all warnings
  - **Documented Warnings (27 total):**
  - `warning: associated function 'is_easing' is never used` (animation module)
  - `warning: unused import: 'database::*'`
  - `warning: unused import: 'generator::*'`
  - `warning: unused import: 'registry::*'`
  - `warning: struct 'BrowserSupport' is never constructed`
  - `warning: struct 'CssPropertyDef' is never constructed`
  - `warning: associated items 'new', 'with_values', and 'with_numeric' are never used`
  - `warning: constant 'LENGTH_UNITS' is never used`
  - `warning: constant 'TIME_UNITS' is never used`
  - `warning: function 'get_all_css_properties' is never used`
  - `warning: enum 'GeneratorError' is never used`
  - `warning: struct 'GeneratorResult' is never constructed`
  - `warning: struct 'CssPropertyGenerator' is never constructed`
  - `warning: associated items 'new', 'with_paths', 'generate', 'properties_to_document', and 'generate_dxs_content' are never used`
  - `warning: enum 'CssMatch' is never used`
  - `warning: struct 'PropertyWarning' is never constructed`
  - `warning: struct 'CssPropertyRegistry' is never constructed`
  - `warning: multiple associated items are never used` (CssPropertyRegistry)
  - `warning: function 'chrono_lite_timestamp' is never used`
  - `warning: function 'is_leap_year' is never used`
  - `warning: field 'stable_classnames' is never read`
  - `warning: struct 'ArbitraryValue' is never constructed`
  - `warning: struct 'ArbitraryWarning' is never constructed`
  - `warning: struct 'ArbitraryValueParser' is never constructed`
  - `warning: multiple associated items are never used` (ArbitraryValueParser)
  - `warning: variants 'SerializationFailed' and 'InvalidFormat' are never constructed`
  - `warning: methods 'to_binary' and 'to_dx_document' are never used`
- [ ] Run `cargo clippy --all-features 2>&1` and document all clippy warnings
- [ ] Create a checklist of all warnings to fix

### Task 1.2: Fix Dead Code Warnings
- [ ] Remove unused function `chrono_lite_timestamp` from `core/mod.rs`
- [ ] Remove unused function `is_leap_year` from `core/mod.rs`
- [ ] Remove unused function `is_easing` from `animation/mod.rs`
- [ ] Remove or use `CssPropertyRegistry` in `core/css_registry/`
- [ ] Remove or use `ArbitraryValueParser` in `parser/`
- [ ] Remove or use `CssPropertyGenerator` in `generator/`

### Task 1.3: Fix Unused Import Warnings
- [ ] Remove all unused imports identified by compiler
- [ ] Run `cargo fmt` after removing imports

### Task 1.4: Fix Unused Variable Warnings
- [ ] Prefix unused variables with `_` or remove them
- [ ] Remove unnecessary `mut` keywords

### Task 1.5: Add Warning Prevention
- [ ] Add `#![deny(warnings)]` to `lib.rs` after all warnings are fixed
- [ ] Add `#![deny(clippy::all)]` for clippy enforcement

---

## Task Group 2: Dead Code Module Cleanup

### Task 2.1: Audit Module Usage
- [ ] Search workspace for `CssPropertyRegistry` usage: `grep -r "CssPropertyRegistry" crates/`
- [ ] Search workspace for `ArbitraryValueParser` usage
- [ ] Search workspace for `CssPropertyGenerator` usage
- [ ] Document findings in this task file

### Task 2.2: Remove Unused Modules
- [ ] Delete `crates/style/src/core/css_registry/` directory (if confirmed unused)
- [ ] Delete `crates/style/src/parser/arbitrary.rs` (if confirmed unused)
- [ ] Update `mod.rs` files to remove references to deleted modules

### Task 2.3: Remove Unused Enum Variants
- [ ] Remove `SerializerError::SerializationFailed` if never constructed
- [ ] Verify no match arms become unreachable after removal

### Task 2.4: Clean Up Utility Functions
- [ ] Remove `chrono_lite_timestamp` function
- [ ] Remove `is_leap_year` function
- [ ] Remove any other unused utility functions discovered

---

## Task Group 3: Versioning and Changelog

### Task 3.1: Populate CHANGELOG.md
- [ ] Add Keep a Changelog header and format
- [ ] Document initial features under `[0.1.0]` section
- [ ] Add `[Unreleased]` section for ongoing changes
- [ ] Include date placeholder for release

### Task 3.2: Version Documentation
- [ ] Verify Cargo.toml version inheritance is working
- [ ] Add version badge to README if not present
- [ ] Document versioning policy in CONTRIBUTING.md (if exists)

---

## Task Group 4: Error Handling

### Task 4.1: Add thiserror Dependency
- [ ] Add `thiserror = "1.0"` to Cargo.toml dependencies
- [ ] Run `cargo build` to verify dependency resolves

### Task 4.2: Enhance StyleError Enum
- [ ] Add `ParseError` variant with line/column info
- [ ] Add `BinaryError` variant wrapping `BinaryDawnError`
- [ ] Add `ThemeError` variant for theme-related errors
- [ ] Implement `#[from]` conversions for sub-errors

### Task 4.3: Audit Panic Points
- [ ] Search for `unwrap()` calls in library code
- [ ] Search for `expect()` calls in library code
- [ ] Search for `panic!()` macros in library code
- [ ] Convert panics to Result returns where appropriate

### Task 4.4: Add Error Context
- [ ] Ensure all errors include relevant file paths
- [ ] Add line numbers to parse errors where available
- [ ] Add operation context to IO errors

---

## Task Group 5: Observability

### Task 5.1: Add Tracing Dependency
- [ ] Add `tracing = "0.1"` to Cargo.toml dependencies
- [ ] Run `cargo build` to verify dependency resolves

### Task 5.2: Instrument Public Functions
- [ ] Add `#[instrument]` to `compile()` function
- [ ] Add `#[instrument]` to `BinaryDawnWriter::build()`
- [ ] Add `#[instrument]` to `BinaryDawnReader::new()`
- [ ] Add `#[instrument]` to theme generation functions

### Task 5.3: Add Logging Statements
- [ ] Add `info!` log for compilation completion with stats
- [ ] Add `debug!` logs for intermediate steps
- [ ] Add `error!` logs for all error paths
- [ ] Add `warn!` logs for recoverable issues

### Task 5.4: Clean Up Telemetry Module
- [ ] Audit `telemetry/` module for completeness
- [ ] Either complete implementation or remove module
- [ ] Update lib.rs exports accordingly

---

## Task Group 6: Performance Validation

### Task 6.1: Audit Existing Benchmarks
- [ ] Review `benches/style_benchmark.rs` for completeness
- [ ] Review `benches/binary_styles_benchmark.rs` for completeness
- [ ] Identify missing benchmark coverage

### Task 6.2: Add Missing Benchmarks
- [ ] Add `class_lookup_single` benchmark (target: < 50µs)
- [ ] Add `class_lookup_batch_100` benchmark (target: < 1ms)
- [ ] Add `html_extraction` benchmark with various sizes

### Task 6.3: Run and Document Benchmarks
- [ ] Run `cargo bench` and capture results
- [ ] Document benchmark results in benches/README.md
- [ ] Update README.md performance table with actual results

### Task 6.4: Validate README Claims
- [ ] Compare README performance claims to benchmark results
- [ ] Update or remove unverified claims
- [ ] Add benchmark reproduction instructions

---

## Task Group 7: Stub Implementation Resolution

### Task 7.1: Audit from_image() Implementation
- [ ] Review current `from_image()` implementation in theme module
- [ ] Decide: complete implementation OR mark as experimental
- [ ] If keeping: add `#[doc(hidden)]` or feature flag
- [ ] If removing: delete from public API

### Task 7.2: Clean Up Experimental Features
- [ ] Identify all stub/placeholder implementations
- [ ] Add `#[cfg(feature = "experimental")]` where appropriate
- [ ] Document experimental features in README

---

## Task Group 8: Test Coverage

### Task 8.1: Create Integration Test File
- [ ] Create `tests/integration.rs` file
- [ ] Add end-to-end test for `compile()` with valid HTML
- [ ] Add test for `compile()` with empty HTML
- [ ] Add test for `compile()` with malformed HTML

### Task 8.2: Add Error Path Tests
- [ ] Create `tests/error_handling.rs` file
- [ ] Add test for non-existent input file
- [ ] Add test for unwritable output path
- [ ] Add test for invalid binary format parsing

### Task 8.3: Verify Property Tests Run
- [ ] Confirm property tests run with `cargo test`
- [ ] Add property tests to CI if not already included
- [ ] Document property test coverage

### Task 8.4: Add Public API Tests
- [ ] Ensure each public function has at least one test
- [ ] Add tests for edge cases (empty input, large input, unicode)

---

## Task Group 9: Module Structure Cleanup

### Task 9.1: Audit Public API Surface
- [ ] List all `pub` items in lib.rs
- [ ] Identify items that should be `pub(crate)` instead
- [ ] Document intended public API

### Task 9.2: Fix Module Visibility
- [ ] Change internal modules to `pub(crate)`
- [ ] Keep only user-facing modules as `pub`
- [ ] Update any external code that breaks

### Task 9.3: Clean Up Prelude
- [ ] Replace `pub use crate::binary::*` with specific exports
- [ ] Replace `pub use crate::serializer::*` with specific exports
- [ ] Limit prelude to < 10 most common items

### Task 9.4: Remove Unused Re-exports
- [ ] Audit all `pub use` statements
- [ ] Remove re-exports that are never used externally

---

## Task Group 10: Documentation Accuracy

### Task 10.1: Audit README.md
- [ ] Verify all code examples compile with `cargo test --doc`
- [ ] Update performance table with benchmark results
- [ ] Remove or update unverified claims
- [ ] Ensure feature list matches implementation

### Task 10.2: Fix Doc Comment References
- [ ] Search for `**Validates: Requirements` in code
- [ ] Update or remove invalid requirement references
- [ ] Ensure referenced requirements exist

### Task 10.3: Add Missing Documentation
- [ ] Add module-level doc comments to all public modules
- [ ] Add doc comments to all public functions
- [ ] Add examples to complex functions

### Task 10.4: Verify Doc Tests
- [ ] Run `cargo test --doc`
- [ ] Fix any failing doc tests
- [ ] Add `ignore` attribute to examples that can't run standalone

---

## Completion Checklist

### Phase 1: Hygiene (Tasks 1, 2, 9)
- [ ] Zero compiler warnings
- [ ] Zero clippy warnings
- [ ] No dead code
- [ ] Clean module structure

### Phase 2: Quality (Tasks 4, 5, 10)
- [ ] Consistent error handling
- [ ] Tracing instrumentation
- [ ] Accurate documentation

### Phase 3: Validation (Tasks 6, 8)
- [ ] Verified performance claims
- [ ] Comprehensive test coverage

### Phase 4: Release (Tasks 3, 7)
- [ ] Populated CHANGELOG
- [ ] No stub implementations in public API
- [ ] Ready for 0.1.0 release
