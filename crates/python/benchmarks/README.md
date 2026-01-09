# DX-Py Benchmarks

Benchmark framework for DX-Py components with output validation.

[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)]()

## Status: In Development

The benchmark framework validates output correctness before reporting performance comparisons.

## Overview

This crate provides a benchmark framework for comparing DX-Py against:

- **CPython** — Runtime performance
- **UV** — Package manager performance
- **pytest** — Test runner performance

## Important Notes

- Benchmarks validate output correctness by comparing DX-Py output with CPython
- Only benchmarks with matching outputs are reported as valid
- Feature coverage is tracked and reported honestly
- Performance claims require validated output

## Quick Start

```bash
# Build benchmarks
cargo build --release

# Run all benchmark suites
./target/release/benchmark run --suite all

# Run specific suite
./target/release/benchmark run --suite runtime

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

## Output Validation

Each benchmark:
1. Runs the same code on both DX-Py and CPython
2. Captures stdout/stderr from both
3. Compares outputs (normalized for whitespace)
4. Only reports timing if outputs match

### Validation Status

| Status | Meaning |
|--------|---------|
| `Valid` | Outputs match, timing is meaningful |
| `OutputMismatch` | Outputs differ, feature may not be supported |
| `NotSupported` | Feature not implemented in DX-Py |
| `Error` | Execution error occurred |

## Architecture

```
benchmarks/
├── src/
│   ├── core/           # Framework core
│   │   ├── config.rs   # Configuration
│   │   ├── runner.rs   # Benchmark runner with validation
│   │   └── framework.rs # Main framework
│   ├── suites/         # Benchmark suites
│   ├── analysis/       # Statistical analysis
│   ├── report/         # Report generation with feature coverage
│   └── data/           # Test data generation
├── tests/              # Property-based tests
└── benchmark_results/  # Output directory
```

## Feature Coverage

The benchmark report includes:
- Total benchmarks attempted
- Valid benchmarks (outputs match)
- Invalid benchmarks (outputs differ)
- Feature coverage percentage

## Statistical Analysis

Valid benchmarks include:
- Mean and median timing
- Standard deviation
- 95% confidence intervals
- Welch's t-test for significance (p < 0.05)

## Test Coverage

~90+ tests covering:
- Output validation
- Report generation
- Statistical analysis
- Feature coverage tracking

## Testing

```bash
# Run all tests
cargo test

# Run property-based tests
cargo test -- proptest
```

## Requirements

- Rust 1.70+
- CPython 3.12+ (for runtime benchmarks)
- UV (for package manager benchmarks)
- pytest (for test runner benchmarks)

## See Also

- [Current Benchmark Results](CURRENT_BENCHMARK.md)
- [Runtime README](../runtime/README.md)
- [Main Documentation](../README.md)

## License

MIT OR Apache-2.0
