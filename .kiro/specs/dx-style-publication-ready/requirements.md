# Requirements Document: dx-style Publication Ready

## Introduction

This specification defines the requirements for making the `dx-style` crate ready for publication on crates.io as a professional, externally-consumable library. The previous hardening spec addressed internal architecture issues. This spec focuses on the remaining gaps for external publication:

1. **Security hardening** for untrusted inputs
2. **API stability** with non-exhaustive enums and sealed traits
3. **Documentation** completeness for public API
4. **Testing** coverage and fuzz testing
5. **Dependency** audit and cleanup
6. **Release** infrastructure

The goal is to achieve a 1.0.0 release that external developers can confidently depend on.

## Glossary

- **CSS_Injection**: Malicious CSS that exploits arbitrary value parsing to inject harmful styles
- **DoS_Attack**: Denial of Service attack via oversized inputs or algorithmic complexity
- **Fuzz_Testing**: Automated testing with random/malformed inputs to find crashes
- **Non_Exhaustive**: Rust attribute allowing future enum variants without breaking changes
- **MSRV**: Minimum Supported Rust Version
- **Semver**: Semantic Versioning for API compatibility guarantees
- **crates.io**: The official Rust package registry

## Requirements

### Requirement 1: Security Hardening for Untrusted Inputs

**User Story:** As a developer using dx-style in a web application, I want the library to safely handle untrusted user inputs so that malicious CSS cannot be injected.

#### Acceptance Criteria

1. WHEN parsing arbitrary CSS values (bracket syntax), THE Parser SHALL reject values containing `javascript:`, `expression(`, `vbscript:`, or `@import` patterns
2. WHEN parsing arbitrary CSS values, THE Parser SHALL enforce a maximum length of 10,000 characters (configurable)
3. WHEN loading Binary Dawn files, THE Reader SHALL validate the magic bytes and checksum before processing
4. WHEN loading Binary Dawn files, THE Reader SHALL enforce a maximum file size of 100MB (configurable)
5. WHEN processing HTML input, THE Parser SHALL enforce a maximum input size of 50MB (configurable)
6. THE crate SHALL document all security limits in a SECURITY.md file
7. THE crate SHALL NOT panic on any malformed input; all failures SHALL return Result types

### Requirement 2: API Stability for External Consumers

**User Story:** As a library consumer, I want stable API guarantees so that minor version updates don't break my code.

#### Acceptance Criteria

1. ALL public enums SHALL be marked with `#[non_exhaustive]` to allow future variant additions
2. ALL public structs with public fields SHALL use builder patterns or be marked `#[non_exhaustive]`
3. THE crate SHALL define a clear public API surface in `lib.rs` with explicit re-exports
4. THE crate SHALL hide internal implementation details using `pub(crate)` visibility
5. THE crate SHALL document which types are part of the stable API in module-level docs
6. THE crate SHALL maintain backward compatibility within major versions per Semver

### Requirement 3: Documentation Completeness

**User Story:** As a new user, I want comprehensive documentation so that I can quickly understand and use the library.

#### Acceptance Criteria

1. ALL public items (functions, structs, enums, traits) SHALL have rustdoc comments
2. ALL public functions SHALL include at least one code example in their documentation
3. THE crate SHALL include a `examples/` directory with at least 5 runnable examples
4. THE README SHALL accurately reflect current capabilities without overpromising
5. THE crate SHALL include a CHANGELOG.md following Keep a Changelog format
6. THE crate SHALL include a MIGRATION.md guide for users upgrading between versions
7. `cargo doc --no-deps` SHALL complete without warnings

### Requirement 4: Testing Completeness

**User Story:** As a maintainer, I want comprehensive test coverage so that regressions are caught before release.

#### Acceptance Criteria

1. THE crate SHALL maintain at least 80% line coverage for core modules
2. THE crate SHALL include fuzz tests for all parsing operations (HTML, CSS, Binary Dawn)
3. THE crate SHALL include property-based tests for all serialization round-trips
4. ALL bug fixes SHALL include regression tests
5. THE crate SHALL include integration tests exercising the full pipeline
6. `cargo test` SHALL pass on Linux, macOS, and Windows

### Requirement 5: Dependency Hygiene

**User Story:** As a security-conscious developer, I want minimal, well-maintained dependencies so that the library has a small attack surface.

#### Acceptance Criteria

1. `cargo audit` SHALL report no known vulnerabilities
2. THE crate SHALL minimize optional dependencies using feature flags
3. ALL dependencies SHALL be actively maintained (updated within last 2 years)
4. THE Cargo.toml SHALL document what each optional feature enables
5. THE crate SHALL not depend on nightly-only features

### Requirement 6: Release Infrastructure

**User Story:** As a crate publisher, I want automated release infrastructure so that publishing is reliable and consistent.

#### Acceptance Criteria

1. THE Cargo.toml SHALL include all required metadata: description, license, repository, documentation, keywords, categories
2. `cargo publish --dry-run` SHALL succeed without errors
3. THE crate SHALL include LICENSE-MIT and LICENSE-APACHE files
4. THE CI SHALL run on all supported platforms (Linux, macOS, Windows)
5. THE CI SHALL enforce clippy warnings as errors
6. THE crate SHALL document MSRV in Cargo.toml and README
7. THE version SHALL be set to 1.0.0 for initial stable release

### Requirement 7: Image Processing Implementation

**User Story:** As a user, I want to generate themes from images so that I can create cohesive color schemes from brand assets.

#### Acceptance Criteria

1. THE ThemeGenerator SHALL properly decode PNG, JPEG, and WebP images using the `image` crate
2. THE ThemeGenerator SHALL extract dominant colors using k-means clustering or similar algorithm
3. WHEN image processing fails, THE error message SHALL include the specific failure reason
4. THE image feature SHALL be optional and disabled by default to minimize binary size
5. THE crate SHALL include an example demonstrating image-to-theme generation

### Requirement 8: Inspirations Folder Cleanup

**User Story:** As a maintainer, I want a clean codebase without third-party code mixed in so that licensing is clear.

#### Acceptance Criteria

1. THE `inspirations/` folder SHALL be removed or moved outside the crate
2. IF third-party code is included, IT SHALL have clear attribution and compatible licensing
3. THE crate SHALL not include unused code or documentation from other projects

### Requirement 9: Performance Validation

**User Story:** As a performance-conscious developer, I want verified performance claims so that I can make informed decisions.

#### Acceptance Criteria

1. THE README performance claims SHALL be reproducible with documented methodology
2. THE crate SHALL include criterion benchmarks for performance-critical paths
3. `cargo bench` SHALL run without additional setup
4. THE CI SHALL track benchmark results to detect regressions

### Requirement 10: Error Message Quality

**User Story:** As a developer debugging issues, I want clear, actionable error messages so that I can quickly identify and fix problems.

#### Acceptance Criteria

1. ALL error types SHALL implement `std::error::Error` with proper `source()` chaining
2. ALL error messages SHALL include sufficient context (file path, line number, input snippet where applicable)
3. THE crate SHALL use `thiserror` consistently for all error types
4. ERROR messages SHALL suggest corrective actions where possible

