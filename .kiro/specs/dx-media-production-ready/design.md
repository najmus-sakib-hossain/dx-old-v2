# Design Document: DX Media Production Ready

## Overview

This design document outlines the technical approach for transforming the `dx-media` crate from a prototype into a production-ready library. The changes span error handling, testing infrastructure, dependency management, provider resilience, and security hardening.

The design follows a layered approach:
1. **Foundation Layer**: Fix error handling and remove lint suppressions
2. **Testing Layer**: Replace smoke tests with real assertions and add property tests
3. **Resilience Layer**: Add circuit breakers and health checks
4. **Security Layer**: Harden input validation and output sanitization
5. **Infrastructure Layer**: Establish CI/CD pipeline

## Architecture

### Current State

```
┌─────────────────────────────────────────────────────────────┐
│                        DxMedia Facade                        │
├─────────────────────────────────────────────────────────────┤
│  SearchEngine  │  Downloader  │  FileManager  │  Scraper    │
├─────────────────────────────────────────────────────────────┤
│                    ProviderRegistry                          │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐       │
│  │Openverse │ │  NASA    │ │ Pixabay  │ │  ...30+  │       │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘       │
├─────────────────────────────────────────────────────────────┤
│                      Tools (60+)                             │
│  Image │ Video │ Audio │ Document │ Archive │ Utility       │
└─────────────────────────────────────────────────────────────┘
```

### Target State

```
┌─────────────────────────────────────────────────────────────┐
│                        DxMedia Facade                        │
├─────────────────────────────────────────────────────────────┤
│  SearchEngine  │  Downloader  │  FileManager  │  Scraper    │
├─────────────────────────────────────────────────────────────┤
│                    ProviderRegistry                          │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              CircuitBreakerManager                   │   │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐            │   │
│  │  │Provider+CB│ │Provider+CB│ │Provider+CB│            │   │
│  │  └──────────┘ └──────────┘ └──────────┘            │   │
│  └─────────────────────────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│                  DependencyChecker                           │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐       │
│  │  FFmpeg  │ │ImageMagick│ │Tesseract │ │  ...     │       │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘       │
├─────────────────────────────────────────────────────────────┤
│                      Tools (60+)                             │
│  Image │ Video │ Audio │ Document │ Archive │ Utility       │
│  (with dependency validation)                                │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Error Handling Improvements

#### New Error Variants

```rust
#[derive(Error, Debug)]
pub enum DxError {
    // Existing variants...
    
    /// Missing external dependency (FFmpeg, ImageMagick, etc.)
    #[error("Missing dependency '{name}': {hint}")]
    MissingDependency {
        name: String,
        hint: String,
    },
    
    /// Builder validation failed
    #[error("Builder validation failed: {field} is required")]
    BuilderValidation {
        field: &'static str,
    },
    
    /// URL validation failed
    #[error("Invalid URL '{url}': {reason}")]
    InvalidUrl {
        url: String,
        reason: String,
    },
    
    /// Content type mismatch
    #[error("Content type mismatch: expected {expected}, got {actual}")]
    ContentTypeMismatch {
        expected: String,
        actual: String,
    },
    
    /// Circuit breaker open
    #[error("Provider '{provider}' is temporarily disabled due to repeated failures")]
    CircuitBreakerOpen {
        provider: String,
    },
}
```

#### MediaAssetBuilder Changes

```rust
impl MediaAssetBuilder {
    /// Build the media asset, returning an error if required fields are missing.
    pub fn build(self) -> Result<MediaAsset, DxError> {
        Ok(MediaAsset {
            id: self.id.ok_or(DxError::BuilderValidation { field: "id" })?,
            provider: self.provider.ok_or(DxError::BuilderValidation { field: "provider" })?,
            media_type: self.media_type.ok_or(DxError::BuilderValidation { field: "media_type" })?,
            title: self.title.ok_or(DxError::BuilderValidation { field: "title" })?,
            download_url: self.download_url.ok_or(DxError::BuilderValidation { field: "download_url" })?,
            source_url: self.source_url.ok_or(DxError::BuilderValidation { field: "source_url" })?,
            // ... rest of fields
        })
    }
    
    /// Build the media asset, panicking if required fields are missing.
    /// Use only in tests or when you've validated inputs.
    #[cfg(test)]
    pub fn build_unchecked(self) -> MediaAsset {
        self.build().expect("MediaAssetBuilder missing required fields")
    }
}
```

### 2. Dependency Checker

```rust
/// External dependency information
#[derive(Debug, Clone)]
pub struct DependencyInfo {
    pub name: &'static str,
    pub binary: &'static str,
    pub version_flag: &'static str,
    pub install_hint: &'static str,
    pub required_by: &'static [&'static str],
}

/// Known external dependencies
pub const DEPENDENCIES: &[DependencyInfo] = &[
    DependencyInfo {
        name: "FFmpeg",
        binary: "ffmpeg",
        version_flag: "-version",
        install_hint: "Install via: brew install ffmpeg (macOS), apt install ffmpeg (Ubuntu), choco install ffmpeg (Windows)",
        required_by: &["video::transcode", "video::trim", "audio::convert"],
    },
    DependencyInfo {
        name: "ImageMagick",
        binary: "convert",
        version_flag: "-version",
        install_hint: "Install via: brew install imagemagick (macOS), apt install imagemagick (Ubuntu)",
        required_by: &["image::convert", "image::resize"],
    },
    DependencyInfo {
        name: "Tesseract",
        binary: "tesseract",
        version_flag: "--version",
        install_hint: "Install via: brew install tesseract (macOS), apt install tesseract-ocr (Ubuntu)",
        required_by: &["image::ocr"],
    },
];

/// Check if a dependency is available
pub fn check_dependency(dep: &DependencyInfo) -> Result<String, DxError> {
    match std::process::Command::new(dep.binary)
        .arg(dep.version_flag)
        .output()
    {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        _ => Err(DxError::MissingDependency {
            name: dep.name.to_string(),
            hint: dep.install_hint.to_string(),
        }),
    }
}

/// Check all dependencies and return a report
pub fn check_all_dependencies() -> DependencyReport {
    DependencyReport {
        results: DEPENDENCIES
            .iter()
            .map(|dep| (dep.name, check_dependency(dep).is_ok()))
            .collect(),
    }
}
```

### 3. Circuit Breaker

```rust
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Circuit breaker state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    Closed,      // Normal operation
    Open,        // Failing, rejecting requests
    HalfOpen,    // Testing if service recovered
}

/// Circuit breaker for a single provider
pub struct CircuitBreaker {
    failure_count: AtomicU32,
    last_failure: AtomicU64,  // Unix timestamp
    state: std::sync::RwLock<CircuitState>,
    
    // Configuration
    failure_threshold: u32,
    reset_timeout: Duration,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32, reset_timeout: Duration) -> Self {
        Self {
            failure_count: AtomicU32::new(0),
            last_failure: AtomicU64::new(0),
            state: std::sync::RwLock::new(CircuitState::Closed),
            failure_threshold,
            reset_timeout,
        }
    }
    
    /// Check if request should be allowed
    pub fn allow_request(&self) -> bool {
        let state = *self.state.read().unwrap();
        match state {
            CircuitState::Closed => true,
            CircuitState::Open => {
                // Check if reset timeout has passed
                let last = self.last_failure.load(Ordering::Relaxed);
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                if now - last > self.reset_timeout.as_secs() {
                    // Transition to half-open
                    *self.state.write().unwrap() = CircuitState::HalfOpen;
                    true
                } else {
                    false
                }
            }
            CircuitState::HalfOpen => true,  // Allow test request
        }
    }
    
    /// Record a successful request
    pub fn record_success(&self) {
        self.failure_count.store(0, Ordering::Relaxed);
        *self.state.write().unwrap() = CircuitState::Closed;
    }
    
    /// Record a failed request
    pub fn record_failure(&self) {
        let count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
        self.last_failure.store(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            Ordering::Relaxed,
        );
        
        if count >= self.failure_threshold {
            *self.state.write().unwrap() = CircuitState::Open;
        }
    }
}
```

### 4. URL Validation

```rust
/// Validate a URL before making requests
pub fn validate_url(url: &str) -> Result<url::Url, DxError> {
    let parsed = url::Url::parse(url).map_err(|e| DxError::InvalidUrl {
        url: url.to_string(),
        reason: e.to_string(),
    })?;
    
    // Only allow HTTP(S)
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(DxError::InvalidUrl {
            url: url.to_string(),
            reason: format!("Invalid scheme '{}', only http/https allowed", parsed.scheme()),
        });
    }
    
    // Block private/local IPs (SSRF prevention)
    if let Some(host) = parsed.host_str() {
        if is_private_host(host) {
            return Err(DxError::InvalidUrl {
                url: url.to_string(),
                reason: "Private/local addresses not allowed".to_string(),
            });
        }
    }
    
    Ok(parsed)
}

fn is_private_host(host: &str) -> bool {
    // Check for localhost variants
    if host == "localhost" || host == "127.0.0.1" || host == "::1" {
        return true;
    }
    
    // Check for private IP ranges
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        match ip {
            std::net::IpAddr::V4(v4) => {
                v4.is_private() || v4.is_loopback() || v4.is_link_local()
            }
            std::net::IpAddr::V6(v6) => {
                v6.is_loopback()
            }
        }
    } else {
        false
    }
}
```

### 5. Content-Type Verification

```rust
/// Verify downloaded content matches expected media type
pub fn verify_content_type(
    content_type: &str,
    expected: MediaType,
) -> Result<(), DxError> {
    let valid = match expected {
        MediaType::Image => {
            content_type.starts_with("image/")
        }
        MediaType::Video => {
            content_type.starts_with("video/")
        }
        MediaType::Audio => {
            content_type.starts_with("audio/")
        }
        MediaType::Document => {
            content_type.starts_with("application/pdf")
                || content_type.starts_with("application/msword")
                || content_type.starts_with("application/vnd.")
        }
        // ... other types
        _ => true,  // Allow unknown types
    };
    
    if valid {
        Ok(())
    } else {
        Err(DxError::ContentTypeMismatch {
            expected: expected.as_str().to_string(),
            actual: content_type.to_string(),
        })
    }
}
```

## Data Models

### DependencyReport

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyReport {
    pub results: Vec<(&'static str, bool)>,
}

impl DependencyReport {
    pub fn all_available(&self) -> bool {
        self.results.iter().all(|(_, available)| *available)
    }
    
    pub fn missing(&self) -> Vec<&'static str> {
        self.results
            .iter()
            .filter(|(_, available)| !available)
            .map(|(name, _)| *name)
            .collect()
    }
}
```

### HealthCheckResult

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub provider: String,
    pub available: bool,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    pub providers: Vec<HealthCheckResult>,
    pub dependencies: DependencyReport,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Builder Validation Returns Errors for Missing Fields

*For any* MediaAssetBuilder with one or more required fields unset, calling `build()` SHALL return `Err(DxError::BuilderValidation)` with the name of the first missing field.

**Validates: Requirements 1.1**

### Property 2: FromStr Error Messages Are Descriptive

*For any* invalid string input to `MediaType::from_str()` or `SearchMode::from_str()`, the returned error SHALL contain the invalid input value in its message.

**Validates: Requirements 1.4**

### Property 3: MediaAsset Serialization Round-Trip

*For any* valid MediaAsset, serializing to JSON and deserializing back SHALL produce an equivalent MediaAsset (all fields equal).

**Validates: Requirements 5.1**

### Property 4: SearchQuery Builder Produces Valid Queries

*For any* combination of valid inputs (non-empty query string, valid media type, positive count, positive page), the SearchQuery builder SHALL produce a SearchQuery where all fields match the inputs.

**Validates: Requirements 5.2**

### Property 5: Filename Sanitization Produces Safe Output

*For any* input string, the sanitized filename SHALL:
- Contain only alphanumeric characters, underscores, hyphens, and periods
- Not start with a period (hidden file)
- Not be empty
- Be at most 255 characters

**Validates: Requirements 5.3, 10.1**

### Property 6: Circuit Breaker Opens After Threshold Failures

*For any* sequence of N consecutive failures where N >= failure_threshold, the circuit breaker SHALL transition to Open state and reject subsequent requests until the reset timeout passes.

**Validates: Requirements 7.1**

### Property 7: Timeout Does Not Block Other Providers

*For any* search where one provider times out, the SearchResult SHALL still contain results from providers that responded successfully, and the timed-out provider SHALL appear in `provider_errors`.

**Validates: Requirements 7.3**

### Property 8: URL Validation Rejects Invalid URLs

*For any* string that is not a valid HTTP/HTTPS URL or points to a private/local address, `validate_url()` SHALL return `Err(DxError::InvalidUrl)`.

**Validates: Requirements 10.2**

### Property 9: Content-Type Verification Rejects Mismatches

*For any* content-type string that does not match the expected MediaType (e.g., "text/html" for MediaType::Image), `verify_content_type()` SHALL return `Err(DxError::ContentTypeMismatch)`.

**Validates: Requirements 10.4**

## Error Handling

### Error Hierarchy

All errors flow through `DxError` which implements `std::error::Error` with proper `source()` chaining:

```rust
impl DxError {
    pub fn with_source<E: std::error::Error + Send + Sync + 'static>(
        self,
        source: E,
    ) -> Self {
        // Wrap the source error appropriately based on variant
        match self {
            Self::Http { message, status_code, .. } => Self::Http {
                message,
                status_code,
                source: Some(Box::new(source)),
            },
            // ... other variants
            _ => self,
        }
    }
}
```

### Error Context

All errors include relevant context:
- HTTP errors: URL, status code, response body snippet (first 500 chars)
- File errors: Full path, operation attempted
- Provider errors: Provider name, raw API error message
- Validation errors: Field name, invalid value

## Testing Strategy

### Unit Tests

Unit tests verify specific examples and edge cases:
- Builder with all fields set returns Ok
- Builder with each required field missing returns appropriate error
- Known valid/invalid URLs are correctly classified
- Known content-type/media-type pairs are correctly verified

### Property-Based Tests

Using the `proptest` crate, property tests verify invariants across random inputs:

```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]
    
    /// Feature: dx-media-production-ready, Property 3: MediaAsset serialization round-trip
    #[test]
    fn prop_media_asset_roundtrip(asset in arb_media_asset()) {
        let json = serde_json::to_string(&asset).unwrap();
        let deserialized: MediaAsset = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(asset.id, deserialized.id);
        prop_assert_eq!(asset.provider, deserialized.provider);
        prop_assert_eq!(asset.title, deserialized.title);
        // ... all fields
    }
    
    /// Feature: dx-media-production-ready, Property 5: Filename sanitization safety
    #[test]
    fn prop_filename_sanitization(input in ".*") {
        let sanitized = sanitize_filename(&input);
        prop_assert!(!sanitized.is_empty());
        prop_assert!(sanitized.len() <= 255);
        prop_assert!(!sanitized.starts_with('.'));
        prop_assert!(sanitized.chars().all(|c| 
            c.is_alphanumeric() || c == '_' || c == '-' || c == '.'
        ));
    }
}
```

### Integration Tests

Integration tests verify end-to-end behavior:
- Provider responses parse correctly (using recorded fixtures)
- Circuit breaker state transitions work correctly
- Dependency checker correctly identifies installed tools

### Test Organization

```
tests/
├── common.rs              # Shared test utilities
├── property_tests.rs      # All property-based tests
├── integration/
│   ├── providers.rs       # Provider integration tests
│   ├── circuit_breaker.rs # Circuit breaker tests
│   └── dependencies.rs    # Dependency checker tests
├── image_tests.rs         # Image tool tests (with assertions)
├── video_tests.rs         # Video tool tests (with assertions)
└── ...
```

### Test Markers

Tests requiring external dependencies are marked:

```rust
#[test]
#[ignore = "requires FFmpeg"]
fn test_video_transcode() {
    // ...
}
```

Run all tests: `cargo test`
Run including ignored: `cargo test -- --ignored`
