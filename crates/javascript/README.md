# DX JavaScript Tooling

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-beta-green.svg)]()
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)]()

Fast JavaScript/TypeScript tooling written in Rust.

## Status: Beta

All components build, all tests pass, and core functionality works with real npm packages.

| Component | Status | Tests | Verified Working |
|-----------|--------|-------|------------------|
| Package Manager | ✅ Beta | 182 pass | lodash, react, express, axios, typescript |
| Runtime | ✅ Beta | 64+ pass | Numeric JS execution |
| Bundler | ✅ Beta | All pass | JS/TS bundling |
| Test Runner | ✅ Beta | All pass | 50 tests in 0.79ms |
| Compatibility | ✅ Beta | All pass | Partial Node.js APIs |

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

## Components

### Package Manager (`dx`)

Installs npm packages with O(1) warm cache performance.

```bash
dx add lodash          # Add package
dx add typescript --dev # Add dev dependency
dx install             # Install all dependencies
dx remove lodash       # Remove package
```

**Verified working:** lodash, react, express, axios, typescript

### Runtime (`dx-js`)

Executes JavaScript with fast numeric operations.

```bash
dx-js script.js        # Run JavaScript
dx-js app.ts           # Run TypeScript (types stripped)
```

**Note:** Currently optimized for numeric operations. String output in console.log requires newline-separated statements.

### Bundler (`dx-bundle`)

Bundles JavaScript/TypeScript files.

```bash
dx-bundle bundle src/index.ts -o dist/bundle.js
dx-bundle bundle src/index.ts -o dist/bundle.js --minify
dx-bundle bundle src/index.ts -o dist/bundle.js --watch
```

### Test Runner (`dx-test`)

Runs tests with parallel execution.

```bash
dx-test                # Run all tests
dx-test --watch        # Watch mode
dx-test --verbose      # Verbose output
```

## Performance

Measured on real workloads (December 2025):

| Operation | Time | Notes |
|-----------|------|-------|
| Package install (warm) | ~2ms | O(1) symlink |
| Package install (cold) | ~150ms | Single package |
| Test execution | 0.79ms | 50 tests, 12 cores |
| Bundle (small) | ~3ms | Single file |

## Known Limitations

- Runtime: String console.log requires newline-separated statements
- Package Manager: Single package per `add` command
- Bundler: Basic tree shaking
- Test Runner: Simple assertions only

## Building

```bash
# All tools
cargo build --release

# Individual
cargo build --release -p dx-pkg-cli      # Package manager
cargo build --release -p dx-js-runtime   # Runtime
cargo build --release -p dx-bundle-cli   # Bundler
cargo build --release -p dx-test-cli     # Test runner
```

## Testing

```bash
cargo test --workspace
```

## License

MIT OR Apache-2.0
