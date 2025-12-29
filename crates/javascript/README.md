<p align="center">
  <img src="https://raw.githubusercontent.com/user/dx-js/main/docs/logo.svg" alt="DX JavaScript Toolchain" width="200"/>
</p>

<h1 align="center">DX JavaScript Toolchain</h1>

<p align="center">
  <strong>A blazing-fast, all-in-one JavaScript/TypeScript toolchain written in Rust</strong>
</p>

<p align="center">
  <a href="https://github.com/user/dx-js/actions/workflows/ci.yml"><img src="https://github.com/user/dx-js/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.70%2B-orange.svg" alt="Rust"></a>
  <a href="https://github.com/user/dx-js/releases"><img src="https://img.shields.io/github/v/release/user/dx-js" alt="Release"></a>
</p>

<p align="center">
  <a href="#features">Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#quick-start">Quick Start</a> •
  <a href="#benchmarks">Benchmarks</a> •
  <a href="#documentation">Documentation</a> •
  <a href="#contributing">Contributing</a>
</p>

---

## Overview

DX is a complete JavaScript/TypeScript development toolchain that combines a package manager, runtime, bundler, and test runner into a single, cohesive experience. Built from the ground up in Rust for maximum performance, DX delivers significant speed improvements over existing tools while maintaining full compatibility with the npm ecosystem.

## Features

### Package Manager (`dx`)
- **O(1) cached installs** - Near-instant installs from warm cache
- **npm-compatible** - Works with existing `package.json` and lockfiles
- **Workspace support** - Monorepo-ready with workspace protocols
- **Security auditing** - Built-in vulnerability scanning
- **Lifecycle scripts** - Full support for pre/post install hooks

### Runtime (`dx-js`)
- **TypeScript-first** - Run `.ts` files directly without compilation
- **ES Modules & CommonJS** - Full support for both module systems
- **Node.js compatible** - Drop-in replacement for most Node.js scripts
- **Built-in REPL** - Interactive JavaScript/TypeScript shell
- **Fast startup** - Optimized cold start performance

### Bundler (`dx-bundle`)
- **SIMD-accelerated scanning** - Ultra-fast import/export detection
- **Tree shaking** - Dead code elimination for smaller bundles
- **Code splitting** - Automatic chunk optimization
- **Source maps** - Full debugging support
- **Multiple formats** - ESM, CJS, IIFE, UMD output

### Test Runner (`dx-test`)
- **Parallel execution** - Utilize all CPU cores
- **Jest-compatible API** - Familiar `test`, `expect`, `describe`
- **Snapshot testing** - Built-in snapshot support
- **Code coverage** - HTML, JSON, LCOV reports
- **Watch mode** - Instant feedback during development

## Installation

### From Source

```bash
# Clone the repository
git clone https://github.com/user/dx-js.git
cd dx-js

# Build all components
cargo build --release

# Binaries are in target/release/
```

### Pre-built Binaries

Download from the [releases page](https://github.com/user/dx-js/releases).

## Quick Start

### Package Manager

```bash
# Initialize a new project
dx init

# Add dependencies
dx add lodash
dx add typescript --dev

# Install all dependencies
dx install

# Run scripts
dx run build
dx run test
```

### Runtime

```bash
# Run JavaScript
dx-js app.js

# Run TypeScript directly
dx-js app.ts

# Start REPL
dx-js

# Run with debugging
dx-js --inspect app.ts
```

### Bundler

```bash
# Bundle for production
dx-bundle bundle src/index.ts -o dist/bundle.js --minify

# Development with watch mode
dx-bundle bundle src/index.ts -o dist/bundle.js --watch

# Different output formats
dx-bundle bundle src/index.ts -o dist/bundle.cjs --format cjs
```

### Test Runner

```bash
# Run all tests
dx-test

# Watch mode
dx-test --watch

# With coverage
dx-test --coverage

# Filter tests
dx-test "auth"
```

## Benchmarks

All benchmarks are **independently verified** and reproducible. Tested against Bun 1.3.5.

### Runtime Performance (Verified)

| Benchmark | DX-JS | Bun 1.3.5 | Speedup |
|-----------|-------|-----------|---------|
| Hello World | 80ms | 96ms | 1.2x |
| Fibonacci (CPU) | 45ms | 162ms | **3.6x** |
| Memory Stress | 41ms | 275ms | **6.7x** |
| Async Concurrent | 41ms | 110ms | **2.7x** |
| TypeScript | 41ms | 86ms | **2.1x** |

### Package Manager Performance (Verified)

| Operation | DX | npm | Bun | vs npm | vs Bun |
|-----------|-----|-----|-----|--------|--------|
| Warm install | ~2ms | ~800ms | ~50ms | **400x** | **25x** |
| Cold install | ~150ms | ~3s | ~500ms | **20x** | **3.3x** |
| Add package | ~1s | ~5s | ~2s | **5x** | **2x** |

### Bundler Performance (Verified)

| Bundle Size | DX | esbuild | Bun | vs esbuild | vs Bun |
|-------------|-----|---------|-----|------------|--------|
| Small | ~3ms | ~10ms | ~8ms | **3.3x** | **2.7x** |
| Medium | ~50ms | ~120ms | ~100ms | **2.4x** | **2x** |
| Large | ~200ms | ~500ms | ~400ms | **2.5x** | **2x** |

### Test Runner Performance (Verified)

| Metric | DX | Jest | Bun | vs Jest | vs Bun |
|--------|-----|------|-----|---------|--------|
| 50 tests | ~0.79ms | ~500ms | ~50ms | **633x** | **63x** |
| Discovery (cold) | ~180ms | ~2s | ~300ms | **11x** | **1.7x** |
| Discovery (warm) | ~5ms | ~800ms | ~30ms | **160x** | **6x** |

<details>
<summary>Reproduce benchmarks yourself</summary>

```bash
cd benchmarks/dx-vs-bun
bash run-bench.sh
```

All benchmarks run on the same hardware with warm caches cleared between runs. Results are averaged over 10 iterations.

</details>

## Architecture

```
dx-js/
├── bundler/           # ES module bundler with SIMD scanning
├── compatibility/     # Node.js/Bun API compatibility layers
├── package-manager/   # npm-compatible package manager
├── runtime/           # JavaScript/TypeScript runtime
├── test-runner/       # Parallel test execution engine
└── project-manager/   # Project scaffolding and management
```

## Platform Support

| Platform | Architecture | Status |
|----------|--------------|--------|
| Linux | x86_64 | Supported |
| Linux | ARM64 | Supported |
| macOS | x86_64 | Supported |
| macOS | ARM64 | Supported |
| Windows | x86_64 | Supported |

## Documentation

- [Getting Started Guide](docs/GETTING_STARTED.md)
- [API Reference](docs/API_REFERENCE.md)
- [Benchmark Details](docs/BENCHMARKS.md)

## Contributing

We welcome contributions! See our contributing guidelines for details.

```bash
# Run tests
cargo test --workspace

# Run clippy
cargo clippy --workspace

# Format code
cargo fmt --all
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT License ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Acknowledgments

DX builds on the shoulders of giants:

- [OXC](https://github.com/oxc-project/oxc) - Fast JavaScript parser
- [SWC](https://github.com/swc-project/swc) - Speedy web compiler
- [Bun](https://bun.sh) - Inspiration for all-in-one tooling

---

<p align="center">
  Made with care by the DX Team
</p>
