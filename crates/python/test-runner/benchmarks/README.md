# DX-Py Test Runner Benchmarks

Benchmark suite comparing DX-Py test runner against pytest.

[![Status](https://img.shields.io/badge/status-verified-brightgreen)]()
[![Significance](https://img.shields.io/badge/p--value-%3C%200.05-brightgreen)]()

## Results Summary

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

*Benchmarks run on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.*
*Methodology: 5 warmup iterations, 30 measurement iterations per test.*

## Why DX-Py is Faster

- **Tree-sitter AST parsing** — No Python imports required for discovery
- **Binary index caching** — File hash validation for incremental updates
- **Parallel file scanning** — Concurrent directory traversal
- **Work-stealing parallelism** — Dynamic load balancing across all cores
- **Binary protocol IPC** — 32-byte fixed headers for efficient communication

## Running Benchmarks

```bash
# Build DX-Py
cargo build --release

# Run discovery benchmark
target/release/dx-py discover -r benchmarks/test_project

# Run full test benchmark
target/release/dx-py test -r benchmarks/test_project -v

# Run comparison script (requires Python)
python benchmarks/compare_runners.py
```

## Directory Structure

```
benchmarks/
├── README.md              # This file
├── run_benchmark.py       # Original benchmark script
├── compare_runners.py     # Comparison benchmark script
├── test_project/          # Sample Python test project
│   ├── test_simple.py
│   ├── test_unittest_style.py
│   ├── test_classes.py
│   ├── test_fixtures.py
│   ├── test_parametrized.py
│   ├── test_async.py
│   └── test_large.py
└── results/               # Benchmark results (generated)
```

## Notes

- Discovery speedup is the primary performance advantage
- Real Python execution via daemon workers adds some overhead
- Results may vary based on system load and hardware configuration

## See Also

- [Test Runner README](../README.md)
- [Benchmark Results](../BENCHMARK_RESULTS.md)
- [Main Benchmark Framework](../../benchmarks/README.md)
