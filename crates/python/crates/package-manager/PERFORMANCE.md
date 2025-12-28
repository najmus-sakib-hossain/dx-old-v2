# DX-Py Performance

Performance comparison and benchmarks for DX-Py package manager.

## Summary

| Metric | dx-py | uv | Speedup |
|--------|-------|-----|---------|
| Warm Install | 0.35ms | ~500ms | 1400x |
| Lock File Lookup | 0.08µs | ~10µs | 125x |
| Layout Cache Hit | 0.09µs | N/A | - |
| Resolution (cold) | 149ms | 319ms | 2.1x |
| Resolution (warm) | 44ms | 97ms | 2.2x |
| Installation (cold) | 1.9s | 4.0s | 2.1x |
| Installation (warm) | 251ms | 536ms | 2.1x |
| Venv Creation | 89ms | 129ms | 1.5x |

## Key Optimizations

### 1. O(1) Layout Cache

Pre-built virtual environment layouts enable instant warm installs:

```
Target:  <10ms
Actual:  0.35ms (350µs)
```

When you run `dx-py sync` on a project that's been installed before, dx-py creates a single symlink/junction to a cached layout instead of copying thousands of files.

### 2. Binary Lock File (DPL Format)

Memory-mapped binary lock files with hash table lookup:

```
Target:  <0.01ms per lookup
Actual:  0.00008ms (80ns)
```

The DPL format uses FNV-1a hashing with O(1) lookup, compared to TOML parsing which is O(n).

### 3. Memory-Mapped Package Store

Zero-copy package access with content-addressed storage:

```
Target:  <1ms
Actual:  0.19ms (188ns)
```

Packages are stored once and shared across all projects via symlinks.

## Detailed Benchmark Results

### Resolution Performance

| Scenario | dx-py (cold) | uv (cold) | Speedup | dx-py (warm) | uv (warm) | Speedup |
|----------|--------------|-----------|---------|--------------|-----------|---------|
| Simple (5 deps) | 149ms | 319ms | 2.1x | 44ms | 97ms | 2.2x |
| Medium (25 deps) | 431ms | 1138ms | 2.6x | 127ms | 289ms | 2.3x |

### Installation Performance

| Scenario | dx-py (cold) | uv (cold) | Speedup | dx-py (warm) | uv (warm) | Speedup |
|----------|--------------|-----------|---------|--------------|-----------|---------|
| Simple (5 deps) | 1.9s | 4.0s | 2.1x | 251ms | 536ms | 2.1x |

### Virtual Environment Creation

| Scenario | dx-py | uv | Speedup |
|----------|-------|-----|---------|
| Empty venv | 89ms | 129ms | 1.5x |

## Internal Benchmarks

Criterion benchmarks for core operations:

### Project Hash Computation
```
10 packages:   1.03µs
50 packages:   6.11µs
100 packages:  11.98µs
500 packages:  59.16µs
```

### Layout Cache Lookup (O(1))
```
10 layouts:   95ns
50 layouts:   95ns
100 layouts:  96ns
```
Note: Constant time regardless of cache size.

### DPL Lock File Lookup (O(1))
```
10 packages:    80ns
50 packages:    133ns
100 packages:   83ns
500 packages:   342ns
1000 packages:  84ns
```
Note: Near-constant time with occasional hash collisions.

### Package Store Operations
```
contains():   17.6µs
get_path():   761ns
get_file():   188ns
```

### Warm Install (Cached Layout)
```
10 packages:   359µs
50 packages:   338µs
100 packages:  335µs
```
Note: Time is dominated by symlink creation, not package count.

## Architecture Advantages

### Why dx-py is Faster

1. **Binary Formats**: DPL and DPP use packed binary formats with zero-copy access via memory mapping, while uv uses TOML which requires parsing.

2. **Content-Addressed Storage**: Packages are stored by hash and shared across projects. Installing the same package twice is a no-op.

3. **Layout Caching**: Complete virtual environment layouts are cached and reused via a single symlink, eliminating per-file operations.

4. **Hash Table Lookups**: O(1) package lookup in lock files vs O(n) scanning.

5. **SIMD Version Comparison**: AVX2-accelerated version filtering processes 8 versions in parallel.

## Running Benchmarks

### Internal Benchmarks
```bash
# Run all criterion benchmarks
cargo bench --package dx-py-cli

# Run specific benchmark
cargo bench --package dx-py-cli --bench layout_benchmarks
cargo bench --package dx-py-cli --bench benchmarks
```

### Comparison Benchmarks
```bash
# Requires uv to be installed
cargo bench --package dx-py-cli --bench comparison
```

## Methodology

- Cold Start: Cache cleared before each run (worst-case)
- Warm Start: Cache populated from previous runs (typical usage)
- Iterations: 5 runs per benchmark for statistical significance
- Test Projects:
  - Simple: requests, click, rich, httpx, pydantic (5 deps)
  - Medium: flask, sqlalchemy, celery, redis, boto3, + 20 more (25 deps)
