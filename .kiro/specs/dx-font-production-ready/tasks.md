# Implementation Plan: dx-font Production Ready

## Overview

This implementation plan transforms dx-font from a prototype into a production-ready library. Tasks are ordered to build foundational components first (error handling, caching) before refactoring existing code to use them.

## Tasks

- [x] 1. Implement custom error types
  - [x] 1.1 Create `src/error.rs` with `FontError` enum
    - Define all error variants: Network, Provider, Parse, Download, Cache, RateLimit, Validation, AllProvidersFailed, Timeout, Verification
    - Implement `thiserror` derives for all variants
    - Ensure each variant includes relevant context (url, provider name, etc.)
    - _Requirements: 2.1, 2.2, 2.3, 2.4_
  - [x] 1.2 Write property test for error context completeness
    - **Property 1: Error Context Completeness**
    - **Validates: Requirements 2.3, 2.4**
  - [x] 1.3 Update `src/lib.rs` to export error types
    - Add `pub mod error;`
    - Export `FontError` and `FontResult` in public API
    - Remove `#![allow(dead_code)]` and `#![allow(unused_variables)]`
    - _Requirements: 1.1, 2.5_

- [x] 2. Implement cache manager
  - [x] 2.1 Create `src/cache.rs` with `CacheManager` struct
    - Implement `new()`, `get()`, `set()`, `invalidate()`, `clear()`, `is_valid()`
    - Use JSON serialization for cache entries
    - Store cache in user's cache directory via `dirs::cache_dir()`
    - Include timestamp and TTL in cache entries
    - _Requirements: 3.1, 3.2, 3.3, 3.6_
  - [x] 2.2 Write property test for cache serialization round-trip
    - **Property 2: Cache Serialization Round-Trip**
    - **Validates: Requirements 3.6**
  - [x] 2.3 Write property test for cache TTL enforcement
    - **Property 3: Cache TTL Enforcement**
    - **Validates: Requirements 3.3, 3.4, 3.5**
  - [x] 2.4 Add cache corruption handling
    - Detect invalid JSON in cache files
    - Invalidate corrupted entries and log warning
    - _Requirements: 3.7_

- [x] 3. Implement rate limiter
  - [x] 3.1 Create `src/rate_limit.rs` with `RateLimiter` struct
    - Implement token bucket algorithm
    - Support per-provider rate limits
    - Implement `acquire()`, `try_acquire()`, `record_rate_limit()`
    - Default to 10 requests/second with burst of 20
    - _Requirements: 4.1, 4.2, 4.3, 4.4_
  - [x] 3.2 Write property test for token bucket behavior
    - **Property 4: Rate Limiter Token Bucket Behavior**
    - **Validates: Requirements 4.1, 4.2, 4.3**
  - [x] 3.3 Implement exponential backoff for 429 responses
    - Track backoff state per provider
    - Implement `record_rate_limit()` to apply backoff
    - _Requirements: 4.5_

- [x] 4. Implement retry client
  - [x] 4.1 Create `src/http.rs` with `RetryClient` struct
    - Wrap `reqwest::Client` with retry logic
    - Integrate rate limiter
    - Implement `execute()` and `get()` methods
    - Default to 3 retries with 1 second base delay
    - _Requirements: 7.1, 7.3_
  - [x] 4.2 Write property test for retry policy correctness
    - **Property 5: Retry Policy Correctness**
    - **Validates: Requirements 7.1, 7.4, 7.5**
  - [x] 4.3 Write property test for exponential backoff growth
    - **Property 6: Exponential Backoff Growth**
    - **Validates: Requirements 7.2**
  - [x] 4.4 Implement retry decision logic
    - Retry on 5xx and 429
    - Do not retry on 4xx (except 429)
    - Include jitter in backoff calculation
    - _Requirements: 7.4, 7.5_
  - [x] 4.5 Add retry count to error reporting
    - Include attempt count in final error
    - _Requirements: 7.6_

- [x] 5. Checkpoint - Core infrastructure complete
  - Ensure all tests pass, ask the user if questions arise.

- [x] 6. Implement file verification
  - [x] 6.1 Create `src/verify.rs` with `FileVerifier` struct
    - Implement `verify()`, `verify_not_empty()`, `verify_magic_bytes()`, `verify_zip()`
    - Define magic byte constants for TTF, OTF, WOFF, WOFF2, ZIP
    - _Requirements: 12.1, 12.2, 12.3_
  - [x] 6.2 Write property test for file verification correctness
    - **Property 8: File Verification Correctness**
    - **Validates: Requirements 12.1, 12.2, 12.3**
  - [x] 6.3 Implement cleanup on verification failure
    - Delete partial/invalid files
    - Return descriptive error
    - _Requirements: 12.4_
  - [x] 6.4 Write property test for verification failure cleanup
    - **Property 11: Verification Failure Cleanup**
    - **Validates: Requirements 12.4**

- [ ] 7. Update configuration with validation
  - [ ] 7.1 Update `src/config.rs` with validation
    - Add new fields: rate_limit_per_second, rate_limit_burst, max_retries, retry_base_delay_ms
    - Implement `validate()` method
    - Implement `ConfigBuilder` for ergonomic construction
    - _Requirements: 11.1, 11.5_
  - [ ] 7.2 Write property test for config validation completeness
    - **Property 9: Config Validation Completeness**
    - **Validates: Requirements 11.1, 11.2, 11.4**
  - [ ] 7.3 Add specific validation rules
    - Reject timeout=0, rate_limit<=0, max_retries=0
    - Validate output_dir is writable
    - _Requirements: 11.2, 11.3, 11.4_
  - [ ] 7.4 Ensure Default produces valid config
    - _Requirements: 11.6_

- [ ] 8. Refactor provider trait and implementations
  - [ ] 8.1 Update `FontProviderTrait` to use `FontResult`
    - Change all methods to return `FontResult<T>` instead of `Result<T>`
    - Add `cache_key()` method
    - _Requirements: 2.5_
  - [ ] 8.2 Update `GoogleFontsProvider` to use new error types
    - Replace `anyhow` with `FontError`
    - Add proper error context
    - _Requirements: 2.3, 2.4_
  - [ ] 8.3 Update `FontsourceProvider` to use new error types
    - Replace `anyhow` with `FontError`
    - Add proper error context
    - _Requirements: 2.3, 2.4_
  - [ ] 8.4 Update remaining providers to use new error types
    - BunnyFonts, FontShare, FontLibrary, GitHub, FontSquirrel, Fonts1001
    - _Requirements: 2.3, 2.4_

- [ ] 9. Replace hardcoded font lists with real API integration
  - [ ] 9.1 Implement DaFont web scraping
    - Create HTML parser for DaFont search results
    - Implement pagination support
    - Extract font metadata from HTML
    - Return `FontError::Provider` on scraping failures (not empty results)
    - _Requirements: 5.1, 5.3, 5.4, 5.6_
  - [ ] 9.2 Write property test for scraping failure produces error
    - **Property 10: Scraping Failure Produces Error**
    - **Validates: Requirements 5.6**
  - [ ] 9.3 Implement FontSpace web scraping
    - Create HTML parser for FontSpace search results
    - Implement pagination support
    - Extract font metadata from HTML
    - _Requirements: 5.2, 5.3, 5.4_

- [ ] 10. Checkpoint - Provider refactoring complete
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 11. Update search engine with caching and error reporting
  - [ ] 11.1 Integrate cache manager into `FontSearch`
    - Check cache before querying providers
    - Store results in cache after successful fetch
    - _Requirements: 3.1, 3.4, 3.5_
  - [ ] 11.2 Update `SearchResults` with error reporting
    - Add `provider_errors` field
    - Add `from_cache` field
    - _Requirements: 10.1, 10.2_
  - [ ] 11.3 Write property test for provider error reporting
    - **Property 7: Provider Error Reporting**
    - **Validates: Requirements 10.1, 10.3, 10.4**
  - [ ] 11.4 Implement "all providers failed" error
    - Return `FontError::AllProvidersFailed` when no provider succeeds
    - Distinguish from "no results found"
    - _Requirements: 10.3, 10.4_
  - [ ] 11.5 Write property test for timeout vs connection error distinction
    - **Property 12: Timeout vs Connection Error Distinction**
    - **Validates: Requirements 10.5**

- [ ] 12. Update downloader with verification
  - [ ] 12.1 Integrate `FileVerifier` into `FontDownloader`
    - Verify all downloaded files
    - Clean up on verification failure
    - _Requirements: 12.1, 12.2, 12.3, 12.4_
  - [ ] 12.2 Add checksum verification support
    - Verify checksum when provided by source
    - _Requirements: 12.5_
  - [ ] 12.3 Update `DownloadResult` with verification status
    - Add `verified` field
    - Add `bytes_downloaded` and `duration` fields

- [ ] 13. Add logging and tracing
  - [ ] 13.1 Add tracing spans to async operations
    - Wrap provider searches in spans
    - Wrap downloads in spans
    - _Requirements: 8.5_
  - [ ] 13.2 Add INFO level logging for significant events
    - Log search start with provider and query
    - Log download start and completion
    - _Requirements: 8.3_
  - [ ] 13.3 Add WARN level logging for failures
    - Log provider failures with error details
    - Log cache misses and invalidations
    - _Requirements: 8.4_
  - [ ] 13.4 Ensure no sensitive data in logs
    - Don't log full response bodies at INFO or below
    - _Requirements: 8.6_

- [ ] 14. Add documentation
  - [ ] 14.1 Add rustdoc to all public types and functions
    - Document error conditions
    - Include usage examples
    - _Requirements: 9.1, 9.2, 9.3_
  - [ ] 14.2 Create `prelude` module
    - Export commonly used types
    - _Requirements: 9.6_
  - [ ] 14.3 Update README with working examples
    - Add quick-start code that compiles
    - Document CLI usage
    - _Requirements: 9.5_
  - [ ] 14.4 Ensure `cargo doc` passes without warnings
    - _Requirements: 9.4_

- [ ] 15. Final cleanup
  - [ ] 15.1 Remove all remaining `#![allow(...)]` at crate level
    - Fix or remove any remaining dead code
    - _Requirements: 1.1, 1.3_
  - [ ] 15.2 Run `cargo clippy` and fix all warnings
    - _Requirements: 1.2_
  - [ ] 15.3 Update CHANGELOG.md with changes
  - [ ] 15.4 Verify minimum 80% test coverage
    - _Requirements: 6.1_

- [ ] 16. Final checkpoint - All tests pass
  - Ensure all tests pass, ask the user if questions arise.

## Notes

- All tasks are required for comprehensive production readiness
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- Property-based testing uses `proptest` with minimum 100 iterations per test

