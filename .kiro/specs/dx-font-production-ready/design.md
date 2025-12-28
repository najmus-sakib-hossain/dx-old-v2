# Design Document: dx-font Production Ready

## Overview

This design transforms `dx-font` from a prototype into a production-ready font search and download library. The architecture emphasizes reliability, testability, and maintainability while preserving the existing clean provider abstraction.

The design introduces several new components:
- A custom error type hierarchy for precise error handling
- A caching layer for API response persistence
- A rate limiting system to prevent API abuse
- Retry logic with exponential backoff for resilience
- Comprehensive logging via tracing

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Public API                                │
│  FontSearch::search() / FontDownloader::download()              │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                     ProviderRegistry                             │
│  - Manages provider instances                                    │
│  - Aggregates results from multiple providers                    │
│  - Collects provider errors for reporting                        │
└─────────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│  GoogleFonts    │ │   Fontsource    │ │    DaFont       │
│   Provider      │ │    Provider     │ │   Provider      │
└─────────────────┘ └─────────────────┘ └─────────────────┘
          │                   │                   │
          └───────────────────┼───────────────────┘
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      HttpClient Layer                            │
│  - Rate limiting (token bucket)                                  │
│  - Retry with exponential backoff                                │
│  - Request/response logging                                      │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      CacheManager                                │
│  - Check cache before network request                            │
│  - Store responses with TTL                                      │
│  - Handle cache invalidation                                     │
└─────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Error Types Module (`src/error.rs`)

```rust
use thiserror::Error;

/// Main error type for dx-font operations
#[derive(Error, Debug)]
pub enum FontError {
    #[error("Network error for {url}: {source}")]
    Network {
        url: String,
        #[source]
        source: reqwest::Error,
    },

    #[error("Provider '{provider}' failed: {message}")]
    Provider {
        provider: String,
        message: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },

    #[error("Failed to parse response from '{provider}': {message}")]
    Parse {
        provider: String,
        message: String,
    },

    #[error("Download failed for '{font_id}': {message}")]
    Download {
        font_id: String,
        message: String,
    },

    #[error("Cache error: {message}")]
    Cache {
        message: String,
        #[source]
        source: Option<std::io::Error>,
    },

    #[error("Rate limit exceeded for '{provider}', retry after {retry_after_secs}s")]
    RateLimit {
        provider: String,
        retry_after_secs: u64,
    },

    #[error("Validation error: {message}")]
    Validation {
        message: String,
    },

    #[error("All providers failed")]
    AllProvidersFailed {
        errors: Vec<(String, FontError)>,
    },

    #[error("Request timed out after {timeout_secs}s")]
    Timeout {
        timeout_secs: u64,
    },

    #[error("File verification failed: {message}")]
    Verification {
        message: String,
    },
}

pub type FontResult<T> = Result<T, FontError>;
```

### Cache Manager (`src/cache.rs`)

```rust
pub struct CacheManager {
    cache_dir: PathBuf,
    ttl: Duration,
}

impl CacheManager {
    pub fn new(cache_dir: PathBuf, ttl: Duration) -> FontResult<Self>;
    
    /// Get cached data if valid, None if stale or missing
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> FontResult<Option<T>>;
    
    /// Store data in cache with current timestamp
    pub async fn set<T: Serialize>(&self, key: &str, data: &T) -> FontResult<()>;
    
    /// Invalidate a specific cache entry
    pub async fn invalidate(&self, key: &str) -> FontResult<()>;
    
    /// Clear all cached data
    pub async fn clear(&self) -> FontResult<()>;
    
    /// Check if cache entry exists and is valid
    pub fn is_valid(&self, key: &str) -> bool;
}

#[derive(Serialize, Deserialize)]
struct CacheEntry<T> {
    data: T,
    cached_at: SystemTime,
    ttl_secs: u64,
}
```

### Rate Limiter (`src/rate_limit.rs`)

```rust
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct RateLimiter {
    buckets: Arc<Mutex<HashMap<String, TokenBucket>>>,
    default_rate: f64,  // requests per second
    default_burst: u32, // max burst size
}

struct TokenBucket {
    tokens: f64,
    last_update: Instant,
    rate: f64,
    burst: u32,
}

impl RateLimiter {
    pub fn new(default_rate: f64, default_burst: u32) -> Self;
    
    /// Acquire a token, waiting if necessary
    pub async fn acquire(&self, provider: &str) -> FontResult<()>;
    
    /// Try to acquire without waiting, returns false if would block
    pub fn try_acquire(&self, provider: &str) -> bool;
    
    /// Record a rate limit response (429) and apply backoff
    pub async fn record_rate_limit(&self, provider: &str, retry_after: Option<u64>);
    
    /// Set custom rate for a specific provider
    pub fn set_provider_rate(&self, provider: &str, rate: f64, burst: u32);
}
```

### Retry Client (`src/http.rs`)

```rust
pub struct RetryClient {
    inner: reqwest::Client,
    rate_limiter: Arc<RateLimiter>,
    max_retries: u32,
    base_delay: Duration,
}

impl RetryClient {
    pub fn new(
        client: reqwest::Client,
        rate_limiter: Arc<RateLimiter>,
        max_retries: u32,
    ) -> Self;
    
    /// Execute request with rate limiting and retry logic
    pub async fn execute(
        &self,
        request: reqwest::Request,
        provider: &str,
    ) -> FontResult<reqwest::Response>;
    
    /// GET request with automatic retry
    pub async fn get(&self, url: &str, provider: &str) -> FontResult<reqwest::Response>;
}

fn should_retry(status: StatusCode, attempt: u32, max_retries: u32) -> bool {
    if attempt >= max_retries {
        return false;
    }
    matches!(
        status,
        StatusCode::TOO_MANY_REQUESTS
            | StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT
    )
}

fn calculate_backoff(attempt: u32, base_delay: Duration) -> Duration {
    let exponential = base_delay * 2u32.pow(attempt);
    let jitter = rand::thread_rng().gen_range(0..=100);
    exponential + Duration::from_millis(jitter)
}
```

### Updated Provider Trait

```rust
#[async_trait]
pub trait FontProviderTrait: Send + Sync {
    fn name(&self) -> &str;
    fn base_url(&self) -> &str;
    
    /// Search with proper error handling
    async fn search(&self, query: &SearchQuery) -> FontResult<Vec<Font>>;
    
    /// List all with proper error handling
    async fn list_all(&self) -> FontResult<Vec<Font>>;
    
    /// Get font family details
    async fn get_font_family(&self, font_id: &str) -> FontResult<FontFamily>;
    
    /// Get download URL
    async fn get_download_url(&self, font_id: &str) -> FontResult<String>;
    
    /// Health check
    async fn health_check(&self) -> FontResult<bool>;
    
    /// Cache key for this provider's font list
    fn cache_key(&self) -> String {
        format!("provider_{}_fonts", self.name().to_lowercase().replace(' ', "_"))
    }
}
```

### Updated Search Results

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub fonts: Vec<Font>,
    pub total: usize,
    pub query: String,
    pub providers_searched: Vec<String>,
    /// Providers that failed and their error messages
    pub provider_errors: Vec<ProviderError>,
    /// Whether results came from cache
    pub from_cache: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderError {
    pub provider: String,
    pub error_type: ProviderErrorType,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProviderErrorType {
    Network,
    Timeout,
    RateLimit,
    Parse,
    NotAvailable,
}
```

### Configuration with Validation

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub output_dir: PathBuf,
    pub preferred_formats: Vec<String>,
    pub max_concurrent_downloads: usize,
    pub timeout_seconds: u64,
    pub user_agent: String,
    pub cache_dir: PathBuf,
    pub cache_ttl_seconds: u64,
    pub rate_limit_per_second: f64,
    pub rate_limit_burst: u32,
    pub max_retries: u32,
    pub retry_base_delay_ms: u64,
}

impl Config {
    pub fn validate(&self) -> FontResult<()> {
        if self.timeout_seconds == 0 {
            return Err(FontError::Validation {
                message: "timeout_seconds must be greater than 0".into(),
            });
        }
        if self.rate_limit_per_second <= 0.0 {
            return Err(FontError::Validation {
                message: "rate_limit_per_second must be positive".into(),
            });
        }
        if self.max_retries == 0 {
            return Err(FontError::Validation {
                message: "max_retries must be at least 1".into(),
            });
        }
        // Validate output_dir is writable (create if needed)
        // Validate cache_dir is writable (create if needed)
        Ok(())
    }
    
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }
}
```

### Download Verification (`src/verify.rs`)

```rust
pub struct FileVerifier;

impl FileVerifier {
    /// Verify a downloaded file is valid
    pub fn verify(path: &Path, expected_format: &str) -> FontResult<()> {
        Self::verify_not_empty(path)?;
        Self::verify_magic_bytes(path, expected_format)?;
        Ok(())
    }
    
    fn verify_not_empty(path: &Path) -> FontResult<()>;
    
    fn verify_magic_bytes(path: &Path, format: &str) -> FontResult<()> {
        let magic = std::fs::read(path)?.get(0..4);
        match format {
            "zip" => verify_zip_magic(magic),
            "ttf" | "otf" => verify_font_magic(magic),
            "woff" => verify_woff_magic(magic),
            "woff2" => verify_woff2_magic(magic),
            _ => Ok(()), // Unknown format, skip verification
        }
    }
    
    pub fn verify_zip(path: &Path) -> FontResult<()> {
        // Try to open as zip and list entries
        let file = std::fs::File::open(path)?;
        let archive = zip::ZipArchive::new(file)
            .map_err(|e| FontError::Verification {
                message: format!("Invalid zip archive: {}", e),
            })?;
        if archive.is_empty() {
            return Err(FontError::Verification {
                message: "Zip archive is empty".into(),
            });
        }
        Ok(())
    }
}

// Magic bytes for font formats
const ZIP_MAGIC: &[u8] = &[0x50, 0x4B, 0x03, 0x04];
const TTF_MAGIC: &[u8] = &[0x00, 0x01, 0x00, 0x00];
const OTF_MAGIC: &[u8] = &[0x4F, 0x54, 0x54, 0x4F]; // "OTTO"
const WOFF_MAGIC: &[u8] = &[0x77, 0x4F, 0x46, 0x46]; // "wOFF"
const WOFF2_MAGIC: &[u8] = &[0x77, 0x4F, 0x46, 0x32]; // "wOF2"
```

## Data Models

The existing data models remain largely unchanged, with these additions:

```rust
/// Extended font metadata for better search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontMetadata {
    pub font: Font,
    pub fetched_at: SystemTime,
    pub source_url: String,
}

/// Download result with verification status
#[derive(Debug)]
pub struct DownloadResult {
    pub font_id: String,
    pub provider: FontProvider,
    pub files: Vec<PathBuf>,
    pub verified: bool,
    pub bytes_downloaded: u64,
    pub duration: Duration,
}
```



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Error Context Completeness

*For any* `FontError` returned by the library, the error SHALL contain sufficient context to identify the source of the problem. Specifically:
- Provider errors contain the provider name
- Network errors contain the URL
- Parse errors contain the provider name and a description of what failed to parse

**Validates: Requirements 2.3, 2.4**

### Property 2: Cache Serialization Round-Trip

*For any* valid `Vec<Font>` data, serializing to the cache and deserializing back SHALL produce an equivalent data structure. This ensures cache integrity.

**Validates: Requirements 3.6**

### Property 3: Cache TTL Enforcement

*For any* cache entry with TTL `t` seconds, the entry SHALL be considered valid for requests made before `t` seconds have elapsed, and invalid for requests made after `t` seconds have elapsed.

**Validates: Requirements 3.3, 3.4, 3.5**

### Property 4: Rate Limiter Token Bucket Behavior

*For any* rate limiter configured with rate `r` requests/second and burst `b`:
- Immediately after creation, up to `b` requests can be made without waiting
- After exhausting burst capacity, requests are limited to `r` per second
- Tokens replenish at rate `r` per second up to maximum `b`

**Validates: Requirements 4.1, 4.2, 4.3**

### Property 5: Retry Policy Correctness

*For any* HTTP response status code:
- 5xx errors trigger retry (up to max_retries)
- 429 (Too Many Requests) triggers retry with backoff
- 4xx errors (except 429) do NOT trigger retry
- 2xx/3xx responses do NOT trigger retry

**Validates: Requirements 7.1, 7.4, 7.5**

### Property 6: Exponential Backoff Growth

*For any* sequence of retries, the delay between retry `n` and retry `n+1` SHALL be greater than or equal to the delay between retry `n-1` and retry `n` (exponential growth), with some jitter variance allowed.

**Validates: Requirements 7.2**

### Property 7: Provider Error Reporting

*For any* search operation where at least one provider fails:
- If some providers succeed, results are returned with `provider_errors` populated
- If ALL providers fail, an `AllProvidersFailed` error is returned (not empty results)
- The distinction between "no results" (empty fonts, no errors) and "search failed" (error or provider_errors) is clear

**Validates: Requirements 10.1, 10.3, 10.4**

### Property 8: File Verification Correctness

*For any* downloaded file:
- Empty files (0 bytes) are rejected
- Files with incorrect magic bytes for their declared format are rejected
- Invalid zip archives are rejected
- Valid files pass verification

**Validates: Requirements 12.1, 12.2, 12.3**

### Property 9: Config Validation Completeness

*For any* `Config` instance, calling `validate()` SHALL:
- Return `Ok(())` if and only if all fields have valid values
- Return `Err(FontError::Validation)` if any field is invalid
- Specifically reject: timeout=0, rate_limit<=0, max_retries=0

**Validates: Requirements 11.1, 11.2, 11.4**

### Property 10: Scraping Failure Produces Error

*For any* provider that uses web scraping, when the scraping fails (network error, parse error, unexpected HTML structure), the provider SHALL return a `FontError` rather than an empty `Vec<Font>`.

**Validates: Requirements 5.6**

### Property 11: Verification Failure Cleanup

*For any* download where file verification fails, the partially downloaded file SHALL be deleted from disk, and an error SHALL be returned.

**Validates: Requirements 12.4**

### Property 12: Timeout vs Connection Error Distinction

*For any* network failure, the error type SHALL distinguish between:
- Timeout errors (request took too long)
- Connection errors (could not establish connection)
- HTTP errors (connection succeeded but server returned error)

**Validates: Requirements 10.5**

## Error Handling

### Error Hierarchy

```
FontError
├── Network { url, source }           - HTTP/connection failures
├── Provider { provider, message }    - Provider-specific failures
├── Parse { provider, message }       - Response parsing failures
├── Download { font_id, message }     - Download failures
├── Cache { message, source }         - Cache read/write failures
├── RateLimit { provider, retry_after } - Rate limit exceeded
├── Validation { message }            - Config/input validation
├── AllProvidersFailed { errors }     - All providers failed
├── Timeout { timeout_secs }          - Request timeout
└── Verification { message }          - File verification failed
```

### Error Recovery Strategy

| Error Type | Recovery Action |
|------------|-----------------|
| Network (transient) | Retry with backoff |
| Network (permanent) | Fail, report to user |
| RateLimit | Wait for retry_after, then retry |
| Parse | Log warning, skip provider, continue |
| Cache | Invalidate cache, fetch fresh |
| Validation | Fail immediately, user must fix config |
| Verification | Delete file, report error |

### Error Propagation Rules

1. Individual provider failures are collected, not propagated immediately
2. Search continues with remaining providers after one fails
3. Only when ALL providers fail does search return an error
4. Download errors are propagated immediately (no fallback)
5. Cache errors trigger fallback to network fetch

## Testing Strategy

### Dual Testing Approach

The test suite uses both unit tests and property-based tests:

- **Unit tests**: Verify specific examples, edge cases, and error conditions
- **Property tests**: Verify universal properties across randomly generated inputs

### Property-Based Testing Configuration

- Library: `proptest` (Rust's most mature PBT library)
- Minimum iterations: 100 per property test
- Each test references its design document property via comment tag

### Test Organization

```
tests/
├── unit/
│   ├── error_tests.rs      - Error type construction and display
│   ├── cache_tests.rs      - Cache operations with mocked filesystem
│   ├── rate_limit_tests.rs - Token bucket behavior
│   ├── config_tests.rs     - Config validation
│   └── verify_tests.rs     - File verification
├── property/
│   ├── cache_roundtrip.rs  - Property 2: Cache serialization
│   ├── rate_limiter.rs     - Property 4: Token bucket
│   ├── retry_policy.rs     - Property 5: Retry decisions
│   ├── backoff.rs          - Property 6: Exponential growth
│   └── config_validation.rs - Property 9: Validation
├── integration/
│   ├── provider_mock.rs    - Provider tests with HTTP mocking
│   ├── search_flow.rs      - End-to-end search with mocked providers
│   └── download_flow.rs    - End-to-end download with mocked HTTP
└── fixtures/
    ├── fonts/              - Sample font files for verification tests
    └── responses/          - Sample API responses for parsing tests
```

### Mocking Strategy

- Use `wiremock` for HTTP response mocking
- Use `tempfile` for filesystem isolation
- Use `tokio::time::pause()` for time-dependent tests
- Never make real network requests in unit/property tests

### Test Tag Format

Each property test includes a comment tag:
```rust
// Feature: dx-font-production-ready, Property 2: Cache serialization round-trip
#[test]
fn cache_roundtrip_property() { ... }
```

### Coverage Requirements

- Minimum 80% line coverage
- 100% coverage of public API functions
- All error paths must have at least one test

