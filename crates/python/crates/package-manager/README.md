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

### DX-Py vs UV

| Operation | dx-py (cold) | uv (cold) | Speedup | dx-py (warm) | uv (warm) | Speedup |
|-----------|--------------|-----------|---------|--------------|-----------|---------|
| Resolution (5 deps) | 149ms | 319ms | 2.1x | 44ms | 97ms | 2.2x |
| Resolution (25 deps) | 431ms | 1138ms | 2.6x | 127ms | 289ms | 2.3x |
| Installation (5 deps) | 1.9s | 4.0s | 2.1x | 251ms | 536ms | 2.1x |
| Venv Creation | 89ms | 129ms | 1.5x | 89ms | 129ms | 1.5x |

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

### Comparison vs uv

| Operation | Scenario | dx-py (cold) | uv (cold) | Speedup | dx-py (warm) | uv (warm) | Speedup |
|-----------|----------|--------------|-----------|---------|--------------|-----------|---------|
| Resolution | Simple (5 deps) | 149ms | 319ms | 2.1x | 44ms | 97ms | 2.2x |
| Resolution | Medium (25 deps) | 431ms | 1138ms | 2.6x | 127ms | 289ms | 2.3x |
| Installation | Simple (5 deps) | 1.9s | 4.0s | 2.1x | 251ms | 536ms | 2.1x |
| Venv Creation | Empty | 89ms | 129ms | 1.5x | 89ms | 129ms | 1.5x |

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
