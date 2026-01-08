# Changelog

All notable changes to the dx-www framework will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Deprecated

### Removed

### Fixed

### Security

## [0.1.0] - 2026-01-08

### Added

- **Core Framework**
  - TSX/JSX parser using OXC (Oxidation Compiler) with full AST support
  - Tree shaking for dead code elimination with usage graph analysis
  - HTIP (Hyper Text Interchange Protocol) binary format for template streaming
  - Delta patching for efficient incremental updates using BLAKE3 hashing

- **Runtime**
  - Cross-platform I/O reactor with io_uring (Linux 5.1+), epoll (Linux), kqueue (macOS/BSD), and IOCP (Windows) backends
  - Sub-20KB WASM client runtime with pure FFI (no wasm-bindgen)
  - JavaScript host function implementations for DOM manipulation and event handling
  - Dirty bit tracking for incremental DOM updates

- **Server**
  - SSR (Server-Side Rendering) with binary streaming
  - Delta patching for efficient client updates
  - WebSocket support for real-time communication
  - Authentication middleware with Ed25519 tokens

- **Developer Experience**
  - Compile-time accessibility auditing (a11y) with AST analysis
  - Binary validation engine for forms with zero runtime overhead
  - RTL detection and CSS flipping for internationalization
  - Print stylesheet generator

- **Infrastructure**
  - Cargo workspace with 29 member crates
  - CI/CD pipeline with GitHub Actions (fmt, clippy, test, build)
  - Cross-platform builds (Linux, macOS, Windows)
  - Code coverage reporting with cargo-llvm-cov
  - Benchmark suite with Criterion

- **Testing**
  - Property-based testing with proptest
  - Parser round-trip consistency tests
  - Delta patch round-trip and corruption detection tests
  - Reactor I/O callback invocation tests
  - A11y rule detection tests

### Changed

- N/A (initial release)

### Deprecated

- N/A (initial release)

### Removed

- N/A (initial release)

### Fixed

- N/A (initial release)

### Security

- Eliminated unsafe `.unwrap()` calls in non-test code paths
- Added `#![forbid(unsafe_code)]` lint configuration for safe crates
- Documented all uses of unsafe code with safety invariants
- Integrated cargo-audit in CI for vulnerability detection

---

## Version History

| Version | Release Date | Highlights |
|---------|--------------|------------|
| 0.1.0   | 2026-01-08   | Initial release with core framework, runtime, and tooling |

## Upgrade Guide

### Upgrading to 0.1.0

This is the initial release. No upgrade steps required.

---

## Links

- [Repository](https://github.com/dx-www/dx-www)
- [Documentation](https://docs.dx-www.dev)
- [Issue Tracker](https://github.com/dx-www/dx-www/issues)
