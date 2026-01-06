# dx-check Benchmark Methodology

This document describes the benchmark methodology used to measure dx-check performance.

## Running Benchmarks

```bash
# Run all benchmarks
cargo bench -p dx-check

# Run specific benchmark group
cargo bench -p dx-check -- simd_scanner

# Generate HTML report
cargo bench -p dx-check -- --save-baseline main
```

## Benchmark Categories

### 1. Parse and Lint (`parse_and_lint`)

Measures the time to parse and lint a single file.

- **parse_and_lint_simple**: Clean JavaScript code (~1KB)
- **parse_and_lint_with_issues**: Code with lint violations

### 2. SIMD Scanner (`simd_scanner`)

Measures the performance of the SIMD-accelerated pattern scanner.

- **scan_large_file**: Scanning a large file (~100KB)
- **has_any_match_clean**: Quick rejection of clean code
- **has_any_match_with_issues**: Detection of patterns in code with issues

### 3. Scaling (`scaling`)

Measures how performance scales with file size.

- Tests files from 1x to 1000x the base sample size
- Reports throughput in bytes/second

### 4. Single File Check (`single_file_check`)

Measures check time for different file types.

- **javascript**: Plain JavaScript files
- **typescript**: TypeScript files with type annotations
- **jsx**: React JSX files

### 5. Multi-File Check (`multi_file_check`)

Measures check time for multiple files.

- Tests with 5, 10, 25, and 50 files
- Includes parallel processing overhead

### 6. Rule Loading (`rule_loading`)

Measures initialization overhead.

- **create_registry**: Time to create rule registry
- **create_checker**: Time to create checker instance

### 7. Configuration Parsing (`config_parsing`)

Measures configuration handling overhead.

- **default_config**: Creating default configuration
- **parse_toml**: Parsing TOML configuration file

### 8. Diagnostics (`diagnostics`)

Measures diagnostic creation overhead.

- **create_diagnostic**: Direct diagnostic creation
- **builder_pattern**: Using DiagnosticBuilder
- **diagnostic_with_fix**: Diagnostic with auto-fix

### 9. Fix Application (`fix_application`)

Measures fix application performance.

- **single_fix**: Applying a single fix to source code

## Test Environment

For reproducible results, benchmarks should be run on:

- **CPU**: Modern x86_64 with AVX2 support (for SIMD benchmarks)
- **Memory**: At least 8GB RAM
- **OS**: Linux, macOS, or Windows
- **Rust**: Latest stable version

## Comparison Methodology

When comparing against other tools (ESLint, Biome):

1. **Same codebase**: Use identical source files
2. **Same rules**: Enable equivalent rules in each tool
3. **Cold start**: Measure first run (no caching)
4. **Warm start**: Measure subsequent runs (with caching)
5. **Multiple runs**: Average over 10+ runs

### ESLint Comparison

```bash
# ESLint benchmark
time npx eslint src/ --ext .js,.ts,.jsx,.tsx

# dx-check benchmark
time dx-check check src/
```

### Biome Comparison

```bash
# Biome benchmark
time npx @biomejs/biome check src/

# dx-check benchmark
time dx-check check src/
```

## Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| Single file check | <5ms | For files under 10KB |
| Files per second | >50,000 | With parallel processing |
| Memory usage | <100MB | For million-line codebases |
| Startup time | <50ms | Including rule loading |

## Interpreting Results

### Throughput

Higher is better. Measured in:
- **bytes/second**: For file processing
- **files/second**: For multi-file operations

### Latency

Lower is better. Measured in:
- **microseconds (µs)**: For single operations
- **milliseconds (ms)**: For file operations

### Memory

Lower is better. Measured in:
- **bytes**: For data structures
- **MB**: For overall memory usage

## Continuous Benchmarking

Benchmarks are run on every PR to detect performance regressions:

1. **Baseline**: Benchmarks from `main` branch
2. **PR**: Benchmarks from PR branch
3. **Comparison**: Report any regressions >5%

## Known Limitations

1. **SIMD availability**: SIMD benchmarks require AVX2 support
2. **Disk I/O**: Multi-file benchmarks include disk I/O overhead
3. **Parallelism**: Results vary based on CPU core count
4. **Caching**: Warm benchmarks depend on OS file cache

## Contributing

To add new benchmarks:

1. Add benchmark function to `benches/lint_benchmark.rs`
2. Add to appropriate benchmark group
3. Document in this file
4. Run and verify results
