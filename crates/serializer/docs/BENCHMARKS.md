# DX Serializer Benchmark Methodology

This document describes how to reproduce the token efficiency benchmarks for DX Serializer.

## Overview

DX Serializer benchmarks measure token efficiency across multiple LLM tokenizers by comparing the token count of JSON input against DX Serializer output.

## Prerequisites

1. **Build the CLI**:
   ```bash
   cargo build --release --package dx-cli
   ```

2. **Verify the CLI is available**:
   ```bash
   ./target/release/dx-cli --version
   ```

## Running Benchmarks

### Quick Start

```bash
# Run DX Serializer benchmark only
dx dxs benchmark essence/

# Run both DX Markdown and DX Serializer benchmarks
./scripts/benchmark.sh -v

# On Windows
scripts\benchmark.bat -v
```

### Benchmark Script Options

```bash
./scripts/benchmark.sh [OPTIONS]

Options:
  -b, --build       Build the CLI before running benchmarks
  -v, --verbose     Show detailed output
  -o, --output DIR  Output directory for results (default: .dx/benchmarks)
  -f, --format FMT  Output format: text, json, markdown (default: text)
  -h, --help        Show this help message
```

## Source Data

Benchmarks use real-world JSON files from the `essence/datasets/` directory:

| File | Description | Size |
|------|-------------|------|
| `analytics.json` | Web analytics data | ~2KB |
| `event-logs.json` | Application event logs | ~5KB |
| `github.json` | GitHub API response | ~11KB |
| `nested-config.json` | Nested configuration | ~1KB |
| `nested.json` | Deeply nested structure | ~9KB |
| `tabular.json` | Tabular data | ~5KB |

### Adding Custom Test Data

To benchmark your own data:

1. Place JSON files in `essence/datasets/`
2. Run the benchmark script
3. Results will include your files

## Tokenizers Used

The benchmark measures token counts using these tokenizers:

| Tokenizer | Models |
|-----------|--------|
| `cl100k_base` | GPT-4, GPT-3.5-turbo |
| `o200k_base` | GPT-4o, o1 |
| Claude tokenizer | Claude 3, Claude 3.5 |
| Gemini tokenizer | Gemini 1.5, Gemini 2 |

## Benchmark Process

1. **Load JSON file**: Read the source JSON file
2. **Parse JSON**: Parse into internal representation
3. **Convert to DX**: Serialize to DX LLM format
4. **Tokenize both**: Count tokens for JSON and DX using each tokenizer
5. **Calculate savings**: `(json_tokens - dx_tokens) / json_tokens * 100`

## Output Format

Benchmark results are saved to `.dx/benchmarks/` with timestamps:

```
.dx/benchmarks/
├── dxm_benchmark_20260113_120000.md   # DX Markdown results
├── dxs_benchmark_20260113_120000.md   # DX Serializer results
└── summary_20260113_120000.md         # Combined summary
```

### Sample Output

```markdown
## Summary by Model

| Model           | Avg Original | Avg DX | Avg Savings |
|-----------------|--------------|--------|-------------|
| GPT-4o          | 5,496        | 1,465  | 73.3%       |
| o1              | 5,496        | 1,465  | 73.3%       |
| Claude Sonnet 4 | 5,785        | 1,541  | 73.4%       |
| Gemini 3        | 6,281        | 1,674  | 73.3%       |
```

## Reproducing Published Results

To reproduce the results shown in the README:

```bash
# 1. Clone the repository
git clone <repository-url>
cd dx

# 2. Build the CLI
cargo build --release --package dx-cli

# 3. Run benchmarks with verbose output
./scripts/benchmark.sh -v

# 4. View results
cat .dx/benchmarks/dxs_benchmark_*.md
```

## Comparison Methodology

When comparing DX Serializer to other formats:

1. **JSON**: Standard `JSON.stringify()` output
2. **JSON compact**: `JSON.stringify()` without whitespace
3. **YAML**: Standard YAML serialization
4. **XML**: Standard XML serialization
5. **TOON**: TOON format serialization

All formats are tokenized using the same tokenizers for fair comparison.

## Performance Benchmarks

For runtime performance benchmarks (not token efficiency):

```bash
# Run Criterion benchmarks
cargo bench --package dx-serializer

# Run specific benchmark
cargo bench --package dx-serializer -- parse
cargo bench --package dx-serializer -- encode
cargo bench --package dx-serializer -- round_trip
```

### Performance Metrics

| Operation | Metric | Notes |
|-----------|--------|-------|
| Parse (LLM) | Time to parse text to DxDocument | |
| Encode (LLM) | Time to serialize DxDocument to text | |
| Parse (Machine) | Time to parse binary to DxDocument | Zero-copy |
| Encode (Machine) | Time to serialize DxDocument to binary | |
| Field Access | Time to read a field from Machine format | ~0.70ns |

## Notes

- Token counts may vary slightly between tokenizer versions
- Savings percentages are calculated per-file, then averaged
- Machine format benchmarks measure raw performance, not token efficiency
- All benchmarks run on the same hardware for consistency
