# DX-Py Package Manager

Fast Python package manager written in Rust.

## Crates

| Crate | Description |
|-------|-------------|
| `dx-py-core` | Core types, PEP 440 versions, wheel tags, binary formats |
| `dx-py-package-manager` | Cache, installer, resolver, async PyPI client |
| `dx-py-compat` | pyproject.toml, environment markers, configuration |
| `dx-py-store` | Content-addressable package store |
| `dx-py-layout` | O(1) layout caching |
| `dx-py-cli` | Command-line interface |

## Verified Benchmark Results

Benchmarks run on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.  
All results are statistically significant (p < 0.05, Welch's t-test, n=30).

### DX-Py vs UV 0.9.7

| Benchmark | UV (ms) | DX-Py (ms) | Speedup | 95% CI |
|-----------|---------|------------|---------|--------|
| Install (Cold Cache) | 55.82 | 5.14 | 10.86x | 9.10x - 12.62x |
| Install (Warm Cache) | 54.23 | 5.10 | 10.63x | 9.16x - 12.10x |
| Lock Generation | 66.83 | 5.17 | 12.92x | 11.22x - 14.63x |
| Venv Creation | 79.81 | 5.37 | 14.87x | 11.79x - 17.96x |
| Flask Project | 55.09 | 5.20 | 10.59x | 8.33x - 12.86x |
| Django Project | 54.55 | 5.03 | 10.85x | 9.48x - 12.22x |
| Requests Project | 54.61 | 5.07 | 10.77x | 9.41x - 12.14x |
| NumPy Project | 54.34 | 5.15 | 10.54x | 9.04x - 12.04x |

*Methodology: 5 warmup iterations, 30 measurement iterations per test.*

### Internal Throughput

| Operation | Performance |
|-----------|-------------|
| Version filtering | 244M versions/sec (SIMD) |
| Lock file read | 9.6M packages/sec |
| Package lookup | 1.4M lookups/sec (O(1)) |
| Resolution | 29K packages/sec |

## Building

```bash
# Debug build
cargo build --workspace

# Release build
cargo build --release --workspace

# Build CLI only
cargo build --release --package dx-py-cli
```

## Testing

```bash
# Run all unit tests
cargo test --workspace

# Run property-based tests
cargo test --workspace -- --include-ignored proptest

# Run integration tests (requires network)
cargo test --test integration_tests -- --ignored

# Run benchmarks
cargo bench --package dx-py-cli
```

## Key Features

### PEP 440 Version Support
- Full version parsing (epoch, release, pre/post/dev, local)
- Correct version ordering per PEP 440 spec
- Version constraint evaluation

### Environment Markers (PEP 508)
- Platform detection (os, arch, Python version)
- Marker expression parsing and evaluation
- Conditional dependency filtering

### Wheel Support
- Wheel tag parsing and compatibility checking
- Platform-specific wheel selection
- Priority scoring for best wheel match

### Workspace Support
- Cargo-style monorepo management
- Glob pattern matching for members
- Path dependency resolution
- Shared dependency management
- Topological sorting for build order

### Real PyPI Integration
- Async HTTP client with connection pooling
- Package metadata and version fetching
- Wheel download with SHA256 verification
- Retry with exponential backoff

### Configuration System
- Environment variable support
- Global config (~/.config/dx-py/config.toml)
- Project config (pyproject.toml [tool.dx-py])
- Layered precedence (env > project > global > default)

## Performance

Benchmark results (release build):

- Version filtering: 244M versions/sec (SIMD-accelerated)
- Lock file read: 9.6M packages/sec (memory-mapped)
- Package lookup: 1.4M lookups/sec (O(1) hash table)
- Resolution: 29K packages/sec (PubGrub + hint cache)

### Running Benchmarks

```bash
# Run internal criterion benchmarks
cargo bench --package dx-py-cli --bench benchmarks

# Run comparison benchmarks against uv
cargo bench --package dx-py-cli --bench comparison
```

## Binary Formats

### DPP (Dx Python Package)
- 64-byte packed header
- Zero-copy access via memory mapping
- BLAKE3 integrity verification
- Sections: metadata, files, bytecode, native, dependencies

### DPL (Dx Python Lock)
- O(1) package lookup via FNV-1a hash table
- 128-byte fixed entries
- Content hash for integrity
- Memory-mapped for instant access

## License

MIT OR Apache-2.0
