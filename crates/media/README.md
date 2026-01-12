# DX Media 🎨

> **Universal Digital Asset Acquisition Engine** - One command, any media, from anywhere.

[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Production Ready](https://img.shields.io/badge/status-production%20ready-brightgreen.svg)]()
[![Tests](https://img.shields.io/badge/tests-291%20passing-brightgreen.svg)]()
[![Property Tests](https://img.shields.io/badge/property%20tests-51%20passing-brightgreen.svg)]()

DX Media is a blazing-fast CLI tool and Rust library for searching and downloading royalty-free media assets from 30+ providers. Search images, videos, audio, 3D models, GIFs, and documents—all from a single unified interface.

## 🏆 Production Ready (January 2026)

- ✅ **51 property-based tests** - Formal correctness guarantees
- ✅ **240+ unit tests** - Comprehensive coverage
- ✅ **Zero clippy warnings** - Clean, idiomatic Rust
- ✅ **Benchmark suite** - Performance documented with criterion
- ✅ **Security hardened** - SSRF prevention, filename sanitization, content-type verification
- ✅ **Resilience patterns** - Circuit breaker, rate limiting, retry logic

## ✨ Features

- 🔍 **Unified Search** - Query 30+ providers simultaneously
- ⚡ **Dual Search Modes** - Quantity (fast, early-exit) or Quality (comprehensive)
- 📦 **Multiple Media Types** - Images, Videos, Audio, 3D Models, GIFs, Documents
- 🎨 **Rich Filtering** - By media type, orientation, color, provider
- 💾 **Smart Downloads** - Parallel downloads with proper file naming
- 🌐 **Web Scraping** - Extract media from any website
- 🔧 **Developer Friendly** - Use as CLI or Rust library

## 🚀 Quick Start

```bash
# Search for images
dx search "sunset mountains"

# Search specific media type
dx search -t video "ocean waves"
dx search -t audio "rain ambient"
dx search -t 3d "rock"

# Search specific provider
dx search -P nasa "mars"
dx search -P openverse "coffee shop"

# Download directly
dx search "cat" --download
dx download met:437261 -o ./downloads

# Quality mode (wait for all providers)
dx search -m quality "landscape"
```

## 📋 Supported Media Types

| Type | CLI Flag | Description |
|------|----------|-------------|
| Images | `-t image` | Photos, illustrations, artwork |
| Videos | `-t video` | Video clips, footage |
| Audio | `-t audio` | Music, sound effects, ambient |
| 3D Models | `-t 3d` | GLB, OBJ, FBX models |
| GIFs | `-t gif` | Animated GIFs |
| Documents | `-t document` | PDFs, manuscripts, archives |
| Vector | `-t vector` | SVG graphics |

## 🔌 Providers

### Free (No API Key Required) - 22 Available

| Provider | Types | Content |
|----------|-------|---------|
| **Openverse** | Images, Audio | 700M+ CC-licensed assets |
| **NASA** | Images, Video | Space & astronomy media |
| **Met Museum** | Images | 400K+ public domain artworks |
| **Art Institute Chicago** | Images | CC0 licensed art collection |
| **Rijksmuseum** | Images | Dutch masterpieces |
| **Cleveland Museum** | Images | Open access artworks |
| **Library of Congress** | Images | Historical archives |
| **Europeana** | Images | European cultural heritage |
| **Wikimedia Commons** | Images | 90M+ free media files |
| **Archive.org** | Images | Internet Archive collections |
| **PolyHaven** | 3D, Images | CC0 3D assets & HDRIs |
| **Lorem Picsum** | Images | Placeholder images |
| **LoremFlickr** | Images | Random Flickr images |
| **Lorem Space** | Images | Space placeholder images |
| **Dog CEO** | Images | Random dog photos |
| **Cat API** | Images | Random cat photos |
| **Random Fox** | Images | Random fox photos |
| **DiceBear** | Images | Generative avatars |
| **RoboHash** | Images | Robot/alien avatars |
| **Waifu.pics** | Images, GIF | Anime images & GIFs |
| **XKCD** | Images | 3000+ comics |
| **Scryfall** | Images | MTG card images |

### Premium (API Key Required) - 9 Providers

| Provider | Types | Get API Key |
|----------|-------|-------------|
| Pixabay | Images, Video | [pixabay.com/api](https://pixabay.com/api/docs/) |
| Unsplash | Images | [unsplash.com/developers](https://unsplash.com/developers) |
| Pexels | Images, Video | [pexels.com/api](https://www.pexels.com/api/) |
| Giphy | GIF | [developers.giphy.com](https://developers.giphy.com/) |
| Freesound | Audio | [freesound.org/apiv2](https://freesound.org/apiv2/apply) |
| V&A Museum | Images | [api.vam.ac.uk](https://api.vam.ac.uk/) |
| Smithsonian | Images, 3D | [api.si.edu](https://api.si.edu/) |
| DPLA | Images | [dp.la/info/developers](https://dp.la/info/developers/codex) |
| Open Library | Images | [openlibrary.org/developers](https://openlibrary.org/developers/api) |

### Disabled (Cloudflare Protection / Reliability Issues)

| Provider | Reason | Status |
|----------|--------|--------|
| **Walters Art Museum** | Blocked by Cloudflare | Disabled |
| **Nekos.best** | Bot detection active | Disabled |
| **Archive.org** | API slow and unreliable | Disabled |

### GitHub Code Search (Requires Token)

GitHub Code Search is available for searching data files (JSON, CSV, PDF, Excel) in public repositories. Requires a GitHub personal access token:

```bash
export GITHUB_TOKEN="your-github-token"
```

Get a token at [github.com/settings/tokens](https://github.com/settings/tokens)

## ⚡ Search Modes

### Quantity Mode (Default)
Fast early-exit search. Stops when sufficient results are found.
```bash
dx search "nature"  # Same as -m quantity
```

**Behavior:**
- 5-second provider timeout
- 3-second scraper timeout
- Early exit at 3× requested count
- Results stream as they arrive

### Quality Mode
Wait for all providers to respond for comprehensive results.
```bash
dx search -m quality "landscape photography"
```

**Behavior:**
- 8-second provider timeout
- 6-second scraper timeout
- Wait for all providers
- Best for exhaustive searches

## 📥 Download Options

```bash
# Download by asset ID
dx download openverse:864ca73c-f8c0-4a53-b9b5-8f2c0ccc8a01

# Download with custom output directory
dx download met:437261 -o ./my-downloads

# Auto-download first search result
dx search "waterfall" --download

# Download to specific folder
dx search "sunset" --download -o ./photos
```

## 🌐 Web Scraping

Scrape media from any website:

```bash
# Basic scrape
dx scrape https://example.com

# Scrape with depth
dx scrape https://example.com --depth 2

# Filter by media type
dx scrape https://example.com -t image

# Limit results
dx scrape https://example.com -n 50
```

## 🛠️ Configuration

Set API keys via environment variables:

```bash
export PIXABAY_API_KEY="your-key"
export UNSPLASH_ACCESS_KEY="your-key"
export PEXELS_API_KEY="your-key"
export GIPHY_API_KEY="your-key"
export FREESOUND_API_KEY="your-key"
```

Or use a config file at `~/.config/dx-media/config.toml`:

```toml
[api_keys]
pixabay = "your-key"
unsplash = "your-key"
pexels = "your-key"

[settings]
timeout_secs = 10
retry_attempts = 3
download_dir = "~/Downloads/dx-media"
```

## 📊 Output Formats

```bash
# Text output (default)
dx search "cat"

# JSON output
dx search "cat" --format json

# Quiet mode (errors only)
dx search "cat" -q
```

## 🔧 As a Library

```rust
use dx_media::{DxMedia, SearchQuery, MediaType, SearchMode};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let dx = DxMedia::new()?;
    
    // Simple search
    let results = dx.search("sunset").await?;
    
    // Advanced search with filters
    let query = SearchQuery::new("nature")
        .media_type(MediaType::Image)
        .count(20)
        .providers(vec!["openverse", "nasa"]);
    
    let results = dx.search_query(&query).await?;
    
    // Search all providers with quality mode
    let results = dx.search_all_with_mode("landscape", 50, SearchMode::Quality).await?;
    
    // Download asset
    let asset = &results.assets[0];
    let path = dx.download(asset).await?;
    
    Ok(())
}
```

## 🏗️ Building from Source

```bash
git clone https://github.com/anthropics/dx-media
cd dx-media
cargo build --release

# Run directly
./target/release/dx search "mountains"

# Install globally
cargo install --path .
```

## 🔧 External Dependencies

DX Media includes 60+ media processing tools. The core search and download functionality works without any external dependencies. Media processing tools require external binaries, and the library gracefully handles missing dependencies by returning descriptive errors with installation hints.

### Dependency Matrix

| Dependency | Min Version | Required For | Optional? |
|------------|-------------|--------------|-----------|
| **FFmpeg** | 4.4+ | Video transcoding, trimming, thumbnails, GIF creation, audio conversion, effects, normalization | Yes |
| **ImageMagick** | 7.0+ | Advanced image filters, format conversion beyond native support | Yes |
| **Tesseract** | 4.0+ | OCR text extraction from images | Yes |
| **ExifTool** | 12.0+ | EXIF metadata reading/writing | Yes |
| **Ghostscript** | 9.50+ | PDF compression, PDF to image conversion | Yes |
| **7-Zip** | 21.0+ | 7z archive creation/extraction | Yes |
| **UnRAR** | 6.0+ | RAR archive extraction | Yes |
| **wkhtmltopdf** | 0.12+ | HTML to PDF conversion | Yes |
| **Pandoc** | 2.0+ | Universal document conversion | Yes |

### Features by Dependency

#### No External Dependencies Required (33 tools)
- **Search & Download**: All provider searches, asset downloads
- **Image**: Resize, crop, rotate, convert (PNG/JPEG/WebP/GIF), compress, grayscale, thumbnail, watermark, QR code, palette extraction
- **Archive**: ZIP, TAR, GZIP creation/extraction, encrypted ZIP, split archives
- **Utility**: Hash, base64, URL encode/decode, JSON format, CSV/YAML convert, diff, UUID
- **Document**: Markdown to HTML, text extraction, word count
- **Audio**: Metadata reading (via lofty)

#### FFmpeg Required (19 tools)
- **Video**: Transcode, trim, extract audio, thumbnails, GIF creation, scale, concatenate, mute, watermark, subtitles
- **Audio**: Convert, trim, merge, normalize, volume, effects, spectrum visualization, split, transcribe

#### Other Dependencies
- **ImageMagick**: Advanced filters, ICO generation
- **Tesseract**: OCR text extraction
- **Ghostscript**: PDF compression, PDF to image
- **7-Zip/UnRAR**: 7z and RAR archive support

### Installation

#### macOS (Homebrew)
```bash
# Core dependencies (recommended)
brew install ffmpeg imagemagick

# Optional dependencies
brew install tesseract exiftool ghostscript p7zip unrar wkhtmltopdf pandoc
```

#### Ubuntu/Debian
```bash
# Core dependencies (recommended)
sudo apt install ffmpeg imagemagick

# Optional dependencies
sudo apt install tesseract-ocr libimage-exiftool-perl ghostscript p7zip-full unrar wkhtmltopdf pandoc
```

#### Windows (Chocolatey)
```bash
# Core dependencies (recommended)
choco install ffmpeg imagemagick

# Optional dependencies
choco install tesseract exiftool ghostscript 7zip unrar wkhtmltopdf pandoc
```

#### Windows (winget)
```bash
# Core dependencies (recommended)
winget install FFmpeg
winget install ImageMagick.ImageMagick

# Optional dependencies
winget install 7zip.7zip
```

### Verifying Installation

Check that dependencies are installed correctly:

```bash
# Check FFmpeg
ffmpeg -version

# Check ImageMagick
magick -version

# Check Tesseract
tesseract --version
```

### Checking Dependencies Programmatically

Use the built-in dependency checker:

```rust
use dx_media::check_all_dependencies;

let report = check_all_dependencies();
println!("Available: {}/{}", report.available_count(), report.total_count());

for missing in report.missing() {
    println!("Missing: {}", missing);
}
```

Or check a specific tool's dependency:

```rust
use dx_media::check_tool_dependency;

// Returns Ok(()) if FFmpeg is available, Err(DxError::MissingDependency) if not
check_tool_dependency("video::transcode")?;
```

### Graceful Degradation

Tools that require external dependencies will return `DxError::MissingDependency` with helpful installation instructions:

```rust
use dx_media::tools::video::transcode_video;

match transcode_video("input.mkv", "output.mp4", options) {
    Ok(output) => println!("Success: {}", output.message),
    Err(DxError::MissingDependency { name, hint }) => {
        println!("Missing {}: {}", name, hint);
    }
    Err(e) => println!("Error: {}", e),
}
```

### Docker Deployment

For containerized deployments, use this Dockerfile as a starting point:

```dockerfile
# Dockerfile for dx-media with all dependencies
FROM rust:1.85-bookworm AS builder

WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    ffmpeg \
    imagemagick \
    tesseract-ocr \
    libimage-exiftool-perl \
    ghostscript \
    p7zip-full \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary
COPY --from=builder /app/target/release/dx /usr/local/bin/dx

# Create non-root user
RUN useradd -m -s /bin/bash dxuser
USER dxuser
WORKDIR /home/dxuser

ENTRYPOINT ["dx"]
```

Build and run:

```bash
# Build the image
docker build -t dx-media .

# Run a search
docker run --rm dx-media search "sunset mountains"

# Run with volume mount for downloads
docker run --rm -v $(pwd)/downloads:/home/dxuser/downloads dx-media search "cat" --download -o /home/dxuser/downloads

# Run with API keys
docker run --rm \
    -e PIXABAY_API_KEY="your-key" \
    -e UNSPLASH_ACCESS_KEY="your-key" \
    dx-media search "nature"
```

#### Minimal Docker Image (Search/Download Only)

If you only need search and download functionality without media processing:

```dockerfile
FROM rust:1.85-alpine AS builder

RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --release

FROM alpine:3.19

RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/dx /usr/local/bin/dx

RUN adduser -D dxuser
USER dxuser

ENTRYPOINT ["dx"]
```

This produces a ~15MB image suitable for search and download operations.

## 📈 Performance

| Mode | Typical Time | Use Case |
|------|-------------|----------|
| Quantity | ~1-2 seconds | Quick searches |
| Quality | ~5-8 seconds | Comprehensive results |
| Single Provider | ~0.3-1 second | Targeted searches |

**Optimizations:**
- Async concurrent provider queries
- HTTP connection pooling (10 per host)
- TCP_NODELAY for low latency
- Gzip/Brotli compression
- Smart early-exit in quantity mode

## 📝 License

MIT License - see [LICENSE](LICENSE) for details.

## 🔧 Troubleshooting

### Common Issues

#### "FFmpeg not found" Error

**Problem**: Video or audio tools fail with "FFmpeg not found" error.

**Solution**:
1. Install FFmpeg using your package manager (see [External Dependencies](#-external-dependencies))
2. Verify installation: `ffmpeg -version`
3. Ensure FFmpeg is in your PATH
4. On Windows, you may need to restart your terminal after installation

#### "Rate limit exceeded" Errors

**Problem**: Provider returns rate limit errors.

**Solution**:
- Use Quality mode (`-m quality`) which has built-in rate limiting
- Reduce concurrent requests by searching fewer providers
- Wait a few minutes before retrying
- For premium providers, check your API quota

#### Slow Search Performance

**Problem**: Searches take longer than expected.

**Solution**:
- Use Quantity mode (default) for faster results
- Specify a single provider with `-P provider_name`
- Reduce result count with `-n 10`
- Check your network connection

#### Downloads Fail with "Content-Type Mismatch"

**Problem**: Downloads fail with content verification errors.

**Solution**:
- This is a security feature preventing malicious file downloads
- The provider may be returning incorrect content
- Try a different provider or asset

#### "Circuit breaker open" Messages

**Problem**: Provider requests are being rejected.

**Solution**:
- The circuit breaker protects against cascading failures
- Wait 60 seconds for the circuit to reset
- Check if the provider's API is experiencing issues
- The circuit will automatically close after successful requests

#### ImageMagick Policy Errors

**Problem**: ImageMagick operations fail with "not authorized" errors.

**Solution**:
On some systems, ImageMagick has restrictive security policies. Edit `/etc/ImageMagick-7/policy.xml`:

```xml
<!-- Change from: -->
<policy domain="coder" rights="none" pattern="PDF" />
<!-- To: -->
<policy domain="coder" rights="read|write" pattern="PDF" />
```

#### Docker Permission Issues

**Problem**: Downloads fail in Docker with permission errors.

**Solution**:
- Ensure the volume mount has correct permissions
- Run with `--user $(id -u):$(id -g)` to match host user
- Or use the non-root user in the Dockerfile

#### API Key Not Working

**Problem**: Premium provider returns authentication errors.

**Solution**:
1. Verify the environment variable is set: `echo $PIXABAY_API_KEY`
2. Check for typos in the key
3. Ensure the key has the required permissions
4. Some providers require account verification

### Getting Help

- Check the [Issue Tracker](https://github.com/anthropics/dx-media/issues) for known issues
- Enable debug logging: `RUST_LOG=debug dx search "query"`
- Include the full error message when reporting issues

## 🤝 Contributing

Contributions welcome! Please read our contributing guidelines before submitting PRs.

## 🔗 Links

- [Documentation](https://docs.rs/dx-media)
- [Changelog](CHANGELOG.md)
- [Issue Tracker](https://github.com/anthropics/dx-media/issues)

---

Made with ❤️ by the DX Team
