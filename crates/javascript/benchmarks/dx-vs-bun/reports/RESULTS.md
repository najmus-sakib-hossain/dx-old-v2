# DX vs Bun Benchmark Results

Generated: 2025-12-29

## System Information

| Property | Value |
|----------|-------|
| OS | Windows (MINGW64_NT-10.0-26200) |
| Platform | x86_64 |
| CPU | AMD Ryzen 5 5600G with Radeon Graphics |
| Cores | 12 |
| Memory | 7 GB |
| DX Version | dx-js-runtime 0.1.0 |
| Bun Version | 1.3.5 |

## Runtime Benchmarks

| Benchmark | DX-JS (ms) | Bun (ms) | Winner | Speedup |
|-----------|------------|----------|--------|---------|
| Hello World (startup) | 80 | 96 | DX | 1.2x |
| Fibonacci (CPU) | 45 | 162 | DX | 3.6x |
| Memory Stress | 41 | 275 | DX | 6.7x |
| Async Concurrent | 41 | 110 | DX | 2.7x |
| TypeScript Execution | 41 | 86 | DX | 2.1x |

**Runtime Winner: DX (5-0)**

## Summary

| Metric | Value |
|--------|-------|
| Total Runtime Benchmarks | 5 |
| DX Wins | 5 |
| Bun Wins | 0 |
| **Runtime Winner** | **DX** |

## Methodology

- **Runs per benchmark**: 5
- **Warmup runs**: 2 (excluded from results)
- **Measurement**: Median of all runs
- **Environment**: Release builds, minimal system load

## Notes

- Results may vary based on system configuration
- Run `bash run-bench.sh` to reproduce
- Only runtime benchmarks shown (package manager, bundler, test runner not yet measured)
