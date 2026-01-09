# Design Document

## Introduction

This document outlines the implementation approach for making `crates/style` production-ready. Each section maps to a requirement from requirements.md and provides concrete technical decisions and implementation strategies.

## Design Overview

The cleanup follows a phased approach:
1. **Phase 1 - Hygiene**: Eliminate warnings, remove dead code (Requirements 1, 2, 9)
2. **Phase 2 - Quality**: Error handling, observability, documentation (Requirements 4, 5, 10)
3. **Phase 3 - Validation**: Performance benchmarks, test coverage (Requirements 6, 8)
4. **Phase 4 - Release**: Versioning, changelog, final polish (Requirements 3, 7)

## Design Details

### Design 1: Warning Elimination Strategy

**Addresses Requirement 1: Eliminate All Compiler Warnings**

#### Approach
Run `cargo build 2>&1` and `cargo clippy 2>&1` to capture all warnings, then systematically address each category:

| Warning Type | Resolution Strategy |
|--------------|---------------------|
| `dead_code` | Evaluate if needed → wire in OR delete |
| `unused_imports` | Delete immediately |
| `unused_variables` | Prefix with `_` OR delete if parameter is truly unnecessary |
| `unused_mut` | Remove `mut` keyword |
| `unreachable_patterns` | Remove unreachable match arms |

#### Technical Decisions
- **Decision 1.1**: Use `#[allow(dead_code)]` ONLY for intentionally unused code with a comment explaining why
- **Decision 1.2**: Run clippy with `--all-features` to catch feature-gated warnings
- **Decision 1.3**: Add `#![deny(warnings)]` to lib.rs after cleanup to prevent regression

#### Validation
```bash
cargo build 2>&1 | grep -c "warning:" # Should output 0
cargo clippy --all-features 2>&1 | grep -c "warning:" # Should output 0
```

---

### Design 2: Dead Code Module Cleanup

**Addresses Requirement 2: Remove or Complete Dead Code Modules**

#### Analysis of Dead Code

| Module/Item | Location | Decision | Rationale |
|-------------|----------|----------|-----------|
| `CssPropertyRegistry` | `core/css_registry/` | **REMOVE** | Complex infrastructure with no callers; can be re-added when needed |
| `ArbitraryValueParser` | `parser/arbitrary.rs` | **REMOVE** | Unused parser extension; Tailwind arbitrary values not currently supported |
| `CssPropertyGenerator` | `generator/` | **EVALUATE** | May be used in build.rs; check before removing |
| `chrono_lite_timestamp` | `core/mod.rs` | **REMOVE** | Unused utility function |
| `is_leap_year` | `core/mod.rs` | **REMOVE** | Unused utility function |
| `is_easing` | `animation/` | **REMOVE** | Unused validation function |
| `SerializerError::SerializationFailed` | `serializer/` | **REMOVE** | Never constructed variant |

#### Technical Decisions
- **Decision 2.1**: Before removing any module, grep the entire workspace for usages: `grep -r "CssPropertyRegistry" crates/`
- **Decision 2.2**: Archive removed code in a git commit message for potential future reference
- **Decision 2.3**: If a module is partially used, extract only the used parts

#### File Changes
```
DELETE: crates/style/src/core/css_registry/ (entire directory)
DELETE: crates/style/src/parser/arbitrary.rs
MODIFY: crates/style/src/core/mod.rs (remove unused functions)
MODIFY: crates/style/src/serializer/mod.rs (remove unused enum variants)
```

---

### Design 3: Versioning and Release Discipline

**Addresses Requirement 3: Establish Proper Versioning and Release Discipline**

#### CHANGELOG Format
Follow [Keep a Changelog](https://keepachangelog.com/) format:

```markdown
# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [0.1.0] - 2026-01-XX

### Added
- Binary Dawn format for zero-copy CSS loading
- HTML class extraction with SIMD-optimized parsing
- Theme generation from color palettes
- Property-based testing for binary format correctness

### Changed
- Initial public release

### Fixed
- N/A (initial release)
```

#### Technical Decisions
- **Decision 3.1**: Start at version `0.1.0` to indicate pre-1.0 API instability
- **Decision 3.2**: Use workspace version inheritance but document the actual version in CHANGELOG
- **Decision 3.3**: Each PR that changes public API must update CHANGELOG under `[Unreleased]`

---

### Design 4: Error Handling Consistency

**Addresses Requirement 4: Implement Consistent Error Handling**

#### Error Type Hierarchy

```rust
// Top-level error for the crate
#[derive(Debug, thiserror::Error)]
pub enum StyleError {
    #[error("Failed to read input file {path:?}: {source}")]
    InputReadError { path: PathBuf, source: std::io::Error },
    
    #[error("Failed to write output file {path:?}: {source}")]
    OutputWriteError { path: PathBuf, source: std::io::Error },
    
    #[error("Style engine not initialized")]
    EngineNotInitialized,
    
    #[error("Parse error: {message}")]
    ParseError { message: String, line: Option<usize>, column: Option<usize> },
    
    #[error("Binary format error: {0}")]
    BinaryError(#[from] BinaryDawnError),
    
    #[error("Theme error: {0}")]
    ThemeError(#[from] ThemeError),
}
```

#### Technical Decisions
- **Decision 4.1**: Add `thiserror` dependency for derive macros (cleaner than manual impl)
- **Decision 4.2**: All public functions return `Result<T, StyleError>` - no panics in library code
- **Decision 4.3**: Use `#[from]` for automatic error conversion from sub-errors
- **Decision 4.4**: Include context (file path, line number) in all errors where available

#### Migration Pattern
```rust
// Before (panics)
fn parse_class(input: &str) -> Option<Class> {
    // returns None on failure, caller might unwrap
}

// After (explicit errors)
fn parse_class(input: &str) -> Result<Class, StyleError> {
    // returns descriptive error on failure
}
```

---

### Design 5: Production Observability

**Addresses Requirement 5: Add Production Observability**

#### Tracing Integration

```rust
use tracing::{debug, info, warn, error, instrument, span, Level};

#[instrument(skip(html_bytes), fields(input_size = html_bytes.len()))]
pub fn compile(input: PathBuf, output: PathBuf) -> Result<(), StyleError> {
    let _span = span!(Level::INFO, "style_compile", ?input, ?output).entered();
    
    debug!("Reading input file");
    let html_bytes = fs::read(&input)?;
    
    debug!(class_count = extracted.classes.len(), "Extracted classes");
    
    info!(
        input = ?input,
        output = ?output,
        classes = extracted.classes.len(),
        duration_ms = elapsed.as_millis(),
        "Compilation complete"
    );
    
    Ok(())
}
```

#### Technical Decisions
- **Decision 5.1**: Add `tracing` as a required dependency (not optional)
- **Decision 5.2**: Use `#[instrument]` on all public functions
- **Decision 5.3**: Log at appropriate levels:
  - `error!` - Failures that prevent operation completion
  - `warn!` - Recoverable issues, deprecation notices
  - `info!` - Operation completion with summary stats
  - `debug!` - Detailed operation progress
  - `trace!` - Very verbose, per-item processing
- **Decision 5.4**: Remove or complete the existing `telemetry` module

#### Cargo.toml Addition
```toml
[dependencies]
tracing = "0.1"
```

---

### Design 6: Performance Validation

**Addresses Requirement 6: Validate Performance Claims**

#### Benchmark Suite Structure

```
crates/style/benches/
├── style_benchmark.rs      # Existing - enhance
├── binary_styles_benchmark.rs  # Existing - enhance
└── README.md               # Document how to run and interpret
```

#### Required Benchmarks

| Benchmark | Target | Measurement |
|-----------|--------|-------------|
| `class_lookup_single` | < 50µs | Time to look up one class |
| `class_lookup_batch_100` | < 1ms | Time to look up 100 classes |
| `binary_dawn_parse` | < 100µs | Time to parse 1KB binary file |
| `binary_dawn_lookup` | < 1µs | Time for binary search lookup |
| `html_extraction_1kb` | < 500µs | Time to extract classes from 1KB HTML |

#### Technical Decisions
- **Decision 6.1**: Use `criterion` for statistical benchmarking (already in dev-dependencies)
- **Decision 6.2**: Run benchmarks on CI with `--save-baseline` for regression detection
- **Decision 6.3**: Update README performance table only with reproducible benchmark results
- **Decision 6.4**: Include benchmark hardware specs in results (or use relative comparisons)

#### README Update Pattern
```markdown
## Performance

Benchmarks run on [describe CI hardware or "your machine"]:

| Operation | Time | Measured |
|-----------|------|----------|
| Class lookup | 45µs | `cargo bench class_lookup_single` |
| Binary parse | 89µs | `cargo bench binary_dawn_parse` |
```

---

### Design 7: Stub Implementation Resolution

**Addresses Requirement 7: Complete or Remove Stub Implementations**

#### Stub Analysis

| Stub | Current Behavior | Decision |
|------|------------------|----------|
| `from_image()` theme | Hashes bytes, returns default theme | **REMOVE** from public API, keep internal |
| `ArbitraryValueParser` | Exists but never called | **REMOVE** entirely |
| `telemetry` module | Partially implemented | **COMPLETE** with tracing integration |

#### Technical Decisions
- **Decision 7.1**: For `from_image()`: Make it `pub(crate)` and add doc comment explaining it's a placeholder
- **Decision 7.2**: Add `#[doc(hidden)]` to any experimental APIs that must remain public
- **Decision 7.3**: Use feature flags for incomplete features: `#[cfg(feature = "experimental")]`

---

### Design 8: Test Coverage Improvement

**Addresses Requirement 8: Improve Test Coverage**

#### Test Categories

```
crates/style/
├── src/
│   └── **/*.rs          # Unit tests in each module
└── tests/
    ├── integration.rs   # End-to-end pipeline tests
    ├── error_handling.rs # Error condition tests
    └── binary_format.rs # Binary Dawn format tests
```

#### Required Test Coverage

| Area | Current | Target | Priority |
|------|---------|--------|----------|
| `compile()` function | 1 test | 5+ tests | HIGH |
| Error paths | 1 test | 10+ tests | HIGH |
| Binary Dawn format | Good (property tests) | Maintain | MEDIUM |
| Theme generation | Unknown | 3+ tests | MEDIUM |
| Parser edge cases | Unknown | 5+ tests | MEDIUM |

#### Technical Decisions
- **Decision 8.1**: Add integration test file `tests/integration.rs` for full pipeline
- **Decision 8.2**: Use `#[should_panic]` sparingly; prefer `Result` assertions
- **Decision 8.3**: Property tests should run in normal `cargo test` (not just benchmarks)
- **Decision 8.4**: Add test for each public API function

---

### Design 9: Module Structure Cleanup

**Addresses Requirement 9: Clean Up Module Structure**

#### Current vs Target Structure

```
# Current (problematic)
pub mod prelude {
    pub use crate::binary::*;      # Exports everything
    pub use crate::serializer::*;  # Exports everything
}

# Target (intentional)
pub mod prelude {
    pub use crate::binary::dawn::{BinaryDawnReader, BinaryDawnWriter};
    pub use crate::StyleError;
    pub use crate::compile;
}
```

#### Technical Decisions
- **Decision 9.1**: Prelude exports only the most common items (< 10 items)
- **Decision 9.2**: Remove `pub` from internal modules that shouldn't be public API
- **Decision 9.3**: Use `pub(crate)` for items needed across modules but not externally
- **Decision 9.4**: Document public API surface in lib.rs doc comment

#### Visibility Audit
```rust
// Before
pub mod core;           // Exposes internal engine details
pub mod integration;    // Exposes internal integration code

// After  
pub(crate) mod core;    // Internal only
pub(crate) mod integration;  // Internal only
pub mod binary;         // Public - users need this
pub mod theme;          // Public - users need this
```

---

### Design 10: Documentation Accuracy

**Addresses Requirement 10: Documentation Accuracy**

#### Documentation Audit Checklist

- [ ] README.md performance claims match benchmark results
- [ ] All code examples in README compile
- [ ] Doc comments reference existing requirements (or remove references)
- [ ] Feature list matches actually implemented features
- [ ] Installation instructions are accurate

#### Technical Decisions
- **Decision 10.1**: Add `#![doc = include_str!("../README.md")]` to lib.rs for docs.rs
- **Decision 10.2**: Use `cargo test --doc` to verify doc examples compile
- **Decision 10.3**: Remove or update any `**Validates: Requirements X.Y**` comments
- **Decision 10.4**: Add `<!-- AUTOGENERATED -->` markers for sections that should match code

## Dependencies

### New Dependencies
```toml
[dependencies]
thiserror = "1.0"    # For error derive macros
tracing = "0.1"      # For observability
```

### Dependency Audit
- Review if all current dependencies are actually used
- Consider removing `colored` if tracing handles output formatting
- Verify `winapi` is needed (Windows-specific code)

## Risks and Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| Removing "dead" code that's actually used elsewhere | HIGH | Grep entire workspace before deletion |
| Breaking public API | MEDIUM | This is pre-1.0, document breaking changes |
| Performance regression from added tracing | LOW | Use `#[instrument(level = "debug")]` for hot paths |
| Incomplete migration leaves codebase worse | MEDIUM | Complete each phase fully before starting next |

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2026-01-10 | Kiro | Initial design document |
