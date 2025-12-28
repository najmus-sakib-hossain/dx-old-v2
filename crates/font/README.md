# dx-font

[![Crates.io](https://img.shields.io/crates/v/dx-font.svg)](https://crates.io/crates/dx-font)
[![Documentation](https://docs.rs/dx-font/badge.svg)](https://docs.rs/dx-font)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A comprehensive font search and download library with access to 50k+ commercial-free fonts from multiple providers.

## Overview

The `dx-font` crate provides a unified interface for searching and downloading fonts from various free font providers. It features parallel searches, concurrent downloads with progress indication, built-in caching, rate limiting, and automatic retry logic.

## Features

- **50k+ Fonts**: Access fonts from Google Fonts, Bunny Fonts, Fontsource, Font Squirrel, DaFont, FontSpace, and more
- **Parallel Search**: Concurrent search across all providers for fast results
- **Progress Indication**: Real-time download progress with ETA
- **Multiple Formats**: Support for TTF, OTF, WOFF, WOFF2
- **Built-in Caching**: Response caching with configurable TTL
- **Rate Limiting**: Automatic rate limiting to prevent API abuse
- **Retry Logic**: Exponential backoff for transient failures
- **File Verification**: Magic byte and archive validation
- **Async/Await**: Full async support with Tokio

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
dx-font = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Quick Start

### Search for Fonts

```rust
use dx_font::prelude::*;

#[tokio::main]
async fn main() -> FontResult<()> {
    // Create a search engine
    let search = FontSearch::new()?;
    
    // Search for fonts
    let results = search.search("roboto").await?;
    
    println!("Found {} fonts:", results.total);
    for font in results.fonts.iter().take(5) {
        println!("  - {} ({}) - {} variants", 
            font.name, 
            font.provider.name(),
            font.variant_count
        );
    }
    
    Ok(())
}
```

### Download Fonts

```rust
use dx_font::prelude::*;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> FontResult<()> {
    let downloader = FontDownloader::new()?;
    
    // Download a Google Font with all formats
    let path = downloader.download_google_font(
        "roboto",
        &PathBuf::from("./fonts"),
        &["woff2", "ttf"],
        &["latin"],
    ).await?;
    
    println!("Downloaded to: {}", path.display());
    Ok(())
}
```

### Error Handling

```rust
use dx_font::prelude::*;

#[tokio::main]
async fn main() {
    let search = FontSearch::new().unwrap();
    
    match search.search("roboto").await {
        Ok(results) => {
            println!("Found {} fonts", results.total);
            
            // Check if any providers failed
            if !results.provider_errors.is_empty() {
                println!("Some providers had issues:");
                for err in &results.provider_errors {
                    println!("  - {}: {}", err.provider, err.message);
                }
            }
        }
        Err(FontError::AllProvidersFailed { errors }) => {
            eprintln!("All providers failed:");
            for (provider, error) in errors {
                eprintln!("  - {}: {}", provider, error);
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

### Configuration

```rust
use dx_font::prelude::*;
use std::path::PathBuf;

let config = Config::builder()
    .output_dir(PathBuf::from("./fonts"))
    .timeout_seconds(60)
    .max_retries(5)
    .cache_ttl_seconds(7200)  // 2 hours
    .rate_limit_per_second(5.0)
    .build()
    .unwrap();
```

## CLI Usage

```bash
# Search for fonts
dx-font search "Roboto"

# Search with category filter
dx-font search "mono" --category monospace

# Download a font
dx-font download "roboto" --output ./fonts

# Download with specific formats
dx-font download "roboto" --output ./fonts --formats woff2,ttf

# Get font details
dx-font info "Open Sans"

# List all available fonts
dx-font list --limit 100

# Check provider health
dx-font health
```

## Supported Providers

| Provider | Fonts | API Type |
|----------|-------|----------|
| Google Fonts | 1,500+ | REST API |
| Bunny Fonts | 1,400+ | REST API |
| Fontsource | 1,500+ | REST API |
| Font Squirrel | 1,000+ | REST API |
| DaFont | 40,000+ | Web Scraping |
| FontSpace | 10,000+ | Web Scraping |
| Font Library | 1,000+ | REST API |
| FontShare | 100+ | REST API |
| 1001 Fonts | 10,000+ | Web Scraping |
| GitHub Fonts | Various | GitHub API |

## Error Types

The library uses a comprehensive error type hierarchy:

- `FontError::Network` - HTTP/connection failures
- `FontError::Provider` - Provider-specific failures
- `FontError::Parse` - Response parsing failures
- `FontError::Download` - Download failures
- `FontError::Cache` - Cache read/write failures
- `FontError::RateLimit` - Rate limit exceeded
- `FontError::Validation` - Config/input validation
- `FontError::AllProvidersFailed` - All providers failed
- `FontError::Timeout` - Request timeout
- `FontError::Verification` - File verification failed

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
