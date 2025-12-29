# DX-Py: High-Performance Python Toolchain

DX-Py is a complete Python toolchain written in Rust, including a high-performance runtime, package manager, and test runner.

## Verified Benchmark Results

Benchmarks run on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.  
All results are statistically significant (p < 0.05, Welch's t-test, n=30).

### Runtime Performance: DX-Py vs CPython 3.14.0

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

*Benchmark methodology: 5 warmup iterations, 30 measurement iterations per test.*

### Package Manager Performance: DX-Py vs UV

| Operation | dx-py | uv | Speedup |
|-----------|-------|-----|---------|
| Resolution (cold) | 149ms | 319ms | 2.1x |
| Resolution (warm) | 44ms | 97ms | 2.2x |
| Installation (cold) | 1.9s | 4.0s | 2.1x |
| Installation (warm) | 251ms | 536ms | 2.1x |
| Venv Creation | 89ms | 129ms | 1.5x |

See [crates/benchmarks/CURRENT_BENCHMARK.md](crates/benchmarks/CURRENT_BENCHMARK.md) for full benchmark details.

## Components

- **Runtime** (`crates/runtime/`): High-performance Python interpreter with JIT compilation
- **Package Manager** (`crates/package-manager/`): Fast dependency resolution and installation
- **Test Runner** (`crates/test-runner/`): Parallel test discovery and execution
- **Benchmarks** (`crates/benchmarks/`): Comparative benchmark framework

## Quick Start

```bash
# Build the runtime
cd crates/runtime
cargo build --release

# Run Python code
./target/release/dx-py -c "print('Hello, DX-Py!')"

# Run a Python file
./target/release/dx-py script.py

# Enable JIT compilation
./target/release/dx-py --jit script.py
```

## Performance Comparison

DX-Py is benchmarked against [uv](https://github.com/astral-sh/uv), Astral's fast Python package manager.

| Operation | Scenario | dx-py (cold) | uv (cold) | Speedup | dx-py (warm) | uv (warm) | Speedup |
|-----------|----------|--------------|-----------|---------|--------------|-----------|---------|
| Resolution | Simple (5 deps) | 149ms | 319ms | 2.1x | 44ms | 97ms | 2.2x |
| Resolution | Medium (25 deps) | 431ms | 1138ms | 2.6x | 127ms | 289ms | 2.3x |
| Installation | Simple (5 deps) | 1.9s | 4.0s | 2.1x | 251ms | 536ms | 2.1x |
| Venv Creation | Empty | 89ms | 129ms | 1.5x | 89ms | 129ms | 1.5x |

### Why DX-Py is Fast

1. **O(1) Layout Cache**: Pre-built venv layouts enable instant warm installs via single symlink
2. **Binary Lock Files (DPL)**: Memory-mapped with FNV-1a hash table for O(1) lookup
3. **Memory-Mapped Package Store**: Zero-copy access with content-addressed deduplication
4. **SIMD Acceleration**: AVX2-optimized version comparison processes 8 versions in parallel
5. **Resolution Hint Cache**: Delta resolution for similar dependency sets
6. **Hard Link Installation**: Near-instant installs from cache

## Installation

```bash
# Build from source
cargo build --release --package dx-py-cli

# The binary will be at target/release/dx-py
```

## Usage

```bash
# Initialize a new project
dx-py init --python 3.12

# Add dependencies
dx-py add requests numpy pandas
dx-py add --dev pytest black

# Install dependencies
dx-py install

# Run commands in the virtual environment
dx-py run python main.py
dx-py run pytest

# Python version management
dx-py python install 3.12.0
dx-py python pin 3.12.0
dx-py python list

# Global tool management (pipx replacement)
dx-py tool install black
dx-py tool run ruff check .

# Build and publish
dx-py build
dx-py publish --token $PYPI_TOKEN

# Generate shell completions
dx-py completions bash > ~/.bash_completion.d/dx-py
dx-py completions zsh > ~/.zfunc/_dx-py
dx-py completions fish > ~/.config/fish/completions/dx-py.fish
dx-py completions powershell > dx-py.ps1
```

## Architecture

DX-Py consists of multiple crates organized by functionality:

```
crates/
├── package-manager/          # Package management
│   ├── dx-py-core/           # Core types, binary formats, SIMD operations
│   ├── dx-py-package-manager/ # Cache, installer, resolver, PyPI client
│   ├── dx-py-compat/         # pyproject.toml, markers, configuration
│   ├── dx-py-store/          # Content-addressable package store
│   ├── dx-py-layout/         # O(1) layout caching
│   └── dx-py-cli/            # Command-line interface
├── project-manager/          # Python/venv/workspace management
├── compability/              # Runtime compatibility layer
├── runtime/                  # High-performance Python runtime
└── test-runner/              # Fast test discovery and execution
```

### Workspace Support

DX-Py supports Cargo-style monorepo workspaces:

```toml
# pyproject.toml
[tool.dx-py.workspace]
members = ["packages/*", "libs/*"]
exclude = ["packages/deprecated"]
shared_dependencies = { requests = ">=2.28" }
```

Features:
- Glob pattern matching for workspace members
- Path dependency resolution between members
- Shared dependency management across workspace
- Topological sorting for build order
- Editable/development mode installation

### Path Dependencies

Reference local packages using PEP 508 syntax or tool.dx-py configuration:

```toml
# PEP 508 style
[project]
dependencies = ["my-lib @ file://../my-lib"]

# Or dx-py style
[tool.dx-py.dependencies]
my-lib = { path = "../my-lib", editable = true }
```

### Binary Formats

**DPP (Dx Python Package)** - 64-byte header:
- Magic number, protocol version, flags
- Section offsets: metadata, files, bytecode, native, deps
- BLAKE3 integrity hash

**DPL (Dx Python Lock)** - O(1) lookup lock file:
- Hash table for instant package lookup
- 128-byte fixed entries with name, version, source hash
- Content hash for integrity verification

### Key Features

- **PubGrub-based Resolver**: Conflict detection with clear error messages
- **Hard Link Installation**: Near-instant installs from cache
- **Workspace Support**: Cargo-style monorepo management
- **Cached Venv Skeletons**: Fast virtual environment creation
- **PyPI Integration**: Parallel downloads with connection pooling
- **Environment Markers**: Full PEP 508 marker evaluation
- **Path Dependencies**: Local package references with editable mode
- **Configuration Layering**: env > project > global > default precedence

## Configuration

DX-Py supports layered configuration:

```toml
# ~/.config/dx-py/config.toml (global)
# or pyproject.toml [tool.dx-py] (project)

[tool.dx-py]
python_version = "3.12"
index_url = "https://pypi.org/simple"
extra_index_urls = ["https://my-private-pypi.com/simple"]
cache_dir = "~/.cache/dx-py"
max_concurrent_downloads = 8
```

Environment variables override config files:
- `DX_PY_PYTHON_VERSION`
- `DX_PY_INDEX_URL`
- `DX_PY_CACHE_DIR`

## Testing

```bash
# Run all tests
cargo test --workspace

# Run benchmarks
cargo bench --package dx-py-cli
```

## Comparison with uv

| Feature | dx-py | uv |
|---------|-------|-----|
| Binary lock format | DPL (O(1) lookup) | TOML |
| Binary package format | DPP (zero-copy) | Wheel |
| SIMD version comparison | AVX2 | No |
| Resolution hint cache | Delta resolution | No |
| Memory-mapped files | Yes | Yes |
| Content-addressable cache | BLAKE3 | Yes |

## License

MIT OR Apache-2.0

## Contributing

Contributions are welcome. Please ensure all tests pass before submitting PRs:

```bash
cargo test --workspace
cargo clippy --workspace
cargo fmt --check
```
