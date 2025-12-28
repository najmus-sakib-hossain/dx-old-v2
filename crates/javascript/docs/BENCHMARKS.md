# DX JavaScript Tooling Benchmarks

This document describes benchmark methodology and results. All claims should be independently verified.

## Important Disclaimers

1. **These are experimental tools** - not production-ready
2. **Results vary significantly** based on hardware, OS, and workload
3. **Micro-benchmarks don't reflect real-world usage**
4. **Always run your own benchmarks** before making decisions

## Benchmark Methodology

### Test Environment

Results depend heavily on:
- CPU (single-threaded performance matters most)
- Storage (SSD vs HDD, NVMe vs SATA)
- RAM (sufficient to avoid swapping)
- OS and filesystem (affects I/O operations)
- Network (for package manager cold installs)

### Measurement Approach

1. Minimum 5 runs per benchmark
2. Report median (not mean) to reduce outlier impact
3. Discard first run for warm-up
4. Run on idle system
5. Clear caches between cold runs

## Runtime Benchmarks

### What We Measured

| Test | Bun | dx-js | Speedup | Notes |
|------|-----|-------|---------|-------|
| console.log("hello") | ~51ms | ~8ms | ~6x | Startup + execution |
| fibonacci(35) | ~50ms | ~7ms | ~7x | Pure computation |
| TypeScript file | ~637ms | ~8ms | ~80x | Includes TS stripping |
| Math operations | ~50ms | ~7ms | ~7x | Simple arithmetic |

### Caveats

- These are micro-benchmarks on trivial scripts
- Complex applications are untested
- Bun has far more features and compatibility
- The "80x TypeScript" speedup is because dx-js strips types without checking

### Why dx-js Can Be Fast

1. OXC parser is very fast
2. Cranelift JIT compiles to native code
3. Arena allocator reduces GC pressure
4. Code cache persists compiled code

### Why dx-js Might Be Slow

1. Missing optimizations (V8/JSC have decades of work)
2. Incomplete builtins fall back to slow paths
3. No inline caching for property access
4. Single-threaded execution

## Package Manager Benchmarks

### What We Measured

| Scenario | DX | Bun | npm | Notes |
|----------|-----|-----|-----|-------|
| Cold install (lodash) | ~1.1s | ~700ms | ~5s | No cache |
| Warm install (lodash) | ~3ms | ~345ms | ~3s | Cached |
| Cold install (react) | ~2s | ~2.3s | ~8s | 8 packages |
| Warm install (react) | ~4ms | ~1s | ~3s | Cached |

### The "125x Faster" Claim Explained

The 125x speedup only applies when:
1. Package is already downloaded and extracted
2. Layout is pre-built in cache
3. Installation is just creating one symlink

**Cold installs are only ~2x faster** (and sometimes slower than Bun).

### Why Warm Installs Are Fast

DX uses O(1) layout caching:
- Hash lock file → lookup pre-built layout → create single symlink
- Traditional managers: check each package → copy/link each one (O(n))

### Why Cold Installs Are Not That Fast

- Network download is the bottleneck
- Still need to extract tarballs
- npm registry latency dominates

## Bundler Benchmarks

### What We Measured

| Scenario | DX | Bun | esbuild | Notes |
|----------|-----|-----|---------|-------|
| Small (10 modules) cold | ~20ms | ~68ms | ~50ms | |
| Small (10 modules) warm | ~8ms | ~22ms | ~20ms | |
| Medium (100 modules) | ~100ms | ~200ms | ~150ms | Estimated |

### Caveats

- Large projects (1000+ modules) are untested
- Complex dependency graphs may be slow
- Source map generation adds overhead
- Tree shaking is basic

## Test Runner Benchmarks

### What We Measured

| Scenario | DX | Bun | Notes |
|----------|-----|-----|-------|
| 50 tests (cold) | ~104ms | ~297ms | First run |
| 50 tests (warm) | ~11ms | ~297ms | Cached |
| Execution only | ~0.5ms | ~247ms | No discovery |

### Caveats

- Tests are very simple (math, strings, arrays)
- Complex test suites untested
- No mocking, coverage, or snapshots
- Real-world tests have more overhead

## How to Reproduce

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install comparison tools
npm install -g yarn pnpm
curl -fsSL https://bun.sh/install | bash
```

### Build DX Tools

```bash
git clone <repo>
cd dx-javascript
cargo build --release
```

### Run Benchmarks

```bash
# Runtime
cargo bench -p dx-js-runtime

# Package manager
./package-manager/benchmark-suite.sh

# Bundler
cargo bench -p dx-bundle-core

# Compare with Bun
./benchmarks/compare-tools.sh
```

## Factors Affecting Results

### Will Make DX Look Faster

- Simple, computation-heavy workloads
- Warm cache scenarios
- Small projects
- Single-threaded benchmarks

### Will Make DX Look Slower

- Complex applications with many dependencies
- Cold start scenarios
- Large projects
- Operations requiring unimplemented features

## Conclusion

DX tools can be faster than alternatives in specific scenarios, particularly:
- Simple scripts (runtime)
- Warm cache installs (package manager)
- Small bundles (bundler)
- Simple tests (test runner)

However, the tools are experimental and lack many features. For production use, we recommend:
- **Runtime**: Use Bun or Node.js
- **Package Manager**: Use pnpm or Bun
- **Bundler**: Use esbuild or Bun
- **Test Runner**: Use Vitest or Bun test

The performance claims in this repo are based on limited testing under specific conditions. Your results will vary.
