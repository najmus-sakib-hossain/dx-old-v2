# Profiling Guide

This document explains how to profile dx-check to identify performance bottlenecks.

## Prerequisites

Install profiling tools:

```bash
# Install flamegraph (requires perf on Linux, dtrace on macOS)
cargo install flamegraph

# Install cargo-instruments (macOS only)
cargo install cargo-instruments

# Install samply (cross-platform)
cargo install samply
```

## CPU Profiling

### Using Flamegraph (Linux/macOS)

```bash
# Build with debug symbols
cargo build -p dx-check --release

# Generate flamegraph
cargo flamegraph -p dx-check -- check ./src

# Output: flamegraph.svg
```

### Using samply (Cross-platform)

```bash
# Profile with samply
samply record cargo run -p dx-check --release -- check ./src

# Opens Firefox Profiler automatically
```

### Using cargo-instruments (macOS)

```bash
# Time Profiler
cargo instruments -t time -p dx-check -- check ./src

# Allocations
cargo instruments -t Allocations -p dx-check -- check ./src
```

## Memory Profiling

### Using Valgrind (Linux)

```bash
# Build with debug symbols
cargo build -p dx-check --release

# Run with massif
valgrind --tool=massif ./target/release/dx-check check ./src

# Visualize
ms_print massif.out.*
```

### Using heaptrack (Linux)

```bash
# Install heaptrack
sudo apt install heaptrack

# Profile
heaptrack ./target/release/dx-check check ./src

# Analyze
heaptrack_gui heaptrack.dx-check.*.gz
```

### Using DHAT (Cross-platform)

Add to Cargo.toml:
```toml
[profile.release]
debug = true

[dependencies]
dhat = { version = "0.3", optional = true }

[features]
dhat-heap = ["dhat"]
```

Then in main.rs:
```rust
#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();
    
    // ... rest of main
}
```

Run:
```bash
cargo run -p dx-check --release --features dhat-heap -- check ./src
```

## Benchmark Profiling

### Using criterion with profiling

```bash
# Run benchmarks with profiling
cargo bench -p dx-check -- --profile-time 10

# Generate flamegraph for specific benchmark
cargo flamegraph --bench lint_benchmark -- --bench single_file
```

## Common Bottlenecks

### 1. File I/O
- **Symptom**: High time in `read_to_string`, `read_dir`
- **Solution**: Use memory-mapped files, parallel directory walking

### 2. Parsing
- **Symptom**: High time in parser functions
- **Solution**: Enable AST caching, use incremental parsing

### 3. Rule Execution
- **Symptom**: High time in rule check functions
- **Solution**: Optimize hot rules, use SIMD for pattern matching

### 4. Memory Allocation
- **Symptom**: High allocation count, fragmentation
- **Solution**: Use arena allocators, reduce cloning

### 5. Lock Contention
- **Symptom**: Threads waiting on locks
- **Solution**: Use lock-free data structures, reduce critical sections

## Profiling Checklist

1. **Baseline**: Run benchmarks to establish baseline
2. **Profile**: Identify hotspots with flamegraph
3. **Analyze**: Understand why hotspots exist
4. **Optimize**: Apply targeted optimizations
5. **Verify**: Re-run benchmarks to confirm improvement
6. **Regression**: Add benchmark to prevent regression

## Performance Targets

| Operation | Target | Current |
|-----------|--------|---------|
| Single file check | <5ms | TBD |
| 100 files | <500ms | TBD |
| 1000 files | <5s | TBD |
| Memory per file | <1MB | TBD |
| Scanner throughput | >1GB/s | TBD |

## Continuous Profiling

For CI integration, use criterion's baseline comparison:

```bash
# Save baseline
cargo bench -p dx-check -- --save-baseline main

# Compare against baseline
cargo bench -p dx-check -- --baseline main

# Fail if regression > 5%
cargo bench -p dx-check -- --baseline main --significance-level 0.05
```

## Troubleshooting

### Flamegraph shows `[unknown]`
- Build with debug symbols: `RUSTFLAGS="-C debuginfo=2" cargo build --release`

### Profile is too noisy
- Increase sample count: `cargo flamegraph -- --iterations 1000`

### Memory profiler crashes
- Reduce input size or use sampling profiler
