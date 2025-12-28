# Implementation Plan: dx-media Production Ready

## Overview

This plan implements production readiness enhancements for dx-media, focusing on API stability, security hardening, resilience patterns, and release preparation. Tasks are ordered to build incrementally with verification checkpoints.

## Tasks

- [ ] 1. API Stability Enhancements
  - [ ] 1.1 Add #[non_exhaustive] to public enums
    - Add attribute to `MediaType`, `DxError`, `SearchMode`, `License`, `CircuitState`
    - File: `src/types.rs`, `src/error.rs`, `src/engine/circuit_breaker.rs`
    - _Requirements: 1.3_
  - [ ] 1.2 Audit and consolidate lib.rs exports
    - Review all `pub use` statements for intentional exposure
    - Add `#[doc(hidden)]` to internal items that must be public
    - Group exports with documentation comments
    - File: `src/lib.rs`
    - _Requirements: 1.1, 1.2_
  - [ ] 1.3 Write property test for public API stability
    - **Property 1: Error Context Completeness**
    - Verify all provider errors contain provider name and context
    - **Validates: Requirements 2.2, 2.4**

- [ ] 2. Error Handling Enhancements
  - [ ] 2.1 Enhance DxError with response body field
    - Add `response_body: Option<String>` to `ProviderApi` variant
    - Update error construction in provider implementations
    - File: `src/error.rs`, `src/providers/*.rs`
    - _Requirements: 2.1, 2.4_
  - [ ] 2.2 Verify error source chaining
    - Ensure all variants with underlying errors have `#[source]`
    - Add `source()` method tests
    - File: `src/error.rs`
    - _Requirements: 2.3_
  - [ ] 2.3 Write property test for error source chaining
    - **Property 2: Error Source Chaining**
    - Verify errors with underlying causes properly chain via source()
    - **Validates: Requirements 2.3**
  - [ ] 2.4 Add is_retryable() and retry_after() methods
    - Implement helper methods on DxError for retry logic
    - File: `src/error.rs`
    - _Requirements: 2.1_
  - [ ] 2.5 Write property test for no panics
    - **Property 3: No Panics on Any Input**
    - Use proptest to verify public functions don't panic on random inputs
    - **Validates: Requirements 2.5**

- [ ] 3. Checkpoint - Verify error handling
  - Run `cargo test -p dx-media` - all tests must pass
  - Run `cargo clippy -p dx-media` - zero warnings
  - _Requirements: 8.4_

- [ ] 4. Security Hardening
  - [ ] 4.1 Verify URL validation coverage
    - Review `validate_url()` in `src/http.rs`
    - Ensure all private IP ranges are blocked
    - Add tests for edge cases (IPv6, encoded URLs)
    - File: `src/http.rs`
    - _Requirements: 3.1_
  - [ ] 4.2 Write property test for SSRF URL validation
    - **Property 4: SSRF URL Validation**
    - Generate random private IPs and verify rejection
    - **Validates: Requirements 3.1**
  - [ ] 4.3 Verify filename sanitization coverage
    - Review `sanitize_filename()` in `src/http.rs`
    - Add tests for Unicode, null bytes, reserved names
    - File: `src/http.rs`
    - _Requirements: 3.2_
  - [ ] 4.4 Write property test for filename sanitization
    - **Property 5: Filename Sanitization Safety**
    - Generate random strings and verify no path traversal in output
    - **Validates: Requirements 3.2**
  - [ ] 4.5 Add response size limiting
    - Add `max_response_size` config option (default: 100MB)
    - Implement size check in HttpClient
    - Add `ResponseTooLarge` error variant
    - File: `src/http.rs`, `src/error.rs`, `src/config.rs`
    - _Requirements: 3.3_

- [ ] 5. Resilience Enhancements
  - [ ] 5.1 Verify circuit breaker implementation
    - Review `CircuitBreaker` in `src/engine/circuit_breaker.rs`
    - Ensure thread-safety with atomic operations
    - Add integration with provider search
    - File: `src/engine/circuit_breaker.rs`, `src/engine/search.rs`
    - _Requirements: 4.2, 4.3_
  - [ ] 5.2 Write property test for circuit breaker threshold
    - **Property 6: Circuit Breaker Opens After Threshold**
    - Verify N failures opens circuit for any N >= threshold
    - **Validates: Requirements 4.2**
  - [ ] 5.3 Write property test for circuit breaker blocking
    - **Property 7: Circuit Breaker Blocks When Open**
    - Verify open circuit rejects requests without network calls
    - **Validates: Requirements 4.3**
  - [ ] 5.4 Enhance rate limiter with per-provider tracking
    - Add provider-specific rate limit configuration
    - Implement `ProviderRateLimiter` wrapper
    - File: `src/http.rs`, `src/engine/search.rs`
    - _Requirements: 4.4_
  - [ ] 5.5 Write property test for rate limiter
    - **Property 8: Rate Limiter Enforces Delays**
    - Verify minimum delay between consecutive requests
    - **Validates: Requirements 4.4**

- [ ] 6. Checkpoint - Verify security and resilience
  - Run `cargo test -p dx-media` - all tests must pass
  - Run `cargo clippy -p dx-media` - zero warnings
  - _Requirements: 8.4_

- [ ] 7. Configuration Validation
  - [ ] 7.1 Implement Config::validate() method
    - Validate timeout_secs (1-3600)
    - Validate concurrent_downloads (1-100)
    - Validate retry_attempts (0-10)
    - Validate cache_ttl_hours (1-8760)
    - File: `src/config.rs`
    - _Requirements: 5.1_
  - [ ] 7.2 Write property test for config validation
    - **Property 9: Config Validation Rejects Invalid Ranges**
    - Generate random config values and verify validation
    - **Validates: Requirements 5.1**
  - [ ] 7.3 Add API key format validation
    - Validate API key formats for known providers
    - Return descriptive errors for invalid formats
    - File: `src/config.rs`
    - _Requirements: 5.3_
  - [ ] 7.4 Write property test for API key validation
    - **Property 10: Invalid API Key Format Rejection**
    - Generate invalid API key formats and verify rejection
    - **Validates: Requirements 5.3**
  - [ ] 7.5 Ensure directory creation on config load
    - Create media_dir, cache_dir, temp_dir if missing
    - Handle permission errors gracefully
    - File: `src/config.rs`
    - _Requirements: 5.2_

- [ ] 8. Logging and Observability
  - [ ] 8.1 Review and standardize log levels
    - ERROR: Unrecoverable errors only
    - WARN: Circuit breaker changes, rate limiting, retries
    - DEBUG: HTTP requests/responses, provider queries
    - TRACE: Internal state, parsing details
    - File: `src/engine/*.rs`, `src/providers/*.rs`
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_
  - [ ] 8.2 Add structured logging with tracing spans
    - Add `#[instrument]` to key functions
    - Include provider name, query, count in spans
    - File: `src/engine/search.rs`, `src/engine/download.rs`
    - _Requirements: 6.1, 6.2_
  - [ ] 8.3 Verify no sensitive data in logs
    - Review all log statements for API keys, tokens
    - Redact sensitive fields in debug output
    - File: `src/config.rs`, `src/providers/*.rs`
    - _Requirements: 3.4_

- [ ] 9. Checkpoint - Verify configuration and logging
  - Run `cargo test -p dx-media` - all tests must pass
  - Run `cargo clippy -p dx-media` - zero warnings
  - _Requirements: 8.4_

- [ ] 10. Documentation Completeness
  - [ ] 10.1 Enhance crate-level documentation
    - Add comprehensive quick start example
    - Document feature flags and their effects
    - Add "Common Patterns" section
    - File: `src/lib.rs`
    - _Requirements: 7.1, 7.3_
  - [ ] 10.2 Add examples to complex public functions
    - Document DxMedia::search() with examples
    - Document Config::load() with examples
    - Document error handling patterns
    - File: `src/engine/dx.rs`, `src/config.rs`, `src/error.rs`
    - _Requirements: 7.2_
  - [ ] 10.3 Update README with production guidance
    - Add installation instructions
    - Document MSRV (1.85+)
    - Add security considerations section
    - File: `crates/media/README.md`
    - _Requirements: 7.4_
  - [ ] 10.4 Verify documentation builds without warnings
    - Run `cargo doc -p dx-media --no-deps`
    - Fix any remaining doc warnings
    - _Requirements: 7.5, 8.1_

- [ ] 11. Release Preparation
  - [ ] 11.1 Verify Cargo.toml metadata
    - Confirm description, license, repository, keywords, categories
    - Verify exclude patterns for unnecessary files
    - File: `crates/media/Cargo.toml`
    - _Requirements: 9.1_
  - [ ] 11.2 Create or verify LICENSE file
    - Ensure MIT license file exists in crate root
    - File: `crates/media/LICENSE`
    - _Requirements: 9.2_
  - [ ] 11.3 Create CHANGELOG.md
    - Document all changes for v1.0.0 release
    - Follow Keep a Changelog format
    - File: `crates/media/CHANGELOG.md`
    - _Requirements: 9.3_
  - [ ] 11.4 Run cargo publish --dry-run
    - Verify package builds correctly
    - Fix any packaging errors
    - _Requirements: 9.4_

- [ ] 12. Performance Verification
  - [ ] 12.1 Verify connection pooling configuration
    - Confirm HttpClient uses connection pooling
    - Document pool settings in code comments
    - File: `src/http.rs`
    - _Requirements: 10.5_
  - [ ] 12.2 Verify streaming downloads
    - Confirm large file downloads use streaming
    - Add memory usage documentation
    - File: `src/engine/download.rs`
    - _Requirements: 10.3_
  - [ ] 12.3 Add concurrent download test
    - Test multiple simultaneous downloads
    - Verify async runtime not blocked
    - File: `tests/integration_tests.rs`
    - _Requirements: 10.2_

- [ ] 13. Final Verification Checkpoint
  - Run `cargo test -p dx-media` - all tests must pass
  - Run `cargo clippy -p dx-media` - zero warnings
  - Run `cargo doc -p dx-media --no-deps` - no warnings
  - Run `cargo fmt --check -p dx-media` - formatting clean
  - Run `cargo publish --dry-run -p dx-media` - no errors
  - _Requirements: 5.5, 7.5, 8.4, 9.4_

## Notes

- All tasks are required for comprehensive production readiness
- Each checkpoint verifies incremental progress
- Property tests use `proptest` crate with minimum 100 iterations
- All property tests reference their design document property number
- Security-related tasks should be reviewed carefully before marking complete

