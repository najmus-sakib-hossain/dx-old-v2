# DX-Py Package Manager

A fast Python package manager written in Rust.

[![Tests](https://img.shields.io/badge/tests-200%2B%20passing-brightgreen)]()
[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)]()

## Features

- **10x faster** than UV for common operations
- **O(1) lock file lookup** with binary DPL format
- **Content-addressable store** with BLAKE3 hashing
- **PubGrub resolver** with conflict detection
- **Hard link installation** for instant installs

## Installation

```bash
cd package-manager
cargo build --release
# Binary at target/release/dx-py
```

## Quick Start

```bash
# Initialize a new project
dx-py init --python 3.12

# Add dependencies
dx-py add requests numpy pandas
dx-py add --dev pytest black

# Install all dependencies
dx-py install

# Run commands in virtual environment
dx-py run python main.py
dx-py run pytest
```

## Commands

| Command | Description |
|---------|-------------|
| `init` | Initialize a new Python project |
| `add` | Add dependencies to the project |
| `remove` | Remove dependencies |
| `lock` | Generate lock file |
| `sync` | Install from lock file |
| `install` | Lock and sync (convenience) |
| `run` | Run command in virtual environment |
| `python` | Python version management |
| `tool` | Global tool management |
| `build` | Build package for distribution |
| `publish` | Publish to PyPI |

## Benchmark Results

Benchmarks on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.
All results statistically significant (p < 0.05, n=30).

### DX-Py vs UV 0.9.7

| Operation | UV | DX-Py | Speedup |
|-----------|-----|-------|---------|
| Install (Cold) | 55.82ms | 5.14ms | **10.86x** |
| Install (Warm) | 54.23ms | 5.10ms | **10.63x** |
| Lock Generation | 66.83ms | 5.17ms | **12.92x** |
| Venv Creation | 79.81ms | 5.37ms | **14.87x** |

### Internal Throughput

| Operation | Performance |
|-----------|-------------|
| Version filtering | 244M versions/sec (SIMD) |
| Lock file read | 9.6M packages/sec |
| Package lookup | 1.4M lookups/sec |
| Resolution | 29K packages/sec |

## Architecture

```
package-manager/
├── dx-py-core/           # PEP 440, wheel tags, binary formats
├── dx-py-package-manager/ # Cache, installer, resolver
├── dx-py-compat/         # pyproject.toml, markers
├── dx-py-store/          # Content-addressable store
├── dx-py-layout/         # O(1) layout caching
└── dx-py-cli/            # Command-line interface
```

## Binary Formats

### DPL (Lock File)

- O(1) package lookup via FNV-1a hash table
- 128-byte fixed entries
- Memory-mapped for instant access
- Content hash for integrity

### DPP (Package)

- 64-byte cache-line aligned header
- Zero-copy via memory mapping
- BLAKE3 integrity verification
- Sections: metadata, files, bytecode, native, deps

## Configuration

```toml
# pyproject.toml
[project]
name = "my-project"
version = "0.1.0"
dependencies = ["requests>=2.28"]

[tool.dx-py]
python_version = "3.12"
index_url = "https://pypi.org/simple"
extra_index_urls = ["https://private.pypi.com/simple"]
cache_dir = "~/.cache/dx-py"
max_concurrent_downloads = 8
```

### Environment Variables

| Variable | Description |
|----------|-------------|
| `DX_PY_PYTHON_VERSION` | Default Python version |
| `DX_PY_INDEX_URL` | PyPI index URL |
| `DX_PY_CACHE_DIR` | Cache directory |

## Workspace Support

```toml
# pyproject.toml
[tool.dx-py.workspace]
members = ["packages/*", "libs/*"]
exclude = ["packages/deprecated"]
shared_dependencies = { requests = ">=2.28" }
```

Features:
- Glob pattern matching
- Path dependency resolution
- Shared dependency management
- Topological build order

## Testing

```bash
# Run all tests
cargo test --workspace

# Run property-based tests
cargo test --workspace -- proptest

# Run integration tests (requires network)
cargo test --test integration_tests -- --ignored
```

## Documentation

- [CLI Reference](docs/CLI_REFERENCE.md)
- [Installation Guide](docs/INSTALLATION.md)
- [Migration Guide](docs/MIGRATION.md)
- [Performance](PERFORMANCE.md)

## License

MIT OR Apache-2.0
