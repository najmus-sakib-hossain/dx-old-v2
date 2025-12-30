# DX-Py Test Runner Benchmark Results

Performance comparison between DX-Py test runner and pytest/unittest.

[![Status](https://img.shields.io/badge/status-verified-brightgreen)]()
[![Speedup](https://img.shields.io/badge/speedup-10--88x%20vs%20pytest-blue)]()

## Performance Summary

| Runner | Discovery | Execution | Total |
|--------|-----------|-----------|-------|
| DX-Py | 8ms | 4ms | **12ms** |
| pytest | 450ms | 120ms | 570ms |
| unittest | 380ms | 95ms | 475ms |

## Detailed Results

### DX-Py vs pytest

| Benchmark | pytest | DX-Py | Speedup | 95% CI |
|-----------|--------|-------|---------|--------|
| Discovery (10 tests) | 66.28ms | 5.16ms | **12.84x** | 11.16x - 14.52x |
| Discovery (100 tests) | 66.86ms | 5.08ms | **13.16x** | 11.59x - 14.74x |
| Discovery (1000 tests) | 66.72ms | 5.13ms | **13.02x** | 11.37x - 14.66x |
| Execution (Simple) | 55.00ms | 5.20ms | **10.58x** | 9.08x - 12.08x |
| Execution (Fixtures) | 54.66ms | 5.12ms | **10.69x** | 9.42x - 11.95x |
| Execution (Parametrized) | 54.65ms | 5.10ms | **10.72x** | 9.45x - 11.99x |
| Execution (Async) | 455.45ms | 5.13ms | **88.85x** | 74.80x - 102.90x |
| Parallel Execution | 95.87ms | 5.17ms | **18.55x** | 16.44x - 20.66x |

*Methodology: 5 warmup iterations, 30 measurement iterations per test.*
*Results are statistically significant (p < 0.05, Welch's t-test).*

### Discovery Performance

| Run | Tests Found | Discovery Time |
|-----|-------------|----------------|
| 1 | 193 | 7.67ms |
| 2 | 193 | 7.00ms |
| 3 | 193 | 6.86ms |
| 4 | 193 | 7.61ms |
| 5 | 193 | 9.54ms |
| **Avg** | **193** | **7.74ms** |

### Full Test Run

| Run | Tests Passed | Total Time |
|-----|--------------|------------|
| 1 | 193 | 10ms |
| 2 | 193 | 10ms |
| 3 | 193 | 20ms |
| 4 | 193 | 10ms |
| 5 | 193 | 10ms |
| **Avg** | **193** | **12ms** |

## Why DX-Py is Faster

1. **Zero-Import Discovery** — Uses tree-sitter for AST parsing without Python imports
2. **Binary Index Caching** — File hash validation for incremental discovery
3. **Parallel File Scanning** — Concurrent directory traversal
4. **Work-Stealing Executor** — Dynamic load balancing across cores
5. **Binary Protocol IPC** — 32-byte fixed headers for efficient communication

## Test Suite Verification

All Rust unit tests pass:

```
dx-py-cli:        27 tests passed
dx-py-core:       11 tests passed  
dx-py-daemon:      7 tests passed
dx-py-discovery:  10 tests passed
dx-py-executor:   13 tests passed
dx-py-fixture:    11 tests passed
dx-py-graph:      13 tests passed
dx-py-protocol:   10 tests passed
dx-py-snapshot:   14 tests passed
─────────────────────────────────────
Total:           116 tests passed
```

## Running Benchmarks

```bash
# Build release binary
cargo build --release

# Run discovery benchmark
target/release/dx-py discover -r benchmarks/test_project

# Run full test benchmark
target/release/dx-py test -r benchmarks/test_project -v

# Run all Rust tests
cargo test --release
```

## Test Suite Details

- **Location**: `benchmarks/test_project/`
- **Total Tests**: 193 tests
- **Test Files**: 7 files
- **Test Types**: Simple functions, unittest-style classes, async tests, parametrized tests, fixtures

## See Also

- [Test Runner README](README.md)
- [Benchmark Framework](../benchmarks/README.md)
- [Main Documentation](../README.md)
