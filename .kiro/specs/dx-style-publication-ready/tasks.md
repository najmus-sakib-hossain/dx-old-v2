# Implementation Tasks: dx-style Publication Ready

## Overview

This implementation plan prepares dx-style for publication on crates.io. Tasks are organized by priority and can be completed incrementally while maintaining a working build.

## Tasks

- [ ] 1. Security Layer Implementation
  - [ ] 1.1 Create security module structure
    - Create `crates/style/src/security/mod.rs`
    - Create `crates/style/src/security/limits.rs`
    - Create `crates/style/src/security/sanitizer.rs`
    - Add `pub mod security;` to `lib.rs`
    - _Requirements: 1.1, 1.2, 1.6_

  - [ ] 1.2 Implement SecurityLimits struct
    - Define `SecurityLimits` with all limit fields
    - Implement `Default` with production-safe defaults
    - Implement `SecurityLimits::strict()` for high-security environments
    - Add builder pattern for custom configuration
    - _Requirements: 1.2, 1.3, 1.4, 1.5_

  - [ ] 1.3 Implement CSS value sanitizer
    - Create `sanitize_arbitrary_value()` function
    - Block `javascript:`, `vbscript:`, `expression(`, `@import` patterns
    - Block `behavior:`, `-moz-binding:` patterns
    - Enforce maximum value length
    - Return `SanitizationError` with descriptive messages
    - _Requirements: 1.1, 1.2_

  - [ ] 1.4 Integrate sanitizer into arbitrary value parser
    - Update `parser/arbitrary.rs` to call sanitizer
    - Pass `SecurityLimits` through parsing pipeline
    - Add tests for blocked patterns
    - _Requirements: 1.1, 1.7_

  - [ ] 1.5 Implement Binary Dawn validator
    - Create `crates/style/src/binary/validator.rs`
    - Validate magic bytes before processing
    - Enforce file size limits
    - Validate checksum if present
    - _Requirements: 1.3, 1.4_

  - [ ] 1.6 Integrate validator into BinaryDawnReader
    - Call validator in `BinaryDawnReader::new()`
    - Return `BinaryDawnError` for validation failures
    - Add tests for oversized and malformed files
    - _Requirements: 1.3, 1.4, 1.7_

  - [ ] 1.7 Add HTML input size validation
    - Update `parser/mod.rs` to check input size
    - Return error for oversized inputs
    - Add configurable limit via `SecurityLimits`
    - _Requirements: 1.5, 1.7_

- [ ] 2. Checkpoint - Security layer compiles
  - Run `cargo build -p dx-style`
  - Run `cargo test -p dx-style`
  - Verify no panics on malformed input

- [ ] 3. API Stability
  - [ ] 3.1 Add non_exhaustive to StyleError
    - Add `#[non_exhaustive]` attribute to `StyleError` enum
    - Update all match statements to include wildcard arm
    - _Requirements: 2.1_

  - [ ] 3.2 Add non_exhaustive to BinaryDawnError
    - Add `#[non_exhaustive]` attribute
    - Update match statements in tests
    - _Requirements: 2.1_

  - [ ] 3.3 Add non_exhaustive to ThemeError
    - Add `#[non_exhaustive]` attribute
    - Update match statements
    - _Requirements: 2.1_

  - [ ] 3.4 Add non_exhaustive to ImportError
    - Add `#[non_exhaustive]` attribute
    - Update match statements
    - _Requirements: 2.1_

  - [ ] 3.5 Add non_exhaustive to SanitizationError
    - Add `#[non_exhaustive]` attribute
    - _Requirements: 2.1_

  - [ ] 3.6 Review and hide internal APIs
    - Audit all `pub` items in lib.rs
    - Change internal items to `pub(crate)`
    - Add `#[doc(hidden)]` to items that must be public but aren't API
    - Document stable API in module-level docs
    - _Requirements: 2.3, 2.4, 2.5_

  - [ ] 3.7 Create prelude module
    - Create `src/prelude.rs` with commonly used types
    - Re-export stable API types
    - Document what's included in prelude
    - _Requirements: 2.3_

- [ ] 4. Checkpoint - API stability verified
  - Run `cargo build -p dx-style`
  - Run `cargo test -p dx-style`
  - Verify public API is minimal and documented

- [ ] 5. Image Processing Implementation
  - [ ] 5.1 Create image extraction module
    - Create `crates/style/src/theme/image.rs`
    - Add `#[cfg(feature = "image")]` guards
    - _Requirements: 7.1, 7.4_

  - [ ] 5.2 Implement proper image decoding
    - Use `image` crate to decode PNG, JPEG, WebP
    - Handle decoding errors with descriptive messages
    - _Requirements: 7.1, 7.3_

  - [ ] 5.3 Implement dominant color extraction
    - Sample pixels efficiently (every Nth pixel)
    - Quantize colors to reduce color space
    - Sort by frequency and return top N colors
    - _Requirements: 7.2_

  - [ ] 5.4 Update ThemeGenerator to use proper extraction
    - Replace hash-based stub with real extraction
    - Fall back to error when image feature disabled
    - _Requirements: 7.1, 7.4_

  - [ ] 5.5 Add image-to-theme example
    - Create `examples/image_theme.rs`
    - Demonstrate loading image and generating theme
    - _Requirements: 7.5_

- [ ] 6. Checkpoint - Image processing works
  - Run `cargo build -p dx-style --features image`
  - Run `cargo test -p dx-style --features image`
  - Verify example runs successfully

- [ ] 7. Documentation Completeness
  - [ ] 7.1 Add rustdoc to all public items
    - Document all public functions with examples
    - Document all public structs and their fields
    - Document all public enums and their variants
    - _Requirements: 3.1, 3.2_

  - [ ] 7.2 Create SECURITY.md
    - Document security limits and defaults
    - Document blocked CSS patterns
    - Document vulnerability reporting process
    - _Requirements: 1.6_

  - [ ] 7.3 Create MIGRATION.md
    - Document breaking changes from pre-1.0
    - Document new features
    - Provide code migration examples
    - _Requirements: 3.6_

  - [ ] 7.4 Update CHANGELOG.md
    - Follow Keep a Changelog format
    - Document all changes since last version
    - _Requirements: 3.5_

  - [ ] 7.5 Update README.md
    - Ensure all claims are accurate
    - Add security section
    - Add MSRV information
    - _Requirements: 3.4_

  - [ ] 7.6 Verify documentation builds
    - Run `cargo doc --no-deps -p dx-style`
    - Fix any documentation warnings
    - _Requirements: 3.7_

- [ ] 8. Checkpoint - Documentation complete
  - Run `cargo doc --no-deps -p dx-style`
  - Verify no warnings
  - Review generated documentation

- [ ] 9. Testing Infrastructure
  - [ ] 9.1 Create fuzz testing directory
    - Create `crates/style/fuzz/` directory
    - Create `fuzz/Cargo.toml`
    - _Requirements: 4.2_

  - [ ] 9.2 Implement HTML parsing fuzz target
    - Create `fuzz/fuzz_targets/parse_html.rs`
    - Fuzz `extract_classes_fast` function
    - _Requirements: 4.2_

  - [ ] 9.3 Implement arbitrary value fuzz target
    - Create `fuzz/fuzz_targets/parse_arbitrary.rs`
    - Fuzz arbitrary value parser
    - _Requirements: 4.2_

  - [ ] 9.4 Implement Binary Dawn fuzz target
    - Create `fuzz/fuzz_targets/binary_dawn.rs`
    - Fuzz `BinaryDawnReader::new`
    - _Requirements: 4.2_

  - [ ] 9.5 Add property tests for security
    - Test sanitizer never produces dangerous output
    - Test size limits are enforced
    - Test binary validation catches malformed files
    - _Requirements: 4.3_

  - [ ] 9.6 Verify test coverage
    - Run coverage tool on core modules
    - Identify and fill coverage gaps
    - Target 80%+ line coverage
    - _Requirements: 4.1_

- [ ] 10. Checkpoint - Testing infrastructure ready
  - Run `cargo test -p dx-style`
  - Run fuzz tests for 1 minute each
  - Verify no crashes

- [ ] 11. Dependency Audit
  - [ ] 11.1 Run cargo audit
    - Install `cargo-audit` if needed
    - Run `cargo audit`
    - Address any vulnerabilities
    - _Requirements: 5.1_

  - [ ] 11.2 Review dependency tree
    - Run `cargo tree -p dx-style`
    - Identify unnecessary dependencies
    - Move optional deps behind feature flags
    - _Requirements: 5.2, 5.3_

  - [ ] 11.3 Document feature flags
    - Update Cargo.toml with feature descriptions
    - Document what each feature enables
    - _Requirements: 5.4_

  - [ ] 11.4 Verify stable Rust compatibility
    - Ensure no nightly-only features used
    - Test with MSRV (1.70.0)
    - _Requirements: 5.5_

- [ ] 12. Checkpoint - Dependencies clean
  - Run `cargo audit`
  - Verify no vulnerabilities
  - Verify builds on stable Rust

- [ ] 13. Inspirations Folder Cleanup
  - [ ] 13.1 Audit inspirations folder contents
    - Review each file for licensing
    - Identify what's actually used
    - _Requirements: 8.1, 8.2_

  - [ ] 13.2 Remove or relocate inspirations
    - Move to separate documentation repo if valuable
    - Or delete if not needed
    - Update any references
    - _Requirements: 8.1, 8.3_

- [ ] 14. Release Infrastructure
  - [ ] 14.1 Update Cargo.toml metadata
    - Verify description, license, repository fields
    - Add documentation URL
    - Verify keywords and categories
    - _Requirements: 6.1_

  - [ ] 14.2 Verify license files
    - Ensure LICENSE-MIT exists
    - Ensure LICENSE-APACHE exists
    - _Requirements: 6.3_

  - [ ] 14.3 Add MSRV to Cargo.toml
    - Add `rust-version = "1.70"` field
    - Document in README
    - _Requirements: 6.6_

  - [ ] 14.4 Update CI configuration
    - Add multi-platform testing
    - Add clippy with -D warnings
    - Add documentation build check
    - Add MSRV check
    - _Requirements: 6.4, 6.5_

  - [ ] 14.5 Test publish dry-run
    - Run `cargo publish --dry-run -p dx-style`
    - Fix any issues
    - _Requirements: 6.2_

  - [ ] 14.6 Set version to 1.0.0
    - Update version in Cargo.toml
    - Update CHANGELOG.md
    - _Requirements: 6.7_

- [ ] 15. Final Validation
  - [ ] 15.1 Run full test suite
    - `cargo test --all-features -p dx-style`
    - Verify all tests pass
    - _Requirements: All_

  - [ ] 15.2 Run clippy strict
    - `cargo clippy -p dx-style -- -D warnings`
    - Fix any warnings
    - _Requirements: 6.5_

  - [ ] 15.3 Build documentation
    - `cargo doc --no-deps -p dx-style`
    - Verify no warnings
    - _Requirements: 3.7_

  - [ ] 15.4 Cross-platform verification
    - Test on Linux, macOS, Windows
    - Or verify CI passes on all platforms
    - _Requirements: 4.6, 6.4_

  - [ ] 15.5 Final publish dry-run
    - `cargo publish --dry-run -p dx-style`
    - Verify success
    - _Requirements: 6.2_

## Notes

- Security tasks (1.x) are highest priority - complete first
- API stability (3.x) should be done before documentation
- Fuzz testing requires `cargo-fuzz` and nightly Rust for development
- Image feature is optional - can be deferred if needed
- inspirations/ cleanup is low risk and can be done anytime
