# DX-Py Test Runner

A Python test runner written in Rust.

[![License](https://img.shields.io/badge/license-MIT-blue)]()

## Status: In Development

The test runner is actively being developed with a focus on correctness.

## Features

- Test discovery (finds test_*.py files)
- Test execution via worker processes
- JSON-over-stdio worker communication
- Pass/fail/error result reporting
- Graceful crash handling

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

# CI mode with JUnit output
dx-py test --ci --junit-output results.xml -r ./tests
```

## Commands

| Command | Description |
|---------|-------------|
| `discover` | Find tests without running |
| `test` | Run tests |
| `--ci` | CI mode (non-interactive) |
| `--junit-output` | Generate JUnit XML |
| `-v` | Verbose output |
| `-r <path>` | Test root directory |

## Architecture

```
test-runner/
├── dx-py-core/       # Test types, results
├── dx-py-discovery/  # Test discovery
├── dx-py-executor/   # Test execution
├── dx-py-fixture/    # Fixture management
├── dx-py-graph/      # Dependency graph
├── dx-py-protocol/   # IPC protocol
├── dx-py-snapshot/   # Snapshot testing
└── dx-py-daemon/     # Python worker daemon
```

## Implemented Features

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
- Autouse fixtures (limited)

### Output Formats
- Console (default)
- JUnit XML
- JSON

## Known Limitations

- Fixtures have limited support
- Parametrized tests have basic support
- Some pytest plugins not supported
- Watch mode is experimental

## Test Coverage

~150+ tests covering:
- Test discovery
- Test execution
- Worker communication
- Result reporting
- Crash handling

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
