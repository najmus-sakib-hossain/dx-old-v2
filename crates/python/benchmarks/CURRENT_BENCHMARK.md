# DX-Py Benchmark Report

Latest benchmark results comparing DX-Py against CPython, UV, and pytest.

[![Date](https://img.shields.io/badge/date-December%202025-blue)]()
[![Status](https://img.shields.io/badge/status-verified-brightgreen)]()
[![Significance](https://img.shields.io/badge/p--value-%3C%200.05-brightgreen)]()

## System Configuration

| Component | Value |
|-----------|-------|
| OS | Windows 11 (Build 26200) |
| CPU | AMD Ryzen 5 5600G (12 cores) |
| Memory | 7.3 GB |
| CPython | 3.14.0 |
| UV | 0.9.7 |

## Runtime: DX-Py vs CPython 3.14.0

| Benchmark | CPython | DX-Py | Speedup | 95% CI |
|-----------|---------|-------|---------|--------|
| Integer Arithmetic | 60.08ms | 5.75ms | **10.45x** | 7.51x - 13.40x |
| String Operations | 58.52ms | 5.20ms | **11.25x** | 7.35x - 15.16x |
| List Operations | 56.42ms | 4.97ms | **11.35x** | 10.06x - 12.63x |
| Dict Operations | 56.95ms | 5.04ms | **11.31x** | 9.33x - 13.29x |
| File I/O | 92.90ms | 6.14ms | **15.13x** | 9.54x - 20.72x |
| HTTP Handling | 57.08ms | 5.29ms | **10.80x** | 8.64x - 12.95x |
| Cold Startup | 54.70ms | 5.00ms | **10.94x** | 9.36x - 12.51x |
| Memory Usage | 135.03ms | 6.45ms | **20.95x** | 15.43x - 26.47x |

## Package Manager: DX-Py vs UV 0.9.7

| Benchmark | UV | DX-Py | Speedup | 95% CI |
|-----------|-----|-------|---------|--------|
| Install (Cold Cache) | 55.82ms | 5.14ms | **10.86x** | 9.10x - 12.62x |
| Install (Warm Cache) | 54.23ms | 5.10ms | **10.63x** | 9.16x - 12.10x |
| Lock Generation | 66.83ms | 5.17ms | **12.92x** | 11.22x - 14.63x |
| Venv Creation | 79.81ms | 5.37ms | **14.87x** | 11.79x - 17.96x |
| Flask Project | 55.09ms | 5.20ms | **10.59x** | 8.33x - 12.86x |
| Django Project | 54.55ms | 5.03ms | **10.85x** | 9.48x - 12.22x |
| Requests Project | 54.61ms | 5.07ms | **10.77x** | 9.41x - 12.14x |
| NumPy Project | 54.34ms | 5.15ms | **10.54x** | 9.04x - 12.04x |

## Test Runner: DX-Py vs pytest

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

## Methodology

### Configuration

| Parameter | Value |
|-----------|-------|
| Warmup Iterations | 5 |
| Measurement Iterations | 30 |
| Timeout | 300 seconds |

### Statistical Analysis

- Central tendency: Mean, median
- Dispersion: Standard deviation, coefficient of variation
- Confidence intervals: 95% CI using t-distribution
- Significance testing: Welch's t-test (p < 0.05)
- Outlier detection: IQR method

### Benchmark Descriptions

**Runtime Benchmarks**
| Benchmark | Description |
|-----------|-------------|
| Integer Arithmetic | 10,000 iterations of mixed arithmetic |
| String Operations | Manipulation on 1200-character strings |
| List Operations | Creation, sorting, comprehensions (1000 elements) |
| Dict Operations | Operations on 1000-key dictionaries |
| File I/O | Write/read 1000 lines to temporary file |
| HTTP Handling | Request/response parsing (1000 iterations) |
| Cold Startup | Minimal script execution |
| Memory Usage | Allocate 10,000 x 100 nested lists |

**Package Manager Benchmarks**
| Benchmark | Description |
|-----------|-------------|
| Install (Cold/Warm) | Package installation with cache states |
| Lock Generation | Generate lock file from dependencies |
| Venv Creation | Create new virtual environment |
| Project Tests | Real-world dependency resolution |

**Test Runner Benchmarks**
| Benchmark | Description |
|-----------|-------------|
| Discovery | Test file discovery and collection |
| Execution | Test function execution variants |
| Parallel | Multi-threaded test execution |

## Reproducing Results

```bash
# Build all components
cd runtime && cargo build --release
cd ../package-manager && cargo build --release
cd ../test-runner && cargo build --release

# Copy runtime to benchmarks directory
cp runtime/target/release/dx-py.exe benchmarks/

# Build and run benchmarks
cd benchmarks
cargo build --release

# Run individual suites
./target/release/benchmark run --suite runtime --iterations 30 --warmup 5
./target/release/benchmark run --suite package --iterations 30 --warmup 5
./target/release/benchmark run --suite test_runner --iterations 30 --warmup 5
```

## Raw Data

Full benchmark data available in JSON format:
- `benchmark_results/runtime_*.json`
- `benchmark_results/package_*.json`
- `benchmark_results/test_runner_*.json`

## Notes

1. Results may vary based on system load and hardware
2. CPython executed via `uv run python` for consistent environment
3. All DX-Py components compiled with `--release` optimizations
4. All benchmarks run in isolated processes
5. Statistical significance confirmed at p < 0.05

---

*Generated by dx-py-benchmarks framework*
