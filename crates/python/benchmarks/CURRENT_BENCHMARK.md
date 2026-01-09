# DX-Py Benchmark Report

Latest benchmark results comparing DX-Py against CPython, UV, and pytest.

[![Date](https://img.shields.io/badge/date-January%202026-blue)]()
[![Status](https://img.shields.io/badge/status-in--development-yellow)]()

## ⚠️ Important Disclaimer

**DX-Py is currently in active development.** The benchmark results below reflect the current state of implementation and should be interpreted with the following caveats:

1. **Feature Coverage**: Not all Python features are fully implemented. Benchmarks that use unsupported features are marked as "Not Supported" and excluded from performance comparisons.

2. **Output Validation**: All benchmarks now validate that DX-Py produces the same output as CPython. Only benchmarks with matching output are included in speedup calculations.

3. **Honest Reporting**: We only report speedups for benchmarks that:
   - Execute successfully on both runtimes
   - Produce identical output
   - Complete without errors

## Feature Coverage Summary

The benchmark framework tracks which features DX-Py can successfully execute:

| Status | Description |
|--------|-------------|
| ✅ Validated | Benchmark executed successfully with matching output |
| ❌ Not Supported | Feature not yet implemented in DX-Py |
| ⚠️ Output Mismatch | Benchmark executed but produced different output |
| ❌ Execution Failed | Benchmark failed to execute |

## System Configuration

| Component | Value |
|-----------|-------|
| OS | Windows 11 |
| CPU | AMD Ryzen 5 5600G (12 cores) |
| Memory | 7.3 GB |
| CPython | 3.14.0 |
| UV | 0.9.7 |

## Runtime: DX-Py vs CPython

### Validated Benchmarks

These benchmarks have been validated to produce identical output on both runtimes:

| Benchmark | CPython | DX-Py | Speedup | Status |
|-----------|---------|-------|---------|--------|
| Integer Arithmetic | TBD | TBD | TBD | Pending validation |
| String Operations | TBD | TBD | TBD | Pending validation |
| List Operations | TBD | TBD | TBD | Pending validation |
| Dict Operations | TBD | TBD | TBD | Pending validation |

### Features Being Tested

| Feature | Status | Notes |
|---------|--------|-------|
| Basic arithmetic | ✅ Implemented | Integer, float operations |
| String methods | ✅ Implemented | upper, lower, split, join, replace, etc. |
| List methods | ✅ Implemented | append, sort, reverse, pop, etc. |
| Dict methods | ✅ Implemented | keys, values, items, get, update, etc. |
| List comprehensions | ✅ Implemented | Basic and filtered comprehensions |
| Exception handling | ✅ Implemented | try/except/finally |
| Classes | ✅ Implemented | Basic class definition and instantiation |
| JSON module | ✅ Implemented | dumps, loads |
| File I/O | ⚠️ Partial | Basic read/write supported |
| HTTP handling | ❌ Not Supported | Requires network libraries |
| Async/await | ❌ Not Supported | Not yet implemented |

## Package Manager: DX-Py vs UV

### Validated Benchmarks

| Benchmark | UV | DX-Py | Speedup | Status |
|-----------|-----|-------|---------|--------|
| Add package | TBD | TBD | TBD | Pending validation |
| Lock generation | TBD | TBD | TBD | Pending validation |

### Features Being Tested

| Feature | Status | Notes |
|---------|--------|-------|
| Add package | ✅ Implemented | Adds to pyproject.toml |
| Version constraints | ✅ Implemented | ==, >=, <, etc. |
| Dev dependencies | ✅ Implemented | --dev flag |
| Lock file generation | ⚠️ Partial | Basic support |
| Package installation | ⚠️ Partial | From PyPI |

## Test Runner: DX-Py vs pytest

### Validated Benchmarks

| Benchmark | pytest | DX-Py | Speedup | Status |
|-----------|--------|-------|---------|--------|
| Test discovery | TBD | TBD | TBD | Pending validation |
| Test execution | TBD | TBD | TBD | Pending validation |

### Features Being Tested

| Feature | Status | Notes |
|---------|--------|-------|
| Test discovery | ✅ Implemented | Finds test_*.py files |
| Test execution | ✅ Implemented | Runs test functions |
| Fixtures | ⚠️ Partial | Basic fixtures supported |
| Parametrized tests | ⚠️ Partial | Basic support |
| Parallel execution | ✅ Implemented | Worker pool |

## Methodology

### Output Validation

All benchmarks now include output validation:

1. **Baseline Execution**: Run benchmark on CPython and capture stdout
2. **Subject Execution**: Run same benchmark on DX-Py and capture stdout
3. **Comparison**: Normalize and compare outputs
4. **Classification**:
   - If outputs match → Validated (include in speedup calculations)
   - If outputs differ → Output Mismatch (exclude from speedup calculations)
   - If execution fails → Not Supported (exclude from speedup calculations)

### Statistical Analysis

- Central tendency: Mean, median
- Dispersion: Standard deviation, coefficient of variation
- Confidence intervals: 95% CI using t-distribution
- Significance testing: Welch's t-test (p < 0.05)
- Outlier detection: IQR method

### Configuration

| Parameter | Value |
|-----------|-------|
| Warmup Iterations | 5 |
| Measurement Iterations | 30 |
| Timeout | 300 seconds |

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

# Run individual suites with validation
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
5. Only validated benchmarks are included in performance comparisons
6. Feature coverage is tracked and reported honestly

---

*Generated by dx-py-benchmarks framework with output validation*
