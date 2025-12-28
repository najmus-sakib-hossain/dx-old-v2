# Design Document: dx-media Production Ready

## Overview

This design document specifies the enhancements needed to make dx-media fully production-ready. Building on the existing architecture (30+ providers, 60+ tools, comprehensive test suite), this design focuses on API stability, error handling consistency, resilience patterns, security hardening, and observability.

The dx-media crate already has solid foundations:
- Circuit breaker pattern implemented in `engine/circuit_breaker.rs`
- Rate limiting in `http.rs`
- URL validation and SSRF prevention
- Filename sanitization
- Builder pattern for `MediaAsset`

This design formalizes and extends these patterns to ensure production-grade reliability.

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         DxMedia Facade                          │
│  (Public API - search, download, scrape)                        │
└─────────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
┌───────────────┐    ┌───────────────┐    ┌───────────────┐
│ SearchEngine  │    │  Downloader   │    │   Scraper     │
│               │    │               │    │               │
│ - Query valid │    │ - URL valid   │    │ - URL valid   │
│ - Parallel    │    │ - Content-type│    │ - Depth limit │
│ - Aggregation │    │ - Sanitize    │    │ - Rate limit  │
└───────────────┘    └───────────────┘    └───────────────┘
        │                     │                     │
        └─────────────────────┼─────────────────────┘
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      ProviderRegistry                           │
│  - Provider lookup                                              │
│  - Circuit breaker per provider                                 │
│  - Health monitoring                                            │
└─────────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
┌───────────────┐    ┌───────────────┐    ┌───────────────┐
│   Provider    │    │   Provider    │    │   Provider    │
│  (Openverse)  │    │    (NASA)     │    │   (Pixabay)   │
│               │    │               │    │               │
│ CircuitBreaker│    │ CircuitBreaker│    │ CircuitBreaker│
│ RateLimiter   │    │ RateLimiter   │    │ RateLimiter   │
└───────────────┘    └───────────────┘    └───────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                        HttpClient                               │
│  - Connection pooling (10 per host)                             │
│  - Retry with exponential backoff                               │
│  - Rate limiting                                                │
│  - SSRF prevention                                              │
│  - Content-type verification                                    │
└─────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. MediaAssetBuilder (Existing - Validation Enhancement)

The builder pattern is already implemented. The design ensures consistent validation:

```rust
impl MediaAssetBuilder {
    /// Build the media asset with validation.
    ///
    /// Required fields: id, provider, media_type, title, download_url, source_url
    ///
    /// # Errors
    /// Returns `DxError::BuilderValidation { field }` for the first missing required field.
    pub fn build(self) -> Result<MediaAsset, DxError> {
        Ok(MediaAsset {
            id: self.id.ok_or(DxError::builder_validation("id"))?,
            provider: self.provider.ok_or(DxError::builder_validation("provider"))?,
            media_type: self.media_type.ok_or(DxError::builder_validation("media_type"))?,
            title: self.title.ok_or(DxError::builder_validation("title"))?,
            download_url: self.download_url.ok_or(DxError::builder_validation("download_url"))?,
            source_url: self.source_url.ok_or(DxError::builder_validation("source_url"))?,
            // ... optional fields
        })
    }
}
```

### 2. CircuitBreaker (Existing - Already Production Ready)

The circuit breaker is fully implemented with:
- Configurable failure threshold
- Configurable reset timeout
- Three states: Closed, Open, HalfOpen
- Thread-safe atomic operations

```rust
pub struct CircuitBreaker {
    failure_count: AtomicU32,
    last_failure: AtomicU64,
    state: RwLock<CircuitState>,
    failure_threshold: u32,
    reset_timeout_secs: u64,
}
```

### 3. HttpClient (Existing - Security Hardened)

The HTTP client already includes:
- SSRF prevention via `validate_url()`
- Content-type verification via `verify_content_type()`
- Filename sanitization via `sanitize_filename()`
- Rate limiting via `RateLimiter`
- Retry with exponential backoff

### 4. DxError (Existing - Comprehensive)

The error type hierarchy is well-designed:
- `BuilderValidation` - Missing required fields
- `ProviderApi` - Provider-specific errors
- `Http` - Network errors
- `RateLimited` - Rate limit exceeded
- `MissingDependency` - External tool not found
- `InvalidUrl` - SSRF prevention
- `ContentTypeMismatch` - Security validation
- `CircuitBreakerOpen` - Resilience

### 5. SearchResult (Enhancement - Provider Status)

The `SearchResult` already tracks:
- `providers_searched: Vec<String>`
- `provider_errors: Vec<(String, String)>`
- `provider_timings: HashMap<String, u64>`

This provides full visibility into partial results.

## Data Models

### MediaAsset (Existing)

```rust
pub struct MediaAsset {
    pub id: String,           // Required
    pub provider: String,     // Required
    pub media_type: MediaType,// Required
    pub title: String,        // Required
    pub download_url: String, // Required
    pub source_url: String,   // Required
    pub preview_url: Option<String>,
    pub author: Option<String>,
    pub author_url: Option<String>,
    pub license: License,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub file_size: Option<u64>,
    pub mime_type: Option<String>,
    pub tags: Vec<String>,
    pub indexed_at: DateTime<Utc>,
}
```

### SearchQuery (Existing)

```rust
pub struct SearchQuery {
    pub query: String,
    pub media_type: Option<MediaType>,
    pub count: usize,
    pub page: usize,
    pub providers: Vec<String>,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub orientation: Option<Orientation>,
    pub color: Option<String>,
    pub mode: SearchMode,
}
```

### RateLimitConfig (Existing)

```rust
pub struct RateLimitConfig {
    pub requests: u32,
    pub period_secs: u64,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Builder Validation Returns Errors for Missing Fields

*For any* `MediaAssetBuilder` with one or more required fields unset, calling `build()` SHALL return `Err(DxError::BuilderValidation)` with the name of the first missing field.

**Validates: Requirements 1.1**

### Property 2: FromStr Error Messages Are Descriptive

*For any* invalid string input to `MediaType::from_str()` or `SearchMode::from_str()`, the returned error SHALL indicate the input was invalid.

**Validates: Requirements 1.4**

### Property 3: MediaAsset Serialization Round-Trip

*For any* valid `MediaAsset`, serializing to JSON and deserializing back SHALL produce an equivalent `MediaAsset` (all fields equal).

**Validates: Requirements 5.1**

### Property 4: SearchQuery Builder Produces Valid Queries

*For any* valid combination of query string, media type, count, and providers, the `SearchQueryBuilder` SHALL produce a `SearchQuery` that can be executed without validation errors.

**Validates: Requirements 6.4**

### Property 5: Filename Sanitization Produces Safe Output

*For any* input string, the sanitized filename SHALL:
- Contain only alphanumeric characters, underscores, hyphens, and periods
- Not start with a period (hidden file)
- Not be empty
- Be at most 255 characters

**Validates: Requirements 9.1, 9.2, 9.3, 9.4**

### Property 6: Circuit Breaker Opens After Threshold Failures

*For any* sequence of N consecutive failures where N >= failure_threshold, the circuit breaker SHALL transition to Open state and reject subsequent requests until the reset timeout passes.

**Validates: Requirements 3.1, 3.2, 7.2**

### Property 7: Circuit Breaker Half-Open Behavior

*For any* circuit breaker in Open state, after the reset timeout passes:
- The next `allow_request()` call SHALL return true and transition to HalfOpen
- A success in HalfOpen SHALL close the circuit
- A failure in HalfOpen SHALL reopen the circuit

**Validates: Requirements 3.3, 3.4, 3.5, 7.4**

### Property 8: URL Validation Rejects Invalid URLs

*For any* string that is not a valid HTTP/HTTPS URL or points to a private/local address, `validate_url()` SHALL return `Err(DxError::InvalidUrl)`.

**Validates: Requirements 8.1, 8.2, 8.3**

### Property 9: Content-Type Verification Rejects Mismatches

*For any* content-type string that does not match the expected `MediaType`, `verify_content_type()` SHALL return `Err(DxError::ContentTypeMismatch)`.

**Validates: Requirements 8.4**

### Property 10: Rate Limiter Enforces Delay

*For any* `RateLimitConfig` with requests > 0 and period_secs > 0, the calculated delay_ms SHALL be `(period_secs * 1000) / requests`.

**Validates: Requirements 4.1, 4.3**

### Property 11: SearchResult Tracks Provider Status

*For any* multi-provider search, the `SearchResult` SHALL contain:
- All providers that were queried in `providers_searched`
- All provider failures in `provider_errors`
- Results from successful providers in `assets`

**Validates: Requirements 12.1, 12.4**

### Property 12: Error Retryability Classification

*For any* `DxError::RateLimited` or `DxError::Http` with status code 500-599, `is_retryable()` SHALL return true.

**Validates: Requirements 2.5**

## Error Handling

### Error Wrapping Strategy

All errors are wrapped in the appropriate `DxError` variant:

| Source | DxError Variant | Fields |
|--------|-----------------|--------|
| Provider API error | `ProviderApi` | provider, message, status_code |
| Network failure | `Http` | message, status_code, source |
| Rate limit (429) | `RateLimited` | provider, retry_after_secs |
| Missing dependency | `MissingDependency` | name, hint |
| Invalid URL | `InvalidUrl` | url, reason |
| Content mismatch | `ContentTypeMismatch` | expected, actual |
| Circuit open | `CircuitBreakerOpen` | provider |
| Builder missing field | `BuilderValidation` | field |

### Retryable Errors

```rust
impl DxError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited { .. }
                | Self::Http { status_code: Some(500..=599), .. }
        )
    }
}
```

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:
- Builder with all fields succeeds
- Builder with each missing field fails with correct error
- URL validation accepts valid public URLs
- URL validation rejects localhost, private IPs, non-HTTP schemes
- Content-type verification accepts matching types
- Filename sanitization handles path traversal, special chars, empty input

### Property-Based Tests

Property-based tests verify universal properties using `proptest`:

1. **Builder Validation** (100 iterations)
   - Generate random valid builders → build succeeds
   - Generate builders missing each field → correct error

2. **Serialization Round-Trip** (50 iterations)
   - Generate random MediaAsset → serialize → deserialize → equal

3. **Filename Sanitization** (200 iterations)
   - Generate arbitrary strings → sanitize → verify safety properties

4. **URL Validation** (100 iterations)
   - Generate valid public URLs → accepted
   - Generate private IPs, localhost → rejected

5. **Circuit Breaker** (50 iterations)
   - Generate failure sequences → verify state transitions

6. **Content-Type Verification** (100 iterations)
   - Generate matching types → accepted
   - Generate mismatched types → rejected

### Test Configuration

- Minimum 100 iterations per property test (configurable via `ProptestConfig`)
- Each test tagged with: `Feature: dx-media-production-ready, Property N: {description}`
- Tests reference design document properties via `**Validates: Requirements X.Y**`

### Existing Test Coverage

The crate already has comprehensive tests:
- `tests/property_tests.rs` - Property-based tests for core types
- `tests/provider_parsing_tests.rs` - Provider response parsing
- `tests/image_tests.rs`, `video_tests.rs`, etc. - Tool tests
- Unit tests in each module

## Notes

### What's Already Production Ready

1. **Circuit Breaker** - Fully implemented with configurable threshold and timeout
2. **Rate Limiting** - Token bucket implementation with per-provider config
3. **SSRF Prevention** - URL validation blocks private IPs and non-HTTP schemes
4. **Content-Type Verification** - Prevents content-type confusion attacks
5. **Filename Sanitization** - Removes path traversal and special characters
6. **Error Hierarchy** - Comprehensive typed errors with `is_retryable()`
7. **Builder Pattern** - Validates required fields with descriptive errors
8. **Serialization** - Serde derive for JSON round-trip

### Enhancements in This Spec

1. **Property Tests** - Formalize correctness properties with proptest
2. **Documentation** - Ensure all public APIs have doc comments
3. **Benchmark Suite** - Add criterion benchmarks for performance tracking
4. **Logging** - Ensure structured logging at appropriate levels
