# DX JavaScript Tooling

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-experimental-orange.svg)]()
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)]()

Experimental JavaScript/TypeScript tooling written in Rust. This is a research project exploring performance optimizations through binary-first architecture.

## Honest Status

**This is experimental software.** While all tests pass and the architecture is sound, this is not production-ready. Use at your own risk.

| Component | Status | Tests | Notes |
|-----------|--------|-------|-------|
| Runtime | Experimental | ✅ Pass | Basic JS/TS execution works |
| Package Manager | Experimental | ✅ Pass | npm compatibility incomplete |
| Bundler | Experimental | ✅ Pass | Basic bundling works |
| Test Runner | Experimental | ✅ Pass | Simple tests only |
| Compatibility | Experimental | ✅ Pass | Partial Node.js API coverage |

## Performance Reality Check

**We make no performance guarantees.** The benchmarks in this repo were run under specific conditions and may not reflect your experience.

### What We've Measured (December 2025)

| Claim | Measured | Conditions | Caveat |
|-------|----------|------------|--------|
| Runtime faster than Bun | ~6-10x on simple scripts | Single-threaded, simple math | Complex apps untested |
| Package manager warm install | ~125x faster | Pre-cached, single package | Cold install is ~2x |
| Bundler faster than Bun | ~3x on small projects | <1000 modules | Large projects untested |
| Test runner | ~26x faster | 50 simple tests, warm cache | Complex test suites untested |

**Your mileage will vary.** Run your own benchmarks.

## Components

### [Runtime](./runtime)
JavaScript/TypeScript execution using OXC parser and Cranelift JIT.

### [Package Manager](./package-manager)
Binary-first package manager with content-addressable storage.

### [Bundler](./bundler)
JavaScript bundler with parallel processing.

### [Test Runner](./test-runner)
Parallel test execution with caching.

### [Compatibility](./compatibility)
Partial Node.js and Bun API compatibility.

### [Project Manager](./project-manager)
Workspace and task management.

## Installation

```bash
# Build from source
cargo build --release

# Individual tools
cargo build --release -p dx-js-runtime      # Runtime
cargo build --release -p dx-pkg-cli         # Package manager
cargo build --release -p dx-bundle-cli      # Bundler
cargo build --release -p dx-test-cli        # Test runner
```

## Quick Start

```bash
# Run JavaScript/TypeScript
./target/release/dx-js script.ts

# Install packages
./target/release/dx install

# Bundle a project
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js

# Run tests
./target/release/dx-test
```

## Known Limitations

### Runtime
- Not all Node.js APIs implemented
- Some TypeScript edge cases not handled
- WebAssembly support is experimental
- No debugger support

### Package Manager
- `||` (OR) version constraints not fully supported
- Some npm lifecycle scripts may fail
- Private registry auth not implemented
- Workspaces partially supported

### Bundler
- Dynamic imports with variables not supported
- Some CSS-in-JS libraries may not work
- Source maps may be incomplete
- Tree shaking is basic

### Test Runner
- Only simple assertion patterns supported
- No mocking framework
- No code coverage
- Watch mode is basic

### Platform-Specific
- Windows: Requires appropriate permissions for junctions
- macOS: Reflinks only on APFS
- Linux: Some optimizations require kernel 5.1+

## Running Tests

```bash
# All tests
cargo test --workspace

# Individual components
cargo test -p dx-js-runtime
cargo test -p dx-pkg-cli
cargo test -p dx-bundle-core
```

## Benchmarks

See [docs/BENCHMARKS.md](./docs/BENCHMARKS.md) for methodology and reproduction steps.

**Important:** Benchmark results are highly dependent on:
- Hardware (CPU, SSD vs HDD, RAM)
- Operating system and filesystem
- Cache state (warm vs cold)
- Project size and complexity

Always run your own benchmarks before making decisions.

## Contributing

This is a research project. Contributions welcome, but expect breaking changes.

## License

MIT OR Apache-2.0

## Disclaimer

This software is provided "as is" without warranty of any kind. The performance claims are based on specific test conditions and may not reflect real-world usage. Do not use in production without thorough testing.
