# DX Benchmarks

Measured performance on real workloads (December 2025).

## Package Manager

| Operation | DX | Notes |
|-----------|-----|-------|
| Warm install | ~2ms | O(1) symlink |
| Cold install (lodash) | ~150ms | Download + extract |
| Add package | ~1-2s | Fetch from registry |

### How Warm Install Works

```
First install:
1. Download package from npm
2. Extract to ~/.dx/extracted/
3. Build layout in cache
4. Symlink to node_modules

Subsequent installs:
1. Hash lock file
2. Symlink cached layout → O(1)
```

## Runtime

| Operation | Time |
|-----------|------|
| Simple script | ~750µs |
| Math operations | ~750µs |
| Cache hit | Instant |

## Bundler

| Operation | Time |
|-----------|------|
| Small bundle | ~3ms |
| SIMD scan | ~0.1ms |
| Emit | ~0.1ms |

## Test Runner

| Metric | Value |
|--------|-------|
| 50 tests execution | 0.79ms |
| Discovery (cold) | ~180ms |
| Discovery (warm) | ~5ms |
| Parallelism | 12 cores |

## Reproduction

```bash
# Build
cargo build --release

# Package manager
time ./target/release/dx install

# Runtime
DX_DEBUG=1 ./target/release/dx-js script.js

# Bundler
./target/release/dx-bundle bundle src/index.js -o dist/bundle.js

# Test runner
./target/release/dx-test
```

## Notes

- Results vary by hardware and workload
- Warm cache significantly faster than cold
- Run your own benchmarks for your use case
