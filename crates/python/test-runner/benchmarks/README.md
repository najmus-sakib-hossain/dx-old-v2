# DX-Py Test Runner Benchmarks

Benchmark suite for comparing DX-Py test runner against pytest.

## Status: In Development

Benchmarks require output validation before performance claims can be made.

## Running Benchmarks

```bash
# Build DX-Py
cargo build --release

# Run discovery benchmark
target/release/dx-py discover -r benchmarks/test_project

# Run full test benchmark
target/release/dx-py test -r benchmarks/test_project -v
```

## Directory Structure

```
benchmarks/
├── README.md              # This file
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

- Benchmarks should validate output correctness before reporting timing
- Results may vary based on system load and hardware configuration
- See main benchmark framework for validated comparisons

## See Also

- [Test Runner README](../README.md)
- [Main Benchmark Framework](../../benchmarks/README.md)
