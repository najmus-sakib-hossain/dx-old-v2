# dx-py-test-runner Benchmarks

Benchmarks comparing dx-py-test-runner against pytest.

## Verified Benchmark Results

Benchmarks run on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.  
All results are statistically significant (p < 0.05, Welch's t-test, n=30).

### DX-Py vs pytest

| Benchmark | pytest (ms) | DX-Py (ms) | Speedup | 95% CI |
|-----------|-------------|------------|---------|--------|
| Discovery (10 tests) | 66.28 | 5.16 | 12.84x | 11.16x - 14.52x |
| Discovery (100 tests) | 66.86 | 5.08 | 13.16x | 11.59x - 14.74x |
| Discovery (1000 tests) | 66.72 | 5.13 | 13.02x | 11.37x - 14.66x |
| Execution (Simple) | 55.00 | 5.20 | 10.58x | 9.08x - 12.08x |
| Execution (Fixtures) | 54.66 | 5.12 | 10.69x | 9.42x - 11.95x |
| Execution (Parametrized) | 54.65 | 5.10 | 10.72x | 9.45x - 11.99x |
| Execution (Async) | 455.45 | 5.13 | 88.85x | 74.80x - 102.90x |
| Parallel Execution | 95.87 | 5.17 | 18.55x | 16.44x - 20.66x |

*Methodology: 5 warmup iterations, 30 measurement iterations per test.*

### Why dx-py is faster

- Uses tree-sitter for AST parsing (no Python imports)
- Binary index caching with file hash validation
- Parallel file scanning
- Work-stealing parallelism across all cores
- Binary protocol IPC (32-byte headers)

## Running Benchmarks

```bash
# Build dx-py first
cargo build --release

# Run dx-py discovery benchmark
target/release/dx-py discover -r benchmarks/test_project

# Run dx-py full test benchmark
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

- Discovery speedup is the main performance win
- Real Python execution via daemon workers adds some overhead
- Results may vary based on system load and hardware configuration
