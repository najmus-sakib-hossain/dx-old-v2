# DX-Py Test Runner

A high-performance Python test runner written in Rust.

[![Tests](https://img.shields.io/badge/tests-175%2B%20passing-brightgreen)]()
[![License](https://img.shields.io/badge/license-MIT-blue)]()

## Features

- **13-88x faster** than pytest for common operations
- **Zero-import discovery** using AST parsing
- **Work-stealing parallelism** across all CPU cores
- **Smart change detection** for affected tests
- **JUnit XML output** for CI/CD integration

## Installation

```bash
cd test-runner
cargo build --release
# Binary at target/release/dx-py
```

## Quick Start

```bash
# Discover tests
dx-py discover -r ./tests

# Run all tests
dx-py test -r ./tests

# Run with pattern filter
dx-py test "test_auth*" -r ./tests

# Watch mode
dx-py test --watch -r ./tests

# CI mode with JUnit output
dx-py test --ci --junit-output results.xml -r ./tests
```

## Commands

| Command | Description |
|---------|-------------|
| `discover` | Find tests without running |
| `test` | Run tests |
| `--watch` | Re-run on file changes |
| `--ci` | CI mode (non-interactive) |
| `--junit-output` | Generate JUnit XML |
| `-v` | Verbose output |
| `-r <path>` | Test root directory |

## Benchmark Results

Benchmarks on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.
All results statistically significant (p < 0.05, n=30).

### DX-Py vs pytest

| Benchmark | pytest | DX-Py | Speedup |
|-----------|--------|-------|---------|
| Discovery (10 tests) | 66.28ms | 5.16ms | **12.84x** |
| Discovery (100 tests) | 66.86ms | 5.08ms | **13.16x** |
| Discovery (1000 tests) | 66.72ms | 5.13ms | **13.02x** |
| Execution (Simple) | 55.00ms | 5.20ms | **10.58x** |
| Execution (Fixtures) | 54.66ms | 5.12ms | **10.69x** |
| Execution (Parametrized) | 54.65ms | 5.10ms | **10.72x** |
| Execution (Async) | 455.45ms | 5.13ms | **88.85x** |
| Parallel Execution | 95.87ms | 5.17ms | **18.55x** |

### Performance Comparison

| Feature | DX-Py | pytest |
|---------|-------|--------|
| Discovery | AST parsing (no imports) | Import every file |
| Parallelism | Work-stealing, all cores | Limited |
| IPC | Binary protocol (32B headers) | JSON/pickle |
| Caching | Memory-mapped indexes | File-based |

## Architecture

```
test-runner/
├── crates/
│   ├── dx-py-core/       # Test types, results
│   ├── dx-py-discovery/  # AST-based discovery
│   ├── dx-py-executor/   # Parallel execution
│   ├── dx-py-fixture/    # Fixture management
│   ├── dx-py-graph/      # Dependency graph
│   ├── dx-py-protocol/   # Binary IPC protocol
│   ├── dx-py-snapshot/   # Snapshot testing
│   ├── dx-py-daemon/     # Python worker daemon
│   └── dx-py-cli/        # Command-line interface
└── benchmarks/           # Benchmark suite
```

## Key Components

### Discovery Engine

- Tree-sitter AST parsing
- No Python imports required
- Pattern matching for test functions
- Class and method detection

### Executor

- Work-stealing scheduler
- Core-pinned workers
- Lock-free task queues
- Parallel test execution

### Fixture System

- Scope-based caching (function, class, module, session)
- Dependency resolution
- Teardown ordering
- Autouse support

### Dependency Graph

- Import tracking
- Affected test detection
- Incremental re-runs
- Change propagation

## Supported Features

### Test Discovery
- `test_*.py` files
- `*_test.py` files
- `test_*` functions
- `Test*` classes
- `test_*` methods

### Markers
- `@pytest.mark.skip`
- `@pytest.mark.skipif`
- `@pytest.mark.xfail`
- `@pytest.mark.parametrize`

### Fixtures
- Function scope
- Class scope
- Module scope
- Session scope
- Autouse fixtures

### Output Formats
- Console (default)
- JUnit XML
- JSON

## Testing

```bash
# Run all tests
cargo test --workspace

# Run specific crate
cargo test -p dx-py-discovery
cargo test -p dx-py-executor

# Run with release optimizations
cargo test --release
```

## Requirements

- Rust 1.70+ (for building)
- Python 3.8+ (for test execution)

## License

MIT
