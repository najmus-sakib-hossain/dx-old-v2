# DX JavaScript Toolchain

[![CI](https://github.com/user/dx-js/actions/workflows/ci.yml/badge.svg)](https://github.com/user/dx-js/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)]()

A complete JavaScript/TypeScript toolchain written in Rust, featuring a package manager, runtime, bundler, and test runner.

## Components

| Component | Binary | Description |
|-----------|--------|-------------|
| Package Manager | `dx` | npm-compatible package manager with O(1) cached installs |
| Runtime | `dx-js` | JavaScript/TypeScript execution with JIT compilation |
| Bundler | `dx-bundle` | ES modules bundler with tree shaking and source maps |
| Test Runner | `dx-test` | Parallel test execution with caching |

## Quick Start

```bash
# Build all tools
cargo build --release

# Package manager
./target/release/dx add lodash
./target/release/dx install

# Runtime
./target/release/dx-js script.js

# Bundler
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js

# Test runner
./target/release/dx-test
```

## Package Manager

```bash
dx add <package>           # Add dependency
dx add <package> --dev     # Add dev dependency
dx install                 # Install all dependencies
dx remove <package>        # Remove package
dx run <script>            # Run package.json script
dx exec <command>          # Run command with node_modules/.bin in PATH
```

Features:
- Semantic versioning (^, ~, ranges)
- Lockfile generation with integrity hashes
- Workspace support
- Private registry authentication
- Lifecycle scripts (preinstall, postinstall, etc.)
- Peer dependency resolution

## Runtime

```bash
dx-js script.js            # Run JavaScript
dx-js app.ts               # Run TypeScript (types stripped)
dx-js                      # Interactive REPL
dx-js --inspect script.js  # Debug with Chrome DevTools
```

Features:
- ES modules and CommonJS
- Async/await and Promises
- Classes with inheritance
- Closures and arrow functions
- Generational garbage collection
- Node.js API compatibility (fs, path, http, crypto, events)
- Automatic .env file loading

## Bundler

```bash
dx-bundle bundle src/index.ts -o dist/bundle.js
dx-bundle bundle src/index.ts -o dist/bundle.js --minify
dx-bundle bundle src/index.ts -o dist/bundle.js --format cjs
dx-bundle bundle src/index.ts -o dist/bundle.js --watch
```

Features:
- ES modules and CommonJS
- TypeScript and JSX
- Tree shaking
- Code splitting (dynamic imports)
- Source map generation
- CSS bundling
- Multiple output formats (esm, cjs, iife)

## Test Runner

```bash
dx-test                    # Run all tests
dx-test --watch            # Watch mode
dx-test --coverage         # With code coverage
dx-test "pattern"          # Filter by pattern
```

Features:
- Parallel execution
- Jest-compatible API (test, expect, describe)
- Mocking and spying (jest.fn, jest.spyOn, jest.mock)
- Snapshot testing
- Code coverage reporting (HTML, JSON, LCOV)
- Timer mocks

## Building

```bash
# All components
cargo build --release

# Individual components
cargo build --release -p dx-pkg-cli        # Package manager
cargo build --release -p dx-js-runtime     # Runtime
cargo build --release -p dx-bundle-cli     # Bundler
cargo build --release -p dx-test-cli       # Test runner
```

## Testing

```bash
# Run all tests
cargo test --workspace

# Run specific component tests
cargo test -p dx-js-runtime
cargo test -p dx-pkg-core
```

## Performance

Runtime benchmarks comparing DX-JS against Bun 1.3.5 on AMD Ryzen 5 5600G (12 cores), Windows:

| Benchmark | DX-JS | Bun | Difference |
|-----------|-------|-----|------------|
| Hello World (startup) | 80ms | 96ms | 1.2x faster |
| Fibonacci (CPU) | 45ms | 162ms | 3.6x faster |
| Memory Stress | 41ms | 275ms | 6.7x faster |
| Async Concurrent | 41ms | 110ms | 2.7x faster |
| TypeScript Execution | 41ms | 86ms | 2.1x faster |

*Benchmarks run with 5 iterations, 2 warmup runs. Results may vary by system.*

To run benchmarks:
```bash
cd benchmarks/dx-vs-bun
bash run-bench.sh
```

## Documentation

- [Getting Started](docs/GETTING_STARTED.md)
- [API Reference](docs/API_REFERENCE.md)
- [Benchmarks](docs/BENCHMARKS.md)

## Platform Support

| Platform | Status |
|----------|--------|
| Linux x86_64 | ✅ Supported |
| macOS x86_64 | ✅ Supported |
| macOS ARM64 | ✅ Supported |
| Windows x86_64 | ✅ Supported |

## License

MIT OR Apache-2.0
