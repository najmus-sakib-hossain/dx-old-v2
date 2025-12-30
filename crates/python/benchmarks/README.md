# DX-Py Benchmarks

Statistical benchmark framework for DX-Py components.

[![Tests](https://img.shields.io/badge/tests-99%20passing-brightgreen)]()
[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)]()

## Overview

This crate provides a comprehensive benchmark framework for comparing DX-Py against:

- **CPython** — Runtime performance
- **UV** — Package manager performance
- **pytest** — Test runner performance

## Quick Start

```bash
# Build benchmarks
cargo build --release

# Run all benchmark suites
./target/release/benchmark run --suite all

# Run specific suite
./target/release/benchmark run --suite runtime
./target/release/benchmark run --suite package
./target/release/benchmark run --suite test_runner

# List available benchmarks
./target/release/benchmark list
```

## Commands

| Command | Description |
|---------|-------------|
| `run` | Execute benchmarks |
| `list` | List available benchmarks |
| `compare` | Compare with previous results |

### Run Options

| Option | Description |
|--------|-------------|
| `--suite <name>` | Benchmark suite (runtime, package, test_runner, all) |
| `--iterations <n>` | Measurement iterations (default: 30) |
| `--warmup <n>` | Warmup iterations (default: 5) |
| `--timeout <s>` | Timeout in seconds (default: 300) |
| `--output <path>` | Output directory |
| `--format <fmt>` | Output format (json, markdown, both) |
| `--seed <n>` | Random seed for reproducibility |
| `--filter <pattern>` | Filter benchmarks by name |

## Benchmark Suites

### Runtime Suite

Compares DX-Py runtime against CPython:

| Benchmark | Description |
|-----------|-------------|
| `int_arithmetic` | Integer operations (10K iterations) |
| `string_operations` | String manipulation (1200 chars) |
| `list_operations` | List operations (1000 elements) |
| `dict_operations` | Dictionary operations (1000 keys) |
| `file_io` | File read/write (1000 lines) |
| `http_handling` | HTTP parsing simulation |
| `cold_startup` | Minimal script execution |
| `memory_usage` | Memory allocation patterns |

### Package Manager Suite

Compares DX-Py package manager against UV:

| Benchmark | Description |
|-----------|-------------|
| `install_cold` | Installation with empty cache |
| `install_warm` | Installation with populated cache |
| `lock_generation` | Lock file generation |
| `venv_creation` | Virtual environment creation |
| `flask_project` | Flask dependency resolution |
| `django_project` | Django dependency resolution |
| `requests_project` | Requests dependency resolution |
| `numpy_project` | NumPy dependency resolution |

### Test Runner Suite

Compares DX-Py test runner against pytest:

| Benchmark | Description |
|-----------|-------------|
| `discovery_10` | Discover 10 tests |
| `discovery_100` | Discover 100 tests |
| `discovery_1000` | Discover 1000 tests |
| `execution_simple` | Simple test execution |
| `execution_fixtures` | Tests with fixtures |
| `execution_parametrized` | Parametrized tests |
| `execution_async` | Async test execution |
| `parallel_execution` | Parallel test execution |

## Statistical Analysis

All benchmarks include:

- **Mean and median** timing
- **Standard deviation** and coefficient of variation
- **95% confidence intervals** using t-distribution
- **Welch's t-test** for significance (p < 0.05)
- **Outlier detection** using IQR method

## Output Formats

### Markdown

```markdown
| Benchmark | CPython | DX-Py | Speedup | 95% CI |
|-----------|---------|-------|---------|--------|
| Integer Arithmetic | 60.08ms | 5.75ms | 10.45x | 7.51x - 13.40x |
```

### JSON

```json
{
  "name": "int_arithmetic",
  "baseline": { "mean_ms": 60.08, "std_ms": 2.1 },
  "dxpy": { "mean_ms": 5.75, "std_ms": 0.3 },
  "speedup": 10.45,
  "ci_lower": 7.51,
  "ci_upper": 13.40,
  "p_value": 0.001
}
```

## Architecture

```
benchmarks/
├── src/
│   ├── core/           # Framework core
│   │   ├── config.rs   # Configuration
│   │   ├── runner.rs   # Benchmark runner
│   │   └── framework.rs # Main framework
│   ├── suites/         # Benchmark suites
│   │   ├── runtime.rs  # Runtime benchmarks
│   │   ├── package.rs  # Package manager benchmarks
│   │   └── test_runner.rs # Test runner benchmarks
│   ├── analysis/       # Statistical analysis
│   │   └── statistics.rs
│   ├── report/         # Report generation
│   │   └── generator.rs
│   └── data/           # Test data generation
│       └── generator.rs
├── tests/              # Property-based tests
└── benchmark_results/  # Output directory
```

## Reproducing Results

```bash
# 1. Build all components
cd runtime && cargo build --release
cd ../package-manager && cargo build --release
cd ../test-runner && cargo build --release

# 2. Copy runtime to benchmarks
cp runtime/target/release/dx-py.exe benchmarks/

# 3. Run benchmarks
cd benchmarks
cargo build --release
./target/release/benchmark run --suite all --iterations 30 --warmup 5
```

## Requirements

- Rust 1.70+
- CPython 3.12+ (for runtime benchmarks)
- UV 0.9+ (for package manager benchmarks)
- pytest (for test runner benchmarks)

## License

MIT OR Apache-2.0
