# DX-Py

A Python toolchain written in Rust, focused on correctness and developer experience.

[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)]()
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange)]()

## Status: In Development

DX-Py is actively being developed. While not yet production-ready for all use cases, significant progress has been made on core features.

## Overview

DX-Py provides:

- **Runtime** — Python interpreter with bytecode compilation
- **Package Manager** — Dependency resolution and installation
- **Test Runner** — Test discovery and execution
- **Benchmarks** — Comparison framework with output validation

## Installation

```bash
# Build from source
git clone https://github.com/example/dx-py
cd dx-py

# Build all components
cargo build --release

# Binaries available at:
# - runtime/target/release/dx-py
# - package-manager/target/release/dx-py
# - test-runner/target/release/dx-py
```

## Quick Start

### Runtime

```bash
# Execute expressions
dx-py -c "1 + 2 * 3"
# Output: 7

# Run REPL
dx-py -i

# Show runtime info
dx-py info
```

### Package Manager

```bash
# Add dependencies
dx-py add requests numpy

# Add dev dependencies
dx-py add --dev pytest
```

### Test Runner

```bash
# Discover tests
dx-py discover -r ./tests

# Run tests
dx-py test -r ./tests
```

## Implemented Features

### Runtime
- Bytecode compiler and interpreter
- String methods (upper, lower, split, join, replace, find, etc.)
- List methods (append, extend, insert, remove, pop, sort, etc.)
- Dict methods (keys, values, items, get, pop, update, etc.)
- List comprehensions (basic, filtered, nested)
- Exception handling (try/except/finally)
- Class system with inheritance and super()
- JSON module (dumps/loads)
- Module import caching

### Package Manager
- Add packages to pyproject.toml
- Version constraint support (==, >=, <, etc.)
- Dev dependencies (--dev flag)
- Format preservation using toml_edit

### Test Runner
- Test discovery (test_*.py files)
- Test execution via worker processes
- JSON-over-stdio worker communication
- Pass/fail/error result reporting
- Graceful crash handling

## Architecture

```
dx-py/
├── runtime/              # Python runtime
│   ├── dx-py-core/       # Object model, builtins, stdlib
│   ├── dx-py-parser/     # Python lexer and parser
│   ├── dx-py-compiler/   # AST to bytecode compiler
│   ├── dx-py-bytecode/   # Binary bytecode format
│   ├── dx-py-interpreter/# Bytecode execution
│   ├── dx-py-gc/         # Garbage collector
│   └── dx-py-cli/        # Command-line interface
│
├── package-manager/      # Package management
│   ├── dx-py-core/       # PEP 440, wheel tags
│   ├── dx-py-package-manager/  # Resolver, installer
│   ├── dx-py-compat/     # pyproject.toml, markers
│   └── dx-py-cli/        # Command-line interface
│
├── test-runner/          # Test execution
│   ├── dx-py-discovery/  # Test discovery
│   ├── dx-py-executor/   # Test execution
│   ├── dx-py-fixture/    # Fixture management
│   └── dx-py-daemon/     # Worker processes
│
├── compatibility/        # Compatibility layer
└── benchmarks/           # Benchmark framework
```

## Known Limitations

### Runtime
- Dict/set comprehensions not yet supported
- Generator expressions not yet supported
- Async/await not yet implemented
- Some stdlib modules are stubs only
- Native extension loading is experimental

### Package Manager
- Package installation from PyPI is partial
- Lock file generation is basic

### Test Runner
- Fixtures have limited support
- Some pytest plugins not supported

## Test Coverage

| Component | Tests | Status |
|-----------|-------|--------|
| Runtime | ~300+ | ✅ Passing |
| Package Manager | ~200+ | ✅ Passing |
| Test Runner | ~150+ | ✅ Passing |
| Benchmarks | ~90+ | ✅ Passing |

## Development

```bash
# Run all tests
cargo test --workspace

# Run clippy
cargo clippy --workspace

# Format code
cargo fmt --all

# Build release
cargo build --release --workspace
```

## Documentation

- [Runtime](runtime/README.md)
- [Package Manager](package-manager/README.md)
- [Test Runner](test-runner/README.md)
- [Benchmarks](benchmarks/README.md)
- [Production Readiness](PROBLEMS.md)

## License

Licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

## Contributing

Contributions welcome. Please ensure:

1. All tests pass: `cargo test --workspace`
2. No clippy warnings: `cargo clippy --workspace`
3. Code is formatted: `cargo fmt --all`
