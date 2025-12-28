# Implementation Plan: DX Media Production Ready

## Overview

This implementation plan transforms the `dx-media` crate from a prototype into a production-ready library through systematic improvements to error handling, testing, resilience, and security. Tasks are ordered to build foundational changes first, then layer on testing and resilience features.

## Tasks

- [-] 1. Foundation: Error Handling Improvements
  - [x] 1.1 Add new error variants to DxError
    - Add `MissingDependency`, `BuilderValidation`, `InvalidUrl`, `ContentTypeMismatch`, `CircuitBreakerOpen` variants
    - Implement `with_source()` method for error chaining
    - _Requirements: 1.1, 1.2, 9.1, 9.2, 9.3, 9.4_

  - [x] 1.2 Convert MediaAssetBuilder to return Result
    - Change `build()` to return `Result<MediaAsset, DxError>`
    - Add `build_unchecked()` for test convenience (cfg(test) only)
    - Update all call sites to handle Result
    - _Requirements: 1.1_

  - [x] 1.3 Write property test for builder validation
    - **Property 1: Builder Validation Returns Errors for Missing Fields**
    - **Validates: Requirements 1.1**

  - [x] 1.4 Remove blanket lint suppressions from lib.rs
    - Remove `#![allow(dead_code)]`, `#![allow(unused_variables)]`, etc.
    - Fix or remove dead code
    - Add targeted `#[allow]` only where justified with comments
    - Enable `#![warn(missing_docs)]`
    - _Requirements: 2.1, 2.2, 2.4_

- [ ] 2. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 3. Dependency Management
  - [ ] 3.1 Create DependencyChecker module
    - Create `src/deps.rs` with `DependencyInfo` struct and `DEPENDENCIES` constant
    - Implement `check_dependency()` and `check_all_dependencies()` functions
    - Add `DependencyReport` struct
    - _Requirements: 3.2, 3.3, 3.4_

  - [ ] 3.2 Integrate dependency checks into tools
    - Add dependency validation to image tools (ImageMagick)
    - Add dependency validation to video tools (FFmpeg)
    - Add dependency validation to OCR tools (Tesseract)
    - Return `DxError::MissingDependency` when binary not found
    - _Requirements: 3.2, 3.4_

  - [ ] 3.3 Update README with dependency documentation
    - List all external dependencies with version requirements
    - Add installation instructions for macOS, Ubuntu, Windows
    - Document which tools require which dependencies
    - _Requirements: 3.1_

  - [ ] 3.4 Write unit tests for dependency checker
    - Test `check_dependency()` returns Ok when binary exists
    - Test `check_dependency()` returns MissingDependency when binary missing
    - Test `check_all_dependencies()` returns correct report
    - _Requirements: 3.2, 3.3_

- [ ] 4. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 5. Security Hardening
  - [ ] 5.1 Implement URL validation
    - Create `validate_url()` function in `src/http.rs`
    - Validate scheme is http/https only
    - Block private/local IP addresses (SSRF prevention)
    - Integrate into Downloader before making requests
    - _Requirements: 10.2_

  - [ ] 5.2 Write property test for URL validation
    - **Property 8: URL Validation Rejects Invalid URLs**
    - **Validates: Requirements 10.2**

  - [ ] 5.3 Implement content-type verification
    - Create `verify_content_type()` function
    - Map MediaType to expected content-type prefixes
    - Integrate into Downloader after receiving response
    - _Requirements: 10.4_

  - [ ] 5.4 Write property test for content-type verification
    - **Property 9: Content-Type Verification Rejects Mismatches**
    - **Validates: Requirements 10.4**

  - [ ] 5.5 Enhance filename sanitization
    - Ensure output contains only safe characters
    - Ensure output is not empty and not hidden (no leading dot)
    - Ensure output is max 255 characters
    - _Requirements: 10.1_

  - [ ] 5.6 Write property test for filename sanitization
    - **Property 5: Filename Sanitization Produces Safe Output**
    - **Validates: Requirements 5.3, 10.1**

- [ ] 6. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 7. Provider Resilience
  - [ ] 7.1 Implement CircuitBreaker
    - Create `src/engine/circuit_breaker.rs`
    - Implement `CircuitBreaker` struct with Closed/Open/HalfOpen states
    - Implement `allow_request()`, `record_success()`, `record_failure()` methods
    - Configure failure_threshold=3, reset_timeout=60s
    - _Requirements: 7.1_

  - [ ] 7.2 Write property test for circuit breaker
    - **Property 6: Circuit Breaker Opens After Threshold Failures**
    - **Validates: Requirements 7.1**

  - [ ] 7.3 Integrate CircuitBreaker into ProviderRegistry
    - Wrap each provider with a CircuitBreaker
    - Check circuit before making provider requests
    - Record success/failure after each request
    - Return `DxError::CircuitBreakerOpen` when circuit is open
    - _Requirements: 7.1_

  - [ ] 7.4 Implement health_check() method
    - Add `health_check()` to DxMedia facade
    - Test connectivity to each provider with timeout
    - Return `HealthReport` with per-provider status and latency
    - _Requirements: 7.2_

  - [ ] 7.5 Add per-provider timing to SearchResult
    - Add `provider_timings: HashMap<String, u64>` field to SearchResult
    - Record timing for each provider during search
    - _Requirements: 7.4_

  - [ ] 7.6 Write property test for timeout resilience
    - **Property 7: Timeout Does Not Block Other Providers**
    - **Validates: Requirements 7.3**

- [ ] 8. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 9. Complete Incomplete Implementations
  - [ ] 9.1 Fix GitHubProvider is_available()
    - Check for GITHUB_TOKEN environment variable
    - Return true only when token is configured
    - _Requirements: 6.1_

  - [ ] 9.2 Implement actual memory mapping in MappedBuffer
    - Add `memmap2` as optional dependency
    - Use memory mapping for files exceeding mmap_threshold
    - Fall back to regular read for smaller files
    - _Requirements: 6.2_

  - [ ] 9.3 Audit and fix non-functional providers
    - Review all providers for working is_available() implementations
    - Remove or mark as experimental any that don't work
    - Update README to reflect actual provider status
    - _Requirements: 6.3, 6.4_

- [ ] 10. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 11. Testing Infrastructure
  - [ ] 11.1 Add proptest dependency and setup
    - Add `proptest = "1.4"` to dev-dependencies
    - Create `tests/property_tests.rs` for property-based tests
    - Create arbitrary generators for MediaAsset, SearchQuery, etc.
    - _Requirements: 5.1, 5.2, 5.4_

  - [ ] 11.2 Write property test for MediaAsset serialization round-trip
    - **Property 3: MediaAsset Serialization Round-Trip**
    - **Validates: Requirements 5.1**

  - [ ] 11.3 Write property test for SearchQuery builder
    - **Property 4: SearchQuery Builder Produces Valid Queries**
    - **Validates: Requirements 5.2**

  - [ ] 11.4 Write property test for FromStr error messages
    - **Property 2: FromStr Error Messages Are Descriptive**
    - **Validates: Requirements 1.4**

  - [ ] 11.5 Fix existing smoke tests to have real assertions
    - Update image_tests.rs to assert on results
    - Update video_tests.rs to assert on results
    - Update audio_tests.rs to assert on results
    - Mark tests requiring external deps with #[ignore]
    - _Requirements: 4.1, 4.3_

  - [ ] 11.6 Add integration tests for provider response parsing
    - Create fixture files with recorded provider responses
    - Test that responses parse into valid MediaAsset structs
    - _Requirements: 4.4_

- [ ] 12. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 13. Final Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.
  - Run `cargo clippy -- -D warnings` and verify no warnings
  - Run `cargo fmt --check` and verify formatting
  - Run `cargo doc` and verify documentation builds

## Notes

- All tasks are required for production readiness
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- External dependency tests should be marked with `#[ignore]` to allow tests to pass without FFmpeg/ImageMagick/Tesseract installed
