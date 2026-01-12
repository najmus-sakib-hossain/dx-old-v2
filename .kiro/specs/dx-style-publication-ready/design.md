# Design Document: dx-style Publication Ready

## Overview

This design document outlines the technical approach for making `dx-style` ready for publication on crates.io. The focus is on security hardening, API stability, documentation, and release infrastructure.

## Architecture Changes

### Current State

```
┌─────────────────────────────────────────────────────────────────┐
│                     dx-style (current)                          │
├─────────────────────────────────────────────────────────────────┤
│  ✅ Pipeline architecture (refactored)                          │
│  ✅ Safe property conversion (TryFrom)                          │
│  ✅ Configuration manager (RebuildConfig)                       │
│  ✅ Mutex safety (MutexExt)                                     │
├─────────────────────────────────────────────────────────────────┤
│  ⚠️  No input size limits                                       │
│  ⚠️  No CSS injection protection                                │
│  ⚠️  Enums not marked non_exhaustive                            │
│  ⚠️  Image theme extraction is stub                             │
│  ⚠️  inspirations/ folder present                               │
│  ⚠️  Missing fuzz tests                                         │
└─────────────────────────────────────────────────────────────────┘
```

### Target State

```
┌─────────────────────────────────────────────────────────────────┐
│                  dx-style (publication ready)                   │
├─────────────────────────────────────────────────────────────────┤
│                      Security Layer                             │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐ │
│  │ InputLimits │  │ CssSanitizer│  │ BinaryValidator         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘ │
├─────────────────────────────────────────────────────────────────┤
│                      Stable Public API                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐ │
│  │ #[non_exhaustive] enums     │  │ Builder patterns        │ │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘ │
├─────────────────────────────────────────────────────────────────┤
│                      Testing Infrastructure                     │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐ │
│  │ Fuzz tests  │  │ Prop tests  │  │ Integration tests       │ │
│  └─────────────┘  └─────────────┘  └─────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
```

## Component Designs

### 1. Security Layer

#### 1.1 Input Limits Configuration

**Location**: `src/security/limits.rs` (new)

```rust
/// Security limits for input processing
#[derive(Debug, Clone)]
pub struct SecurityLimits {
    /// Maximum HTML input size in bytes (default: 50MB)
    pub max_html_size: usize,
    /// Maximum Binary Dawn file size in bytes (default: 100MB)
    pub max_binary_size: usize,
    /// Maximum arbitrary CSS value length (default: 10,000)
    pub max_arbitrary_value_length: usize,
    /// Maximum class name length (default: 1,000)
    pub max_class_name_length: usize,
}

impl Default for SecurityLimits {
    fn default() -> Self {
        Self {
            max_html_size: 50 * 1024 * 1024,        // 50MB
            max_binary_size: 100 * 1024 * 1024,     // 100MB
            max_arbitrary_value_length: 10_000,
            max_class_name_length: 1_000,
        }
    }
}

impl SecurityLimits {
    /// Strict limits for high-security environments
    pub fn strict() -> Self {
        Self {
            max_html_size: 10 * 1024 * 1024,        // 10MB
            max_binary_size: 50 * 1024 * 1024,      // 50MB
            max_arbitrary_value_length: 1_000,
            max_class_name_length: 200,
        }
    }
}
```

#### 1.2 CSS Value Sanitizer

**Location**: `src/security/sanitizer.rs` (new)

```rust
/// Dangerous patterns that indicate CSS injection attempts
const DANGEROUS_PATTERNS: &[&str] = &[
    "javascript:",
    "vbscript:",
    "expression(",
    "@import",
    "behavior:",
    "-moz-binding:",
];

/// Sanitize an arbitrary CSS value
pub fn sanitize_arbitrary_value(
    value: &str,
    limits: &SecurityLimits,
) -> Result<&str, SanitizationError> {
    // Check length
    if value.len() > limits.max_arbitrary_value_length {
        return Err(SanitizationError::ValueTooLong {
            length: value.len(),
            max: limits.max_arbitrary_value_length,
        });
    }

    // Check for dangerous patterns (case-insensitive)
    let lower = value.to_lowercase();
    for pattern in DANGEROUS_PATTERNS {
        if lower.contains(pattern) {
            return Err(SanitizationError::DangerousPattern {
                pattern: pattern.to_string(),
            });
        }
    }

    Ok(value)
}

#[derive(Debug, thiserror::Error)]
pub enum SanitizationError {
    #[error("Value too long: {length} bytes (max: {max})")]
    ValueTooLong { length: usize, max: usize },
    
    #[error("Dangerous pattern detected: {pattern}")]
    DangerousPattern { pattern: String },
}
```

#### 1.3 Binary Dawn Validator

**Location**: `src/binary/validator.rs` (new)

```rust
/// Validate Binary Dawn file before processing
pub fn validate_binary_dawn(
    data: &[u8],
    limits: &SecurityLimits,
) -> Result<(), BinaryValidationError> {
    // Check size limit
    if data.len() > limits.max_binary_size {
        return Err(BinaryValidationError::FileTooLarge {
            size: data.len(),
            max: limits.max_binary_size,
        });
    }

    // Check magic bytes
    if data.len() < 4 || &data[0..4] != b"DXBD" {
        return Err(BinaryValidationError::InvalidMagic);
    }

    // Validate checksum (if present)
    // ... checksum validation logic

    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum BinaryValidationError {
    #[error("File too large: {size} bytes (max: {max})")]
    FileTooLarge { size: usize, max: usize },
    
    #[error("Invalid magic bytes - not a Binary Dawn file")]
    InvalidMagic,
    
    #[error("Checksum mismatch - file may be corrupted")]
    ChecksumMismatch,
}
```

### 2. API Stability

#### 2.1 Non-Exhaustive Enums

All public enums need `#[non_exhaustive]`:

```rust
// src/lib.rs
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StyleError {
    #[error("Failed to read input file {path:?}: {source}")]
    InputReadError { path: PathBuf, source: std::io::Error },
    // ... other variants
}

// src/binary/dawn.rs
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BinaryDawnError {
    #[error("Invalid magic bytes")]
    InvalidMagic,
    // ... other variants
}

// src/theme/mod.rs
#[derive(Debug)]
#[non_exhaustive]
pub enum ThemeError {
    InvalidColor(String),
    ImageError(String),
    ContrastError(Vec<ContrastIssue>),
}

// src/remote/mod.rs
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ImportError {
    ParseError(String),
    NetworkError(String),
    // ... other variants
}
```

#### 2.2 Public API Surface

**Location**: `src/lib.rs`

```rust
//! # dx-style
//!
//! Binary-first CSS engine with zero-copy parsing.
//!
//! ## Stable API
//!
//! The following types are part of the stable public API:
//! - [`StyleError`] - Error type for style operations
//! - [`compile`] - Main compilation function
//! - [`binary::BinaryDawnReader`] - Zero-copy binary CSS reader
//! - [`binary::BinaryDawnWriter`] - Binary CSS writer
//! - [`theme::ThemeGenerator`] - Theme generation from colors/images
//!
//! ## Feature Flags
//!
//! - `image` - Enable image-to-theme extraction (requires `image` crate)
//! - `string-interning` - Enable string interning for memory efficiency
//! - `fast-hash` - Use faster hash algorithms

// Stable public API
pub use crate::binary::{BinaryDawnReader, BinaryDawnWriter, BinaryDawnError};
pub use crate::theme::{ThemeGenerator, ThemeError, GeneratedTheme};
pub use crate::security::{SecurityLimits, SanitizationError};

// Internal modules (not part of stable API)
#[doc(hidden)]
pub mod internal {
    pub use crate::core::*;
    pub use crate::parser::*;
}
```

### 3. Image Processing Implementation

#### 3.1 Proper Image Extraction

**Location**: `src/theme/image.rs` (new)

```rust
#[cfg(feature = "image")]
use image::{DynamicImage, GenericImageView, Pixel};

/// Extract dominant colors from image bytes
#[cfg(feature = "image")]
pub fn extract_dominant_colors(
    image_bytes: &[u8],
    count: usize,
) -> Result<Vec<Argb>, ThemeError> {
    let img = image::load_from_memory(image_bytes)
        .map_err(|e| ThemeError::ImageError(format!("Failed to decode image: {}", e)))?;

    let colors = extract_colors_kmeans(&img, count)?;
    Ok(colors)
}

#[cfg(feature = "image")]
fn extract_colors_kmeans(img: &DynamicImage, k: usize) -> Result<Vec<Argb>, ThemeError> {
    use std::collections::HashMap;

    // Sample pixels (every 10th pixel for performance)
    let mut pixel_counts: HashMap<(u8, u8, u8), usize> = HashMap::new();
    
    for (x, y, pixel) in img.pixels() {
        if x % 10 != 0 || y % 10 != 0 {
            continue;
        }
        
        let rgba = pixel.to_rgba();
        // Quantize to reduce color space
        let quantized = (
            (rgba[0] / 16) * 16,
            (rgba[1] / 16) * 16,
            (rgba[2] / 16) * 16,
        );
        
        *pixel_counts.entry(quantized).or_insert(0) += 1;
    }

    // Sort by frequency and take top k
    let mut colors: Vec<_> = pixel_counts.into_iter().collect();
    colors.sort_by(|a, b| b.1.cmp(&a.1));

    Ok(colors
        .into_iter()
        .take(k)
        .map(|((r, g, b), _)| Argb::new(255, r, g, b))
        .collect())
}

/// Stub implementation when image feature is disabled
#[cfg(not(feature = "image"))]
pub fn extract_dominant_colors(
    _image_bytes: &[u8],
    _count: usize,
) -> Result<Vec<Argb>, ThemeError> {
    Err(ThemeError::ImageError(
        "Image processing requires the 'image' feature flag".to_string()
    ))
}
```

### 4. Fuzz Testing Infrastructure

#### 4.1 Fuzz Targets

**Location**: `fuzz/fuzz_targets/`

```rust
// fuzz/fuzz_targets/parse_html.rs
#![no_main]
use libfuzzer_sys::fuzz_target;
use style::parser::extract_classes_fast;

fuzz_target!(|data: &[u8]| {
    // Should never panic, only return results
    let _ = extract_classes_fast(data, 256);
});

// fuzz/fuzz_targets/parse_arbitrary.rs
#![no_main]
use libfuzzer_sys::fuzz_target;
use style::parser::arbitrary::parse_arbitrary_value;

fuzz_target!(|data: &str| {
    let _ = parse_arbitrary_value(data);
});

// fuzz/fuzz_targets/binary_dawn.rs
#![no_main]
use libfuzzer_sys::fuzz_target;
use style::binary::BinaryDawnReader;

fuzz_target!(|data: &[u8]| {
    let _ = BinaryDawnReader::new(data);
});
```

#### 4.2 Fuzz Cargo.toml

**Location**: `fuzz/Cargo.toml`

```toml
[package]
name = "dx-style-fuzz"
version = "0.0.0"
publish = false
edition = "2021"

[package.metadata]
cargo-fuzz = true

[dependencies]
libfuzzer-sys = "0.4"
style = { path = ".." }

[[bin]]
name = "parse_html"
path = "fuzz_targets/parse_html.rs"
test = false
doc = false
bench = false

[[bin]]
name = "parse_arbitrary"
path = "fuzz_targets/parse_arbitrary.rs"
test = false
doc = false
bench = false

[[bin]]
name = "binary_dawn"
path = "fuzz_targets/binary_dawn.rs"
test = false
doc = false
bench = false
```

### 5. Documentation

#### 5.1 SECURITY.md

**Location**: `crates/style/SECURITY.md`

```markdown
# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 1.x.x   | :white_check_mark: |
| < 1.0   | :x:                |

## Security Limits

dx-style enforces the following security limits by default:

| Limit | Default | Configurable |
|-------|---------|--------------|
| Max HTML input size | 50 MB | Yes |
| Max Binary Dawn file size | 100 MB | Yes |
| Max arbitrary CSS value length | 10,000 chars | Yes |
| Max class name length | 1,000 chars | Yes |

## CSS Injection Protection

The following patterns are blocked in arbitrary CSS values:
- `javascript:` - JavaScript protocol
- `vbscript:` - VBScript protocol
- `expression(` - IE CSS expressions
- `@import` - CSS imports
- `behavior:` - IE behaviors
- `-moz-binding:` - Firefox XBL bindings

## Reporting a Vulnerability

Please report security vulnerabilities to [security email].
Do not open public issues for security vulnerabilities.

We will respond within 48 hours and provide a fix within 7 days
for critical vulnerabilities.
```

#### 5.2 MIGRATION.md

**Location**: `crates/style/MIGRATION.md`

```markdown
# Migration Guide

## Migrating to 1.0.0

### Breaking Changes

1. **Non-exhaustive enums**: All public enums are now `#[non_exhaustive]`.
   Update match statements to include a wildcard arm:
   
   ```rust
   match error {
       StyleError::InputReadError { .. } => { /* handle */ }
       StyleError::OutputWriteError { .. } => { /* handle */ }
       _ => { /* handle unknown variants */ }
   }
   ```

2. **Security limits**: Input processing now enforces size limits.
   Configure with `SecurityLimits` if defaults are too restrictive.

3. **Image feature**: Image-to-theme extraction now requires the
   `image` feature flag to be enabled.

### New Features

- CSS injection protection for arbitrary values
- Binary Dawn file validation
- Configurable security limits
```

### 6. CI/CD Configuration

#### 6.1 GitHub Actions

**Location**: `.github/workflows/ci.yml`

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

env:
  CARGO_TERM_COLOR: always

jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --all-features -p dx-style

  clippy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - run: cargo clippy -p dx-style -- -D warnings

  doc:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo doc --no-deps -p dx-style
        env:
          RUSTDOCFLAGS: -D warnings

  msrv:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@1.70.0
      - run: cargo check -p dx-style

  publish-dry-run:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo publish --dry-run -p dx-style
```

## Data Flow

### Security Validation Flow

```
┌─────────────┐     ┌─────────────────┐     ┌─────────────────┐
│ Raw Input   │────▶│ Size Validation │────▶│ Content Parsing │
└─────────────┘     └─────────────────┘     └─────────────────┘
                           │                        │
                           ▼                        ▼
                    ┌─────────────────┐     ┌─────────────────┐
                    │ Reject if       │     │ Sanitize        │
                    │ oversized       │     │ arbitrary vals  │
                    └─────────────────┘     └─────────────────┘
                                                   │
                                                   ▼
                                           ┌─────────────────┐
                                           │ Safe Output     │
                                           └─────────────────┘
```

## Testing Strategy

### Unit Tests
- Security limits enforcement
- CSS sanitization patterns
- Binary Dawn validation
- Non-exhaustive enum handling

### Property-Based Tests
- Sanitizer never produces dangerous output
- Binary validation catches all malformed files
- Size limits are enforced consistently

### Fuzz Tests
- HTML parsing with random bytes
- Arbitrary value parsing with random strings
- Binary Dawn parsing with random bytes

### Integration Tests
- Full pipeline with security limits
- Error propagation through all layers
- Cross-platform behavior consistency

## Success Criteria

1. **Security**: All inputs validated, no panics on malformed input
2. **API Stability**: All public enums non-exhaustive, clear API surface
3. **Documentation**: All public items documented, examples runnable
4. **Testing**: Fuzz tests pass, 80%+ coverage on core modules
5. **Release**: `cargo publish --dry-run` succeeds, CI passes on all platforms
