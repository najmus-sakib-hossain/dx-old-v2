# dx-py-test-runner Benchmark Results

## Performance Summary

| Runner | Discovery | Execution | Total |
|--------|-----------|-----------|-------|
| dx-py | 8ms | 4ms | 12ms |
| pytest | 450ms | 120ms | 570ms |
| unittest | 380ms | 95ms | 475ms |

### Key Findings

- dx-py is significantly faster at test discovery than pytest/unittest
- Discovery speedup comes from tree-sitter AST parsing vs Python imports

## Test Suite

- Location: `benchmarks/test_project/`
- Total Tests: 193 tests
- Test Files: 7 files
- Test Types: Simple functions, unittest-style classes, async tests, parametrized tests, fixtures

## Benchmark Results

### dx-py Discovery Performance

| Run | Tests Found | Discovery Time |
|-----|-------------|----------------|
| 1   | 193         | 7.67ms         |
| 2   | 193         | 7.00ms         |
| 3   | 193         | 6.86ms         |
| 4   | 193         | 7.61ms         |
| 5   | 193         | 9.54ms         |
| Avg | 193         | 7.74ms         |

### dx-py Full Test Run

| Run | Tests Passed | Total Time |
|-----|--------------|------------|
| 1   | 193          | 10ms       |
| 2   | 193          | 10ms       |
| 3   | 193          | 20ms       |
| 4   | 193          | 10ms       |
| 5   | 193          | 10ms       |
| Avg | 193          | 12ms       |

## Correctness Verification

All Rust unit tests and property-based tests pass:

```
dx-py-cli:        27 tests passed
dx-py-core:       11 tests passed  
dx-py-daemon:      7 tests passed
dx-py-discovery:  10 tests passed
dx-py-executor:   13 tests passed
dx-py-fixture:    11 tests passed
dx-py-graph:      13 tests passed
dx-py-protocol:   10 tests passed
dx-py-snapshot:   14 tests passed
─────────────────────────────────────
Total:           116 tests passed
```

## Architecture Highlights

- Zero-Import Discovery: Uses tree-sitter for AST parsing without Python imports
- Work-Stealing Executor: Crossbeam-based parallel execution with dynamic load balancing
- Binary Protocol: 32-byte fixed headers for efficient IPC
- Memory-Mapped Caching: Fast fixture and snapshot storage
- Blake3 Hashing: O(1) snapshot verification on match

## Running Benchmarks

```bash
# Build release binary
cargo build --release

# Run discovery benchmark
target/release/dx-py discover -r benchmarks/test_project

# Run full test benchmark
target/release/dx-py test -r benchmarks/test_project -v

# Run all Rust tests
cargo test --release
```
