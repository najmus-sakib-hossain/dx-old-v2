# dx-javascript

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-beta-yellow.svg)]()
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)]()

High-performance JavaScript/TypeScript tooling written in Rust, targeting 10-100x performance improvements over existing tools.

## Overview

The `javascript` workspace contains a suite of Rust-based tools for JavaScript and TypeScript development, including a runtime, bundler, package manager, test runner, and more.

## Subcrates

### Runtime

| Crate | Description |
|-------|-------------|
| [runtime](./runtime) | High-performance JS/TS runtime with JIT compilation |

### Bundler

| Crate | Description |
|-------|-------------|
| [bundler](./bundler) | Fast JavaScript bundler with parallel processing |

### Package Manager

| Crate | Description |
|-------|-------------|
| [package-manager](./package-manager) | Binary-first package manager with 30-100x faster installs |

### Test Runner

| Crate | Description |
|-------|-------------|
| [test-runner](./test-runner) | Parallel test execution with smart caching |

### Compatibility

| Crate | Description |
|-------|-------------|
| [compatibility](./compatibility) | Node.js and Bun API compatibility layers |

### Project Manager

| Crate | Description |
|-------|-------------|
| [project-manager](./project-manager) | Binary-first project management system |

## Features

- 10x faster JavaScript runtime with Cranelift JIT*
- Parallel bundling with incremental compilation
- Binary package format for instant installs*
- Smart test caching and parallel execution
- Full Node.js and Bun API compatibility

*Performance varies by workload. See [benchmarks](./docs/BENCHMARKS.md) for methodology.

## Installation

Each subcrate can be installed independently:

```bash
# Build from source (recommended)
cargo build --release

# Or install individual tools
cargo install --path runtime           # dx-js
cargo install --path package-manager/dx-pkg-cli  # dx
cargo install --path test-runner/crates/dx-test-cli  # dx-test
cargo install --path bundler/crates/dx-bundle-cli    # dx-bundle
```

## Usage

```bash
# Run JavaScript/TypeScript
dx-js script.ts

# Install packages
dx install

# Run tests
dx-test

# Bundle a project
dx-bundle entry.js -o dist/bundle.js
```

## License

This project is dual-licensed under MIT OR Apache-2.0.

## Known Limitations

### Runtime
- Not all Node.js APIs are implemented (see [compatibility](./compatibility) for supported APIs)
- Some edge cases in TypeScript type inference may not be handled
- WebAssembly support is experimental

### Package Manager
- Version constraint `||` (OR) syntax has limited support
- Some npm lifecycle scripts may not execute correctly
- Private registry authentication is not yet implemented

### Bundler
- Dynamic imports with non-literal paths are not supported
- Some CSS-in-JS libraries may require additional configuration
- Source maps for minified code may have reduced accuracy

### Platform-Specific
- Windows: Junction points require appropriate permissions
- macOS: Reflinks only work on APFS volumes
- Linux: io_uring optimizations require kernel 5.1+

For the latest status, see the individual component READMEs.
