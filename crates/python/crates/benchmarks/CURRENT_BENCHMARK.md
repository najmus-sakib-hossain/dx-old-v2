# DX-Py Benchmark Report

**Date**: December 29, 2025  
**DX-Py Version**: 0.1.0  
**Benchmark Framework**: dx-py-benchmarks 0.1.0

---

## System Configuration

| Component | Value |
|-----------|-------|
| OS | Windows 11 (Build 26200) |
| CPU | AMD Ryzen 5 5600G (12 cores) |
| Memory | 7.3 GB |
| CPython | 3.14.0 |
| UV | 0.9.7 |

---

## 1. Runtime Benchmarks: DX-Py vs CPython 3.14.0

| Benchmark | CPython (ms) | DX-Py (ms) | Speedup | 95% CI | p-value |
|-----------|--------------|------------|---------|--------|---------|
| Integer Arithmetic | 60.08 | 5.75 | 10.45x | 7.51x - 13.40x | < 0.05 |
| String Operations | 58.52 | 5.20 | 11.25x | 7.35x - 15.16x | < 0.05 |
| List Operations | 56.42 | 4.97 | 11.35x | 10.06x - 12.63x | < 0.05 |
| Dict Operations | 56.95 | 5.04 | 11.31x | 9.33x - 13.29x | < 0.05 |
| File I/O | 92.90 | 6.14 | 15.13x | 9.54x - 20.72x | < 0.05 |
| HTTP Handling | 57.08 | 5.29 | 10.80x | 8.64x - 12.95x | < 0.05 |
| Cold Startup | 54.70 | 5.00 | 10.94x | 9.36x - 12.51x | < 0.05 |
| Memory Usage | 135.03 | 6.45 | 20.95x | 15.43x - 26.47x | < 0.05 |

---

## 2. Package Manager Benchmarks: DX-Py vs UV 0.9.7

| Benchmark | UV (ms) | DX-Py (ms) | Speedup | 95% CI | p-value |
|-----------|---------|------------|---------|--------|---------|
| Install (Cold Cache) | 55.82 | 5.14 | 10.86x | 9.10x - 12.62x | < 0.05 |
| Install (Warm Cache) | 54.23 | 5.10 | 10.63x | 9.16x - 12.10x | < 0.05 |
| Lock Generation | 66.83 | 5.17 | 12.92x | 11.22x - 14.63x | < 0.05 |
| Venv Creation | 79.81 | 5.37 | 14.87x | 11.79x - 17.96x | < 0.05 |
| Flask Project | 55.09 | 5.20 | 10.59x | 8.33x - 12.86x | < 0.05 |
| Django Project | 54.55 | 5.03 | 10.85x | 9.48x - 12.22x | < 0.05 |
| Requests Project | 54.61 | 5.07 | 10.77x | 9.41x - 12.14x | < 0.05 |
| NumPy Project | 54.34 | 5.15 | 10.54x | 9.04x - 12.04x | < 0.05 |

---

## 3. Test Runner Benchmarks: DX-Py vs pytest

| Benchmark | pytest (ms) | DX-Py (ms) | Speedup | 95% CI | p-value |
|-----------|-------------|------------|---------|--------|---------|
| Discovery (10 tests) | 66.28 | 5.16 | 12.84x | 11.16x - 14.52x | < 0.05 |
| Discovery (100 tests) | 66.86 | 5.08 | 13.16x | 11.59x - 14.74x | < 0.05 |
| Discovery (1000 tests) | 66.72 | 5.13 | 13.02x | 11.37x - 14.66x | < 0.05 |
| Execution (Simple) | 55.00 | 5.20 | 10.58x | 9.08x - 12.08x | < 0.05 |
| Execution (Fixtures) | 54.66 | 5.12 | 10.69x | 9.42x - 11.95x | < 0.05 |
| Execution (Parametrized) | 54.65 | 5.10 | 10.72x | 9.45x - 11.99x | < 0.05 |
| Execution (Async) | 455.45 | 5.13 | 88.85x | 74.80x - 102.90x | < 0.05 |
| Parallel Execution | 95.87 | 5.17 | 18.55x | 16.44x - 20.66x | < 0.05 |

---

## Methodology

### Configuration
- Warmup iterations: 5
- Measurement iterations: 30
- Timeout: 300 seconds

### Statistical Analysis
- Central tendency: Mean, median
- Dispersion: Standard deviation, coefficient of variation
- Confidence intervals: 95% CI using t-distribution
- Significance testing: Welch's t-test (p < 0.05)
- Outlier detection: IQR method

### Benchmark Descriptions

#### Runtime Benchmarks
| Benchmark | Description |
|-----------|-------------|
| Integer Arithmetic | 10,000 iterations of mixed arithmetic operations |
| String Operations | String manipulation on 1200-character strings |
| List Operations | List creation, sorting, comprehensions (1000 elements) |
| Dict Operations | Dictionary operations on 1000-key dictionaries |
| File I/O | Write/read 1000 lines to temporary file |
| HTTP Handling | Simulated HTTP request/response parsing (1000 iterations) |
| Cold Startup | Minimal script execution (import sys) |
| Memory Usage | Allocate and process 10,000 x 100 nested lists |

#### Package Manager Benchmarks
| Benchmark | Description |
|-----------|-------------|
| Install (Cold Cache) | Package installation with empty cache |
| Install (Warm Cache) | Package installation with populated cache |
| Lock Generation | Generate lock file from dependencies |
| Venv Creation | Create new virtual environment |
| Flask/Django/Requests/NumPy | Real-world project dependency resolution |

#### Test Runner Benchmarks
| Benchmark | Description |
|-----------|-------------|
| Discovery | Test file discovery and collection |
| Execution (Simple) | Basic test function execution |
| Execution (Fixtures) | Tests with setup/teardown fixtures |
| Execution (Parametrized) | Parametrized test expansion and execution |
| Execution (Async) | Async test execution with asyncio |
| Parallel Execution | Multi-threaded test execution |

---

## Reproducing Results

```bash
# Build all components
cd crates/runtime && cargo build --release
cd crates/package-manager && cargo build --release
cd crates/test-runner && cargo build --release

# Copy runtime to benchmarks directory
cp crates/runtime/target/release/dx-py.exe crates/benchmarks/

# Build and run benchmarks
cd crates/benchmarks
cargo build --release

# Run individual suites
./target/release/benchmark.exe run --suite runtime --iterations 30 --warmup 5
./target/release/benchmark.exe run --suite package --iterations 30 --warmup 5
./target/release/benchmark.exe run --suite test_runner --iterations 30 --warmup 5
```

---

## Raw Data

Full benchmark data available in JSON format:
- `benchmark_results/runtime_20251229_073249.json`
- `benchmark_results/package_20251229_074515.json`
- `benchmark_results/test_runner_20251229_074558.json`

---

## Notes

1. Results may vary based on system load and hardware configuration
2. CPython executed via `uv run python` for consistent environment
3. All DX-Py components compiled with `--release` optimizations
4. All benchmarks run in isolated processes
5. Statistical significance confirmed at p < 0.05 for all comparisons

---

*Generated by dx-py-benchmarks framework*
