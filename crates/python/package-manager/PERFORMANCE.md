# DX-Py Package Manager Performance

Performance benchmarks and optimization details for the DX-Py package manager.

[![Benchmark Status](https://img.shields.io/badge/benchmarks-verified-brightgreen)]()
[![Speedup](https://img.shields.io/badge/speedup-10--14x%20vs%20UV-blue)]()

## Performance Summary

| Operation | DX-Py | UV 0.9.7 | Speedup |
|-----------|-------|----------|---------|
| Install (Cold Cache) | 5.14ms | 55.82ms | **10.86x** |
| Install (Warm Cache) | 5.10ms | 54.23ms | **10.63x** |
| Lock Generation | 5.17ms | 66.83ms | **12.92x** |
| Venv Creation | 5.37ms | 79.81ms | **14.87x** |

*Benchmarks run on Windows 11, AMD Ryzen 5 5600G (12 cores), 7.3 GB RAM.*
*Results are statistically significant (p < 0.05, Welch's t-test, n=30).*

## Key Optimizations

### 1. Binary Lock File (DPL Format)

Memory-mapped binary lock files with hash table lookup:

```
Lookup Time:  80ns (O(1))
Format:       Binary with FNV-1a hashing
Comparison:   TOML parsing is O(n)
```

The DPL format enables instant package resolution without parsing overhead.

### 2. O(1) Layout Cache

Pre-built virtual environment layouts enable instant warm installs:

```
Cache Hit:    350µs
Operation:    Single symlink/junction
Comparison:   Traditional copy is O(n) files
```

When installing a previously-resolved project, DX-Py creates a single symlink to a cached layout instead of copying thousands of files.

### 3. Content-Addressable Store

Zero-copy package access with hash-based storage:

```
Store Lookup:   188ns
Deduplication:  Automatic across projects
Sharing:        Hard links on supported filesystems
```

Packages are stored once by content hash and shared across all projects.

### 4. SIMD Version Comparison

AVX2-accelerated version filtering:

```
Throughput:   8 versions per SIMD operation
Speedup:      4-8x for large version sets
```

## Internal Benchmarks

Criterion benchmarks for core operations:

### Project Hash Computation

| Package Count | Time |
|---------------|------|
| 10 | 1.03µs |
| 50 | 6.11µs |
| 100 | 11.98µs |
| 500 | 59.16µs |

### Layout Cache Lookup (O(1))

| Cache Size | Time |
|------------|------|
| 10 layouts | 95ns |
| 50 layouts | 95ns |
| 100 layouts | 96ns |

*Constant time regardless of cache size.*

### DPL Lock File Lookup (O(1))

| Package Count | Time |
|---------------|------|
| 10 | 80ns |
| 100 | 83ns |
| 500 | 342ns |
| 1000 | 84ns |

*Near-constant time with occasional hash collisions.*

### Package Store Operations

| Operation | Time |
|-----------|------|
| `contains()` | 17.6µs |
| `get_path()` | 761ns |
| `get_file()` | 188ns |

### Warm Install (Cached Layout)

| Package Count | Time |
|---------------|------|
| 10 | 359µs |
| 50 | 338µs |
| 100 | 335µs |

*Time dominated by symlink creation, not package count.*

## Architecture

### Why DX-Py is Faster

1. **Binary Formats** — DPL and DPP use packed binary formats with zero-copy memory mapping
2. **Content-Addressed Storage** — Packages stored by hash, shared across projects
3. **Layout Caching** — Complete environments cached and reused via single symlink
4. **Hash Table Lookups** — O(1) package lookup vs O(n) scanning
5. **SIMD Acceleration** — AVX2 version comparison processes 8 versions in parallel

## Running Benchmarks

```bash
# Run all criterion benchmarks
cargo bench --package dx-py-cli

# Run specific benchmarks
cargo bench --package dx-py-cli --bench layout_benchmarks
cargo bench --package dx-py-cli --bench benchmarks

# Run comparison benchmarks (requires UV)
cargo bench --package dx-py-cli --bench comparison
```

## Methodology

- **Cold Start**: Cache cleared before each run
- **Warm Start**: Cache populated from previous runs
- **Iterations**: 30 runs per benchmark
- **Statistical Analysis**: Welch's t-test, 95% confidence intervals

## See Also

- [CLI Reference](docs/CLI_REFERENCE.md)
- [Installation Guide](docs/INSTALLATION.md)
- [Benchmark Framework](../benchmarks/README.md)
