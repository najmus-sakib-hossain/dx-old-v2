# Implementation Plan: dx-media Production Ready

## Overview

This implementation plan formalizes the production readiness of dx-media through comprehensive property-based testing. The crate already has solid foundations (circuit breaker, rate limiting, SSRF prevention, etc.), so the focus is on verifying correctness through property tests and ensuring all edge cases are covered.

## Tasks

- [x] 1. Verify existing implementation and test baseline
  - Run `cargo test -p dx-media` to verify all existing tests pass
  - Run `cargo clippy -p dx-media` to verify zero warnings
  - Review existing property tests in `tests/property_tests.rs`
  - _Requirements: 1.1, 1.4, 3.1, 5.1, 8.1, 9.1_

- [x] 2. Enhance property tests for builder validation
  - [x] 2.1 Verify Property 1 tests exist for MediaAssetBuilder
    - Confirm tests for all required fields (id, provider, media_type, title, download_url, source_url)
    - Ensure tests verify correct error field name is returned
    - _Requirements: 1.1_
  - [x] 2.2 Write property test for SearchQuery validation
    - **Property 4: SearchQuery Builder Produces Valid Queries**
    - Test that valid query combinations build successfully
    - **Validates: Requirements 6.4**

- [x] 3. Enhance property tests for serialization round-trip
  - [x] 3.1 Verify Property 3 tests exist for MediaAsset
    - Confirm round-trip test generates random assets with all field combinations
    - _Requirements: 5.1_
  - [x] 3.2 Write property test for SearchResult round-trip
    - **Property 3b: SearchResult Serialization Round-Trip**
    - Generate random SearchResults, serialize to JSON, deserialize, compare
    - **Validates: Requirements 5.2**

- [x] 4. Checkpoint - Verify serialization tests pass
  - Run `cargo test -p dx-media property` to run property tests
  - Ensure all tests pass, ask the user if questions arise

- [x] 5. Enhance property tests for security validation
  - [x] 5.1 Verify Property 5 tests exist for filename sanitization
    - Confirm tests for path traversal, special characters, empty input, length limits
    - _Requirements: 9.1, 9.2, 9.3, 9.4_
  - [x] 5.2 Verify Property 8 tests exist for URL validation
    - Confirm tests for private IPs, localhost, invalid schemes
    - _Requirements: 8.1, 8.2, 8.3_
  - [x] 5.3 Verify Property 9 tests exist for content-type verification
    - Confirm tests for matching and mismatched content types
    - _Requirements: 8.4_

- [x] 6. Enhance property tests for circuit breaker
  - [x] 6.1 Verify Property 6 tests exist for circuit breaker opening
    - Confirm tests for threshold failures causing Open state
    - _Requirements: 3.1, 7.2_
  - [x] 6.2 Verify Property 7 tests exist for half-open behavior
    - Confirm tests for timeout transition, success closes, failure reopens
    - _Requirements: 3.3, 3.4, 3.5, 7.4_

- [x] 7. Checkpoint - Verify resilience tests pass
  - Run `cargo test -p dx-media circuit` to run circuit breaker tests
  - Ensure all tests pass, ask the user if questions arise

- [x] 8. Add property tests for error handling
  - [x] 8.1 Write property test for error retryability
    - **Property 12: Error Retryability Classification**
    - Generate RateLimited errors → is_retryable() returns true
    - Generate Http errors with 5xx status → is_retryable() returns true
    - Generate other errors → is_retryable() returns false
    - **Validates: Requirements 2.5**
  - [x] 8.2 Write property test for FromStr error handling
    - **Property 2: FromStr Error Messages Are Descriptive**
    - Generate invalid strings for MediaType::from_str() → returns Err
    - Generate invalid strings for SearchMode::from_str() → returns Err
    - **Validates: Requirements 1.4**

- [x] 9. Add property tests for rate limiting
  - [x] 9.1 Write property test for rate limit delay calculation
    - **Property 10: Rate Limiter Enforces Delay**
    - Generate random RateLimitConfig → verify delay_ms = (period_secs * 1000) / requests
    - **Validates: Requirements 4.3**

- [x] 10. Add property tests for search result tracking
  - [x] 10.1 Write property test for SearchResult provider tracking
    - **Property 11: SearchResult Tracks Provider Status**
    - Verify SearchResult has providers_searched, provider_errors, assets fields
    - Verify merge() correctly combines results
    - **Validates: Requirements 12.4**

- [x] 11. Checkpoint - Run full property test suite
  - Run `cargo test -p dx-media --test property_tests` with all property tests
  - Ensure minimum 100 iterations per test
  - Ensure all tests pass, ask the user if questions arise

- [x] 12. Add benchmark suite for performance documentation
  - [x] 12.1 Create benchmark file structure
    - Create `benches/search_bench.rs` using criterion
    - Add criterion dev-dependency to Cargo.toml
    - _Requirements: 10.1, 10.2_
  - [x] 12.2 Write benchmark for single-provider search
    - Benchmark search latency for a single provider
    - **Validates: Requirements 10.1**
  - [x] 12.3 Write benchmark for filename sanitization
    - Benchmark sanitize_filename() throughput
    - **Validates: Requirements 10.3**

- [x] 13. Final verification checkpoint
  - Run `cargo test -p dx-media` - all tests must pass
  - Run `cargo clippy -p dx-media` - zero warnings
  - Run `cargo doc -p dx-media --no-deps` - no warnings
  - Run `cargo bench -p dx-media` - benchmarks complete
  - _Requirements: All_

## Notes

- All tasks are required for comprehensive production readiness
- Many property tests already exist in `tests/property_tests.rs` - verify before adding duplicates
- The crate already has 400+ tests - focus on property tests for correctness guarantees
- Benchmarks require criterion crate which may need to be added as dev-dependency
- Each property test should run minimum 100 iterations via `ProptestConfig::with_cases(100)`
