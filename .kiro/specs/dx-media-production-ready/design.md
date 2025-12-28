# Design Document: dx-media Production Ready

## Overview

This design document outlines the changes required to make dx-media production-ready for crates.io publication. The focus is on API stability, security hardening, resilience patterns, and release preparation. The existing architecture is sound; this spec addresses polish and hardening.

## Architecture

The dx-media crate follows a layered architecture:

```
┌─────────────────────────────────────────────────────────────┐
│                      Public API (lib.rs)                     │
│  DxMedia, SearchQuery, MediaAsset, DxError, Config          │
├─────────────────────────────────────────────────────────────┤
│                     Engine Layer                             │
│  SearchEngine, Downloader, Scraper, FileManager             │
├─────────────────────────────────────────────────────────────┤
│                   Resilience Layer                           │
│  CircuitBreaker, RateLimiter, HttpClient (retry logic)      │
├─────────────────────────────────────────────────────────────┤
│                    Provider Layer                            │
│  30+ providers implementing Provider trait                   │
├─────────────────────────────────────────────────────────────┤
│                     Tools Layer                              │
│  Image, Audio, Video, Document, Archive, Utility tools      │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. API Stability Enhancements

#### Non-Exhaustive Enums

Add `#[non_exhaustive]` to enums that may gain variants:

```rust
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Image,
    Video,
    Audio,
    // Future variants won't break downstream
}

#[non_exhaustive]
#[derive(Error, Debug)]
pub enum DxError {
    // Variants...
}
```

#### Public API Audit

Review and consolidate `lib.rs` exports:
- Remove internal types from public API
- Group related exports with documentation
- Add `#[doc(hidden)]` to implementation details that must be public

### 2. Error Handling Enhancements

#### Error Context Builder

```rust
impl DxError {
    /// Create a provider API error with full context
    pub fn provider_api(
        provider: impl Into<String>,
        message: impl Into<String>,
        status_code: u16,
        response_body: Option<String>,
    ) -> Self {
        Self::ProviderApi {
            provider: provider.into(),
            message: message.into(),
            status_code,
            response_body,
        }
    }
}
```

#### Error Chain Verification

Ensure all error variants with `#[source]` properly implement the chain:

```rust
#[derive(Error, Debug)]
pub enum DxError {
    #[error("HTTP request failed: {message}")]
    Http {
        message: String,
        status_code: Option<u16>,
        #[source]
        source: Option<reqwest::Error>,
    },
    // All variants with underlying errors have #[source]
}
```

### 3. Security Hardening

#### URL Validation (Already Implemented)

The `validate_url()` function in `http.rs` already provides SSRF protection:
- Blocks private IP ranges (10.x, 172.16-31.x, 192.168.x)
- Blocks localhost and loopback addresses
- Blocks non-HTTP(S) schemes
- Validates URL structure

#### Filename Sanitization (Already Implemented)

The `sanitize_filename()` function in `http.rs` already provides:
- Path traversal prevention (removes `../`, `..\\`)
- Special character replacement
- Length limiting (255 chars)
- Hidden file prevention (removes leading dots)

#### Response Size Limiting

Add maximum response size configuration:

```rust
pub struct HttpClient {
    // ...
    max_response_size: usize, // Default: 100MB
}

impl HttpClient {
    pub async fn get_with_limit(&self, url: &str) -> Result<Response> {
        let response = self.get(url).await?;
        
        if let Some(len) = response.content_length() {
            if len > self.max_response_size as u64 {
                return Err(DxError::http("Response too large"));
            }
        }
        
        Ok(response)
    }
}
```

### 4. Resilience Patterns

#### Circuit Breaker (Already Implemented)

The `CircuitBreaker` in `engine/circuit_breaker.rs` provides:
- Configurable failure threshold (default: 3)
- Configurable reset timeout (default: 60s)
- State transitions: Closed → Open → HalfOpen → Closed
- Thread-safe atomic operations

#### Rate Limiter Enhancement

Add per-provider rate limit tracking:

```rust
pub struct ProviderRateLimiter {
    limiters: HashMap<String, RateLimiter>,
}

impl ProviderRateLimiter {
    pub async fn acquire(&self, provider: &str) {
        if let Some(limiter) = self.limiters.get(provider) {
            limiter.acquire().await;
        }
    }
}
```

### 5. Configuration Validation

#### Config Validation

```rust
impl Config {
    pub fn validate(&self) -> Result<()> {
        // Validate timeout ranges
        if self.timeout_secs == 0 || self.timeout_secs > 3600 {
            return Err(DxError::config("timeout_secs must be between 1 and 3600"));
        }
        
        // Validate concurrent downloads
        if self.concurrent_downloads == 0 || self.concurrent_downloads > 100 {
            return Err(DxError::config("concurrent_downloads must be between 1 and 100"));
        }
        
        // Validate retry attempts
        if self.retry_attempts > 10 {
            return Err(DxError::config("retry_attempts must be at most 10"));
        }
        
        Ok(())
    }
}
```

### 6. Logging Strategy

#### Log Levels

| Level | Usage |
|-------|-------|
| ERROR | Unrecoverable errors, failed operations |
| WARN  | Circuit breaker state changes, rate limiting, retries |
| INFO  | (Not used in normal operation) |
| DEBUG | HTTP requests/responses, provider queries |
| TRACE | Detailed internal state, parsing |

#### Structured Logging

```rust
use tracing::{debug, warn, error, instrument};

#[instrument(skip(self), fields(provider = %self.name()))]
async fn search(&self, query: &SearchQuery) -> Result<SearchResult> {
    debug!(query = %query.query, count = query.count, "Starting search");
    
    let result = self.execute_search(query).await;
    
    match &result {
        Ok(r) => debug!(count = r.assets.len(), "Search completed"),
        Err(e) => error!(error = %e, "Search failed"),
    }
    
    result
}
```

## Data Models

### Enhanced DxError

```rust
#[non_exhaustive]
#[derive(Error, Debug)]
pub enum DxError {
    // Configuration
    #[error("Configuration error: {message}")]
    Config {
        message: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },

    // API/Network (enhanced with response body)
    #[error("Provider '{provider}' returned error: {message}")]
    ProviderApi {
        provider: String,
        message: String,
        status_code: u16,
        response_body: Option<String>,
    },

    // Rate limiting (enhanced with provider context)
    #[error("Rate limit exceeded for '{provider}'. Retry after {retry_after_secs}s")]
    RateLimited {
        provider: String,
        retry_after_secs: u64,
    },

    // Circuit breaker
    #[error("Provider '{provider}' temporarily disabled (circuit breaker open)")]
    CircuitBreakerOpen {
        provider: String,
    },

    // Security
    #[error("Invalid URL '{url}': {reason}")]
    InvalidUrl {
        url: String,
        reason: String,
    },

    #[error("Response too large: {size} bytes exceeds limit of {limit} bytes")]
    ResponseTooLarge {
        size: u64,
        limit: u64,
    },

    // ... other variants
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Error Context Completeness

*For any* error returned by a provider operation, the error SHALL contain the provider name and sufficient context (URL, status code, or operation description) to identify the failure source.

**Validates: Requirements 2.2, 2.4**

### Property 2: Error Source Chaining

*For any* DxError variant that wraps an underlying error, calling `source()` SHALL return the underlying error, enabling full error chain traversal.

**Validates: Requirements 2.3**

### Property 3: No Panics on Any Input

*For any* valid or invalid input to public functions, the function SHALL return a Result type without panicking.

**Validates: Requirements 2.5**

### Property 4: SSRF URL Validation

*For any* URL containing a private IP address (10.x.x.x, 172.16-31.x.x, 192.168.x.x), localhost, or non-HTTP(S) scheme, the `validate_url()` function SHALL return an error.

**Validates: Requirements 3.1**

### Property 5: Filename Sanitization Safety

*For any* input string containing path traversal sequences (`../`, `..\\`), the `sanitize_filename()` function SHALL return a string that does not contain these sequences.

**Validates: Requirements 3.2**

### Property 6: Circuit Breaker Opens After Threshold

*For any* sequence of N consecutive failures where N >= failure_threshold, the circuit breaker SHALL transition to the Open state.

**Validates: Requirements 4.2**

### Property 7: Circuit Breaker Blocks When Open

*For any* request made while the circuit breaker is in the Open state (and reset timeout has not elapsed), the request SHALL be rejected without making a network call.

**Validates: Requirements 4.3**

### Property 8: Rate Limiter Enforces Delays

*For any* sequence of requests to a rate-limited provider, the time between consecutive requests SHALL be at least the configured delay.

**Validates: Requirements 4.4**

### Property 9: Config Validation Rejects Invalid Ranges

*For any* configuration value outside the acceptable range (e.g., timeout_secs = 0, concurrent_downloads = 0), the Config::validate() function SHALL return an error.

**Validates: Requirements 5.1**

### Property 10: Invalid API Key Format Rejection

*For any* API key that does not match the expected format for a provider, the configuration SHALL return a descriptive error indicating the format issue.

**Validates: Requirements 5.3**

## Error Handling

### Error Categories

1. **Recoverable Errors** - Can be retried
   - `RateLimited` - Wait and retry
   - `Http` with 5xx status - Exponential backoff
   - `CircuitBreakerOpen` - Wait for reset timeout

2. **Non-Recoverable Errors** - Fail immediately
   - `InvalidUrl` - Security violation
   - `Config` - Configuration error
   - `MissingDependency` - External tool not installed

3. **Partial Success** - Continue with available data
   - One provider fails, others succeed
   - Some downloads fail, others complete

### Error Recovery Strategy

```rust
impl DxError {
    /// Check if this error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited { .. }
                | Self::Http { status_code: Some(500..=599), .. }
                | Self::CircuitBreakerOpen { .. }
        )
    }

    /// Get suggested retry delay in seconds
    pub fn retry_after(&self) -> Option<u64> {
        match self {
            Self::RateLimited { retry_after_secs, .. } => Some(*retry_after_secs),
            Self::CircuitBreakerOpen { .. } => Some(60), // Default circuit breaker timeout
            Self::Http { status_code: Some(500..=599), .. } => Some(5), // Exponential backoff start
            _ => None,
        }
    }
}
```

## Testing Strategy

### Unit Tests

- Test each error variant construction and display
- Test URL validation with various inputs
- Test filename sanitization edge cases
- Test circuit breaker state transitions
- Test rate limiter timing

### Property-Based Tests

Using `proptest` crate for property-based testing:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn sanitize_filename_removes_path_traversal(s in ".*") {
        let sanitized = sanitize_filename(&s);
        assert!(!sanitized.contains("../"));
        assert!(!sanitized.contains("..\\"));
    }

    #[test]
    fn validate_url_rejects_private_ips(
        a in 10u8..=10u8,
        b in 0u8..=255u8,
        c in 0u8..=255u8,
        d in 0u8..=255u8,
    ) {
        let url = format!("http://{}.{}.{}.{}/path", a, b, c, d);
        assert!(validate_url(&url).is_err());
    }

    #[test]
    fn circuit_breaker_opens_after_threshold(failures in 3usize..=10usize) {
        let cb = CircuitBreaker::new(3, Duration::from_secs(60));
        for _ in 0..failures {
            cb.record_failure();
        }
        assert_eq!(cb.state(), CircuitState::Open);
    }
}
```

### Integration Tests

- Test provider search with mocked HTTP responses
- Test download flow with temporary files
- Test configuration loading from various sources

### Test Configuration

- Minimum 100 iterations per property test
- Each property test tagged with design document reference
- Tag format: **Feature: dx-media-production-ready, Property N: [property_text]**

