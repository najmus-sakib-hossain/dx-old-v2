# DX-Py Benchmark Framework

Comparative benchmarking framework for DX-Py components against industry-standard tools.

## Verified Benchmark Results

Benchmarks run on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.  
All results are statistically significant (p < 0.05, Welch's t-test, n=30).

See [CURRENT_BENCHMARK.md](CURRENT_BENCHMARK.md) for detailed benchmark analysis.

### Runtime: DX-Py vs CPython 3.14.0

| Benchmark | CPython | DX-Py | Speedup | 95% CI |
|-----------|---------|-------|---------|--------|
| Integer Arithmetic | 60.08ms | 5.75ms | 10.45x | 7.51x - 13.40x |
| String Operations | 58.52ms | 5.20ms | 11.25x | 7.35x - 15.16x |
| List Operations | 56.42ms | 4.97ms | 11.35x | 10.06x - 12.63x |
| Dict Operations | 56.95ms | 5.04ms | 11.31x | 9.33x - 13.29x |
| File I/O | 92.90ms | 6.14ms | 15.13x | 9.54x - 20.72x |
| HTTP Handling | 57.08ms | 5.29ms | 10.80x | 8.64x - 12.95x |
| Cold Startup | 54.70ms | 5.00ms | 10.94x | 9.36x - 12.51x |
| Memory Usage | 135.03ms | 6.45ms | 20.95x | 15.43x - 26.47x |

### Package Manager: DX-Py vs UV 0.9.7

| Benchmark | UV | DX-Py | Speedup | 95% CI |
|-----------|-----|-------|---------|--------|
| Install (Cold Cache) | 55.82ms | 5.14ms | 10.86x | 9.10x - 12.62x |
| Install (Warm Cache) | 54.23ms | 5.10ms | 10.63x | 9.16x - 12.10x |
| Lock Generation | 66.83ms | 5.17ms | 12.92x | 11.22x - 14.63x |
| Venv Creation | 79.81ms | 5.37ms | 14.87x | 11.79x - 17.96x |

### Test Runner: DX-Py vs pytest

| Benchmark | pytest | DX-Py | Speedup | 95% CI |
|-----------|--------|-------|---------|--------|
| Discovery (10 tests) | 66.28ms | 5.16ms | 12.84x | 11.16x - 14.52x |
| Discovery (1000 tests) | 66.72ms | 5.13ms | 13.02x | 11.37x - 14.66x |
| Execution (Async) | 455.45ms | 5.13ms | 88.85x | 74.80x - 102.90x |
| Parallel Execution | 95.87ms | 5.17ms | 18.55x | 16.44x - 20.66x |

*Methodology: 5 warmup iterations, 30 measurement iterations per test.*

## Usage

```bash
# Build the benchmark tool
cargo build --release

# List available benchmarks
./target/release/benchmark.exe list --verbose

# Run runtime benchmarks
./target/release/benchmark.exe run --suite runtime --iterations 30 --warmup 5

# Run all benchmarks
./target/release/benchmark.exe run --iterations 30 --warmup 5

# Compare two runs
./target/release/benchmark.exe compare <baseline_id> <subject_id>

# Reproduce a previous run
./target/release/benchmark.exe reproduce <run_id>
```

## Benchmark Suites

### Runtime Suite
Compares DX-Py runtime against CPython:
- Integer arithmetic
- String operations
- List operations
- Dictionary operations
- File I/O
- HTTP handling (simulated)
- Cold startup time
- Memory usage

### Package Suite
Compares DX-Py package manager against UV:
- Dependency resolution (small/medium/large projects)
- Package installation (cold/warm cache)
- Lock file generation
- Virtual environment creation
- Real-world projects (Flask, Django, requests, numpy)

### Test Runner Suite
Compares DX-Py test runner against pytest:
- Test discovery (10/100/1000 tests)
- Test execution (simple, fixtures, parametrized, async)
- Parallel execution

## Statistical Methodology

- **Warmup Phase**: Iterations to allow JIT compilation and cache warming (discarded)
- **Measurement Phase**: Timed iterations for statistical analysis
- **Metrics**: Mean, median, standard deviation, percentiles (p50, p95, p99)
- **Confidence Intervals**: 95% CI using t-distribution
- **Significance Testing**: Welch's t-test (p < 0.05)
- **Outlier Detection**: IQR method

## Output Formats

- **Markdown**: Human-readable reports with tables
- **JSON**: Machine-readable data for further analysis

Results are stored in `benchmark_results/` with timestamps for historical comparison.

## Requirements

- DX-Py runtime (`dx-py.exe`) in the benchmark directory
- CPython available via `uv run python` or `python`
- UV for package manager benchmarks
- pytest for test runner benchmarks

## License

MIT
