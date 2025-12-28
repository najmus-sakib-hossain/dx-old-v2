# Design Document: dx-media Technical Debt Cleanup

## Overview

This design addresses the ~500 warnings in the `dx-media` crate by systematically adding documentation, fixing clippy warnings, and cleaning up dead code. The approach prioritizes minimal changes that achieve maximum impact while maintaining all existing functionality.

## Architecture

The cleanup follows a module-by-module approach, working through the crate's structure:

```
crates/media/src/
├── binary/          # BinaryFormat enum docs
├── core/            # CoreError enum docs, progress structs cleanup
├── tools/
│   ├── audio/       # AudioFormat, effects, native functions
│   ├── document/    # PageOrientation, PdfImageFormat, WatermarkPosition, native functions
│   ├── image/       # Icon constants, native functions
│   └── utility/     # WatchEvent docs
└── providers/       # GitHub, DataGov unused field cleanup
```

## Components and Interfaces

### Component 1: Enum Documentation

Add `///` doc comments to all enum variants that are missing documentation.

**Files to modify:**
- `src/binary/format.rs` - BinaryFormat (40 variants)
- `src/core/mod.rs` - CoreError (6 variants)
- `src/tools/audio/converter.rs` - AudioFormat (8 variants)
- `src/tools/document/html_to_pdf.rs` - PageOrientation (2 variants)
- `src/tools/document/pdf_to_image.rs` - PdfImageFormat (4 variants)
- `src/tools/document/pdf_watermark.rs` - WatermarkPosition (6 variants)

**Pattern:**
```rust
/// PNG image format - lossless compression, supports transparency.
Png,
/// JPEG image format - lossy compression, best for photographs.
Jpeg,
```

### Component 2: Struct Field Documentation

Add `///` doc comments to all public struct fields missing documentation.

**Files to modify:**
- `src/tools/audio/effects.rs` - AudioEffect variant fields
- `src/tools/audio/native.rs` - NativeAudioTags fields
- `src/tools/audio/splitter.rs` - SilenceDetectionConfig fields
- `src/tools/utility/watcher.rs` - WatchEvent::Renamed fields

**Pattern:**
```rust
pub struct NativeAudioTags {
    /// Track title.
    pub title: Option<String>,
    /// Artist name.
    pub artist: Option<String>,
}
```

### Component 3: Function Documentation

Add `///` doc comments to all public functions missing documentation.

**Files to modify:**
- `src/tools/audio/native.rs` - 7 functions
- `src/tools/document/native.rs` - 7 functions
- `src/tools/image/native.rs` - 3 functions

**Pattern:**
```rust
/// Reads audio metadata from a file using native Rust libraries.
///
/// # Arguments
/// * `input` - Path to the audio file
///
/// # Returns
/// Audio metadata tags or an error if the file cannot be read.
pub fn read_audio_metadata_native(input: impl AsRef<Path>) -> std::io::Result<NativeAudioTags> {
```

### Component 4: Constant Documentation

Add `///` doc comments to public constants.

**Files to modify:**
- `src/tools/image/icons.rs` - IOS_SIZES, ANDROID_SIZES, WINDOWS_SIZES

**Pattern:**
```rust
/// Standard icon sizes for iOS applications (in pixels).
pub const IOS_SIZES: &[u32] = &[20, 29, 40, 58, 60, 76, 80, 87, 120, 152, 167, 180, 1024];
```

### Component 5: Clippy Fixes

Fix clippy warnings by category:

**needless_pass_by_value**: Change function signatures to take references instead of owned values where the value is only read.

**format_push_string**: Replace `string.push_str(&format!(...))` with `write!(string, ...)`.

**single_char_pattern**: Replace `str.contains("x")` with `str.contains('x')` for single characters.

**return_self_not_must_use**: Add `#[must_use]` attribute to builder methods that return `Self`.

### Component 6: Dead Code Cleanup

**MultiStageProgress and ConsoleProgress**: These are utility structs in `src/core/progress.rs` that provide progress tracking functionality. They are tested but not used in production code. Options:
1. Keep with `#[allow(dead_code)]` and document as "available for future use"
2. Remove if not needed

**Recommendation**: Keep with allow attribute since they are tested and may be useful for CLI progress display.

**Provider unused fields**: Review GitHub and DataGov response structs for fields that are deserialized but never accessed. Options:
1. Remove unused fields from struct definitions
2. Add `#[allow(dead_code)]` with justification

**Recommendation**: Add `#[allow(dead_code)]` with comment explaining these fields are part of the API response and may be used in future features.

## Data Models

No new data models are introduced. This is a documentation and cleanup effort.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Based on the prework analysis, the acceptance criteria for this spec are primarily verification checks (running tools and checking output) rather than universal properties. The key verifications are:

**Property 1: Test Suite Integrity**
*For any* code change made during this cleanup, running `cargo test -p dx-media` SHALL produce the same number of passing tests (557 total, 39 property tests) as before the change.
**Validates: Requirements 9.1, 9.2**

This is the only true property - it must hold for ALL changes we make. The other requirements are example-based verifications:

**Verification 1: Zero Clippy Warnings**
Running `cargo clippy -p dx-media` SHALL report zero warnings.
**Validates: Requirements 5.1, 5.2, 5.3, 5.4, 5.5**

**Verification 2: Clean Documentation Build**
Running `cargo doc -p dx-media --no-deps` SHALL complete without warnings.
**Validates: Requirements 8.1, 8.2**

**Verification 3: Documentation Coverage**
All public items (enums, structs, functions, constants) SHALL have `///` doc comments.
**Validates: Requirements 1.1-1.6, 2.1-2.4, 3.1-3.3, 4.1**

## Error Handling

No new error handling is introduced. Documentation changes do not affect runtime behavior.

## Testing Strategy

### Verification Approach

This cleanup spec uses verification testing rather than property-based testing because:
1. The requirements are about code quality (documentation, linting) not runtime behavior
2. Verification is done by running tools (cargo clippy, cargo doc, cargo test)
3. The only runtime property is "tests still pass"

### Test Plan

1. **Before any changes**: Run full test suite to establish baseline
   ```bash
   cargo test -p dx-media
   ```

2. **After each component**: Run clippy and doc to verify progress
   ```bash
   cargo clippy -p dx-media
   cargo doc -p dx-media --no-deps
   ```

3. **After all changes**: Run full verification
   ```bash
   cargo test -p dx-media          # All 557 tests pass
   cargo clippy -p dx-media        # Zero warnings
   cargo doc -p dx-media --no-deps # No warnings
   cargo fmt --check -p dx-media   # Formatting clean
   ```

### Property Test (Regression Guard)

The existing 39 property tests in `tests/property_tests.rs` serve as the regression guard. They must all pass after cleanup.

**Test Configuration:**
- Property-based testing library: `proptest`
- Minimum iterations: 100 per property
- Tag format: **Feature: dx-media-production-ready, Property N: [description]**
