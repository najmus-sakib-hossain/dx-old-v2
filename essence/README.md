# DX Serializer LLM Format Benchmarks

Token efficiency benchmarks comparing DX Serializer (.dsr) against TOON and other formats using TOON's methodology and datasets.

## Benchmark Methodology

- **Token counting:** Character-based approximation (~4 chars/token, matching `o200k_base`)
- **Datasets:** Same 6 real-world datasets used by TOON benchmarks
- **Data source:** GitHub repos from `integrations/toon/benchmarks/data/github-repos.json`

## Token Efficiency Results

Tested on 6 datasets (386 total records):

| Format | Tokens | vs JSON | vs TOON |
|--------|--------|---------|---------|
| JSON | 32,863 | — | +105.5% |
| JSON compact | 22,417 | −31.8% | +40.2% |
| YAML | 29,310 | −10.8% | +83.3% |
| XML | 37,574 | +14.3% | +135.0% |
| TOON | 15,991 | −51.3% | — |
| DX Serializer | 11,989 | −63.5% | −25.0% |

### By Dataset

| Dataset | Rows | TOON | DSR | Difference |
|---------|------|------|-----|------------|
| Uniform employee records | 100 | 1,750 | 1,699 | −2.9% |
| E-commerce orders (nested) | 50 | 4,424 | 2,483 | −43.9% |
| Time-series analytics | 60 | 578 | 548 | −5.2% |
| GitHub repositories | 100 | 5,251 | 5,200 | −1.0% |
| Semi-uniform event logs | 75 | 3,579 | 1,775 | −50.4% |
| Deeply nested config | 1 | 409 | 284 | −30.6% |

### By Structure Type

| Track | TOON | DSR | Difference |
|-------|------|-----|------------|
| Mixed-structure (nested/semi-uniform) | 8,412 | 4,542 | −46.0% |
| Flat-only (tabular) | 7,579 | 7,447 | −1.7% |

## Running Benchmarks

```bash
node benchmark-complete.js   # Full benchmark with questions
node benchmark-full.js       # Token efficiency only
```

## Format Comparison

### TOON
```
metrics[2]{date,views,clicks,conversions,revenue,bounceRate}:
  2025-01-01,6621,265,29,8669.84,0.57
  2025-01-02,6693,201,28,6350.68,0.63
```

### DX Serializer
```
metrics:2(date,views,clicks,conversions,revenue,bounceRate)[
2025-01-01,6621,265,29,8669.84,0.57
2025-01-02,6693,201,28,6350.68,0.63]
```

### JSON
```json
{"metrics":[{"date":"2025-01-01","views":6621,"clicks":265,"conversions":29,"revenue":8669.84,"bounceRate":0.57},{"date":"2025-01-02","views":6693,"clicks":201,"conversions":28,"revenue":6350.68,"bounceRate":0.63}]}
```

## Files

```
essence/
├── benchmark-complete.js     # Full benchmark script
├── benchmark-results.md      # Detailed results
├── questions.json            # 87 questions for accuracy testing
└── datasets/                 # Generated files (.dsr, .toon, .json)
```

## Datasets

| Dataset | Records | Structure | Source |
|---------|---------|-----------|--------|
| Employee records | 100 | Uniform tabular | Generated (seeded) |
| E-commerce orders | 50 | Nested objects | Generated (seeded) |
| Analytics metrics | 60 | Uniform tabular | Generated (seeded) |
| GitHub repositories | 100 | Uniform tabular | TOON benchmark data |
| Event logs | 75 | Semi-uniform | Generated (seeded) |
| Nested config | 1 | Deep nesting | Generated (seeded) |
