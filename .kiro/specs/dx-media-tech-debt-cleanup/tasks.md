# Implementation Plan: dx-media Technical Debt Cleanup

## Overview

Systematic cleanup of ~500 warnings in dx-media crate through documentation additions, clippy fixes, and dead code cleanup. Each task is designed to be incremental and verifiable.

## Tasks

- [x] 1. Establish baseline and verify current state
  - Run `cargo test -p dx-media` and record passing test count (expected: 557)
  - Run `cargo clippy -p dx-media 2>&1 | grep -c "warning:"` to count warnings
  - _Requirements: 9.1, 9.2_

- [x] 2. Add documentation to BinaryFormat enum variants
  - [x] 2.1 Document image format variants (Png, Jpeg, Gif, WebP, Bmp, Tiff, Ico, Avif, Heic, Svg)
    - Add `///` comments describing each image format
    - File: `src/binary/format.rs`
    - _Requirements: 1.1_
  - [x] 2.2 Document video format variants (Mp4, Webm, Mkv, Avi, Mov, Flv, Wmv)
    - Add `///` comments describing each video format
    - File: `src/binary/format.rs`
    - _Requirements: 1.1_
  - [x] 2.3 Document audio format variants (Mp3, Wav, Flac, Ogg, Aac, M4a, Wma)
    - Add `///` comments describing each audio format
    - File: `src/binary/format.rs`
    - _Requirements: 1.1_
  - [x] 2.4 Document document and archive format variants (Pdf, Docx, Xlsx, Pptx, Odt, Rtf, Zip, Gzip, Bzip2, Xz, Tar, Rar, SevenZip, Zstd, Wasm, Unknown)
    - Add `///` comments describing each format
    - File: `src/binary/format.rs`
    - _Requirements: 1.1_

- [x] 3. Add documentation to CoreError enum variants
  - [x] 3.1 Document all CoreError variants (Io, UnsupportedFormat, ConversionFailed, InvalidInput, CacheError, PipelineError)
    - Add `///` comments describing each error type
    - File: `src/core/mod.rs`
    - _Requirements: 1.2_

- [x] 4. Add documentation to tools module enums
  - [x] 4.1 Document AudioFormat enum variants
    - Add `///` comments for Mp3, Wav, Flac, Ogg, Aac, M4a, Wma, Opus
    - File: `src/tools/audio/converter.rs`
    - _Requirements: 1.3_
  - [x] 4.2 Document PageOrientation enum variants
    - Add `///` comments for Portrait, Landscape
    - File: `src/tools/document/html_to_pdf.rs`
    - _Requirements: 1.4_
  - [x] 4.3 Document PdfImageFormat enum variants
    - Add `///` comments for Png, Jpeg, Tiff, Bmp
    - File: `src/tools/document/pdf_to_image.rs`
    - _Requirements: 1.5_
  - [x] 4.4 Document WatermarkPosition enum variants
    - Add `///` comments for Center, TopLeft, TopRight, BottomLeft, BottomRight, Diagonal
    - File: `src/tools/document/pdf_watermark.rs`
    - _Requirements: 1.6_

- [x] 5. Add documentation to struct fields
  - [x] 5.1 Document AudioEffect variant fields
    - Add `///` comments for delay, decay, room_size, damping, low, high, threshold, ratio
    - File: `src/tools/audio/effects.rs`
    - _Requirements: 2.1_
  - [x] 5.2 Document NativeAudioTags struct fields
    - Add `///` comments for title, artist, album, year, track, genre, comment, album_artist
    - File: `src/tools/audio/native.rs`
    - _Requirements: 2.2_
  - [x] 5.3 Document SilenceDetectionConfig struct fields
    - Add `///` comments for threshold_db, min_duration
    - File: `src/tools/audio/splitter.rs`
    - _Requirements: 2.3_
  - [x] 5.4 Document WatchEvent::Renamed variant fields
    - Add `///` comments for from, to fields
    - File: `src/tools/utility/watcher.rs`
    - _Requirements: 2.4_

- [x] 6. Add documentation to public functions
  - [x] 6.1 Document native audio functions
    - Add `///` comments for get_audio_info_native, read_audio_metadata_native, write_audio_metadata_native, read_wav_native, write_wav_native, normalize_wav_native, trim_wav_native
    - File: `src/tools/audio/native.rs`
    - _Requirements: 3.1_
  - [x] 6.2 Document native document functions
    - Add `///` comments for get_pdf_info_native, pdf_merge_native, pdf_extract_text_native, pdf_to_text_native, pdf_delete_pages_native, markdown_to_html_native, parse_markdown_native
    - File: `src/tools/document/native.rs`
    - _Requirements: 3.2_
  - [x] 6.3 Document native image functions
    - Add `///` comments for convert_native, resize_native, compress_native
    - File: `src/tools/image/native.rs`
    - _Requirements: 3.3_

- [ ] 7. Add documentation to public constants
  - [ ] 7.1 Document icon size constants
    - Add `///` comments for IOS_SIZES, ANDROID_SIZES, WINDOWS_SIZES
    - File: `src/tools/image/icons.rs`
    - _Requirements: 4.1_

- [ ] 8. Checkpoint - Verify documentation progress
  - Run `cargo doc -p dx-media --no-deps 2>&1 | grep -c "warning:"` to check remaining doc warnings
  - Run `cargo test -p dx-media` to ensure no regressions
  - _Requirements: 8.1, 9.1_

- [ ] 9. Fix clippy warnings
  - [ ] 9.1 Fix return_self_not_must_use warnings
    - Add `#[must_use]` attribute to builder methods that return Self
    - Search for methods returning `-> Self` and add attribute
    - _Requirements: 5.4_
  - [ ] 9.2 Fix needless_pass_by_value warnings
    - Change function parameters from owned to borrowed where appropriate
    - Use `cargo clippy --fix` suggestions as guide
    - _Requirements: 5.1_
  - [ ] 9.3 Fix format_push_string warnings
    - Replace `string.push_str(&format!(...))` with `write!(string, ...)`
    - _Requirements: 5.2_
  - [ ] 9.4 Fix single_char_pattern warnings
    - Replace `str.contains("x")` with `str.contains('x')` for single characters
    - _Requirements: 5.3_

- [ ] 10. Handle dead code
  - [ ] 10.1 Add allow attribute to MultiStageProgress and ConsoleProgress
    - Add `#[allow(dead_code)]` with comment explaining these are utility structs for future CLI use
    - File: `src/core/progress.rs`
    - _Requirements: 6.1, 6.2, 6.4_
  - [ ] 10.2 Clean up GitHub provider unused fields
    - Review struct fields, add `#[allow(dead_code)]` with justification for API response fields
    - File: `src/providers/github.rs`
    - _Requirements: 6.3, 7.1_
  - [ ] 10.3 Clean up DataGov provider unused fields
    - Review struct fields, add `#[allow(dead_code)]` with justification for API response fields
    - File: `src/providers/datagov.rs`
    - _Requirements: 6.3, 7.2_

- [ ] 11. Final verification checkpoint
  - Run `cargo test -p dx-media` - all 557 tests must pass
  - Run `cargo clippy -p dx-media` - zero warnings
  - Run `cargo doc -p dx-media --no-deps` - no warnings
  - Run `cargo fmt --check -p dx-media` - formatting clean
  - _Requirements: 5.5, 8.1, 8.2, 9.1, 9.2_

## Notes

- Each task is designed to be independently verifiable
- Run tests after each major task to catch regressions early
- Clippy's `--fix` flag can auto-apply some fixes, but review changes before committing
- Documentation should be concise but informative - one line per variant/field is usually sufficient
