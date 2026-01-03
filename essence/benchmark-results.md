# DX Serializer Complete Benchmark

Comprehensive benchmark matching TOON's methodology with real-world datasets.

## Benchmark Summary

| Metric | Value |
|--------|-------|
| Datasets | 6 |
| Questions Generated | 87 |
| Formats Compared | 7 (JSON, JSON compact, YAML, XML, CSV, TOON, DSR) |

## Token Efficiency

### Mixed-Structure Track

```
🛒 E-commerce orders with nested structures  ┊  Tabular: 33%
   │
   TOON                ██████████░░░░░░░░░░     4,424 tokens
   DX Serializer       ██████░░░░░░░░░░░░░░     2,484 tokens   (-43.9% vs TOON)
   ├─ vs JSON          ( −49.3%)                8,728 tokens
   ├─ vs JSON compact  ( −12.6%)                5,063 tokens
   ├─ vs YAML          ( −43.8%)                7,874 tokens
   └─ vs XML           ( −52.2%)                9,251 tokens

🧾 Semi-uniform event logs  ┊  Tabular: 50%
   │
   TOON                ██████████████░░░░░░     3,579 tokens
   DX Serializer       ███████░░░░░░░░░░░░░     1,775 tokens   (-50.4% vs TOON)
   ├─ vs JSON          ( −28.1%)                4,980 tokens
   ├─ vs JSON compact  (  +2.0%)                3,508 tokens
   ├─ vs YAML          ( −18.9%)                4,413 tokens
   └─ vs XML           ( −37.8%)                5,754 tokens

🧩 Deeply nested configuration  ┊  Tabular: 0%
   │
   TOON                ███████████░░░░░░░░░       409 tokens
   DX Serializer       ████████░░░░░░░░░░░░       286 tokens   (-30.1% vs TOON)
   ├─ vs JSON          ( −43.1%)                  719 tokens
   ├─ vs JSON compact  (  +6.0%)                  386 tokens
   ├─ vs YAML          ( −23.6%)                  535 tokens
   └─ vs XML           ( −55.7%)                  923 tokens

──────────────────────────────────── Total ────────────────────────────────────
   TOON                ████████████░░░░░░░░     8,412 tokens
   DX Serializer       ██████░░░░░░░░░░░░░░     4,545 tokens   (-46.0% vs TOON)
```

### Flat-Only Track

```
👥 Uniform employee records  ┊  Tabular: 100%
   │
   CSV                 ███████████████████░     1,696 tokens
   TOON                ███████░░░░░░░░░░░░░     1,750 tokens   (+3.2% vs CSV)
   DX Serializer       ██████░░░░░░░░░░░░░░     1,700 tokens   (-2.9% vs TOON)
   ├─ vs JSON          ( −66.7%)                5,263 tokens
   ├─ vs JSON compact  ( −51.5%)                3,611 tokens
   ├─ vs YAML          ( −61.4%)                4,535 tokens
   └─ vs XML           ( −72.4%)                6,343 tokens

📈 Time-series analytics data  ┊  Tabular: 100%
   │
   CSV                 ███████████████████░       545 tokens
   TOON                █████░░░░░░░░░░░░░░░       578 tokens   (+6.1% vs CSV)
   DX Serializer       █████░░░░░░░░░░░░░░░       548 tokens   (-5.2% vs TOON)
   ├─ vs JSON          ( −75.7%)                2,383 tokens
   ├─ vs JSON compact  ( −61.7%)                1,511 tokens
   ├─ vs YAML          ( −71.4%)                2,020 tokens
   └─ vs XML           ( −80.7%)                2,988 tokens

⭐ Top 100 GitHub repositories  ┊  Tabular: 100%
   │
   CSV                 ████████████████████     5,196 tokens
   TOON                ██████████░░░░░░░░░░     5,251 tokens   (+1.1% vs CSV)
   DX Serializer       ██████████░░░░░░░░░░     5,201 tokens   (-1.0% vs TOON)
   ├─ vs JSON          ( −51.3%)               10,790 tokens
   ├─ vs JSON compact  ( −37.0%)                8,338 tokens
   ├─ vs YAML          ( −47.1%)                9,933 tokens
   └─ vs XML           ( −57.4%)               12,315 tokens

──────────────────────────────────── Total ────────────────────────────────────
   CSV                 ████████████████████     7,437 tokens
   TOON                ████████████████████     7,579 tokens   (+1.9% vs CSV)
   DX Serializer       ████████████████████     7,449 tokens   (-1.7% vs TOON)
```

## Overall Token Comparison

| Format | Total Tokens | vs JSON | vs TOON |
|--------|-------------|---------|---------|
| JSON | 32,863 | — | +105.5% |
| JSON compact | 22,417 | −31.8% | +40.2% |
| YAML | 29,310 | −10.8% | +83.3% |
| XML | 37,574 | +14.3% | +135.0% |
| **TOON** | **15,991** | **−51.3%** | — |
| **DX Serializer** | **11,994** | **−63.5%** | **-25.0%** |

## Key Findings

✅ **DX Serializer saves 25.0% more tokens than TOON** across all datasets
✅ Both formats significantly outperform JSON (−63.5% for DSR, −51.3% for TOON)

## Question Catalog

Generated 87 questions for accuracy testing:

### By Question Type

| Type | Count | Percentage |
|------|-------|------------|
| field-retrieval | 40 | 46.0% |
| aggregation | 26 | 29.9% |
| filtering | 14 | 16.1% |
| structure-awareness | 7 | 8.0% |

### By Dataset

| Dataset | Count |
|---------|-------|
| tabular | 24 |
| nested | 17 |
| github | 15 |
| analytics | 12 |
| nested-config | 10 |
| event-logs | 9 |

### Sample Questions

<details>
<summary><strong>Show sample questions</strong></summary>

- **field-retrieval** (tabular): "What is the salary of Susan Miller?" → `111411`
- **field-retrieval** (tabular): "What department does Susan Miller work in?" → `Engineering`
- **field-retrieval** (tabular): "What is the email address of Susan Miller?" → `susan.miller@example.com`
- **field-retrieval** (tabular): "What is the salary of William Moore?" → `130989`
- **field-retrieval** (tabular): "What department does William Moore work in?" → `Marketing`
- **field-retrieval** (tabular): "What is the email address of William Moore?" → `william.moore@example.com`
- **aggregation** (tabular): "How many employees work in Engineering?" → `17`
- **aggregation** (tabular): "How many employees work in Sales?" → `17`
- **aggregation** (tabular): "How many employees work in Marketing?" → `17`
- **aggregation** (tabular): "How many employees have a salary greater than 60000?" → `85`
- **aggregation** (tabular): "How many employees have a salary greater than 80000?" → `65`
- **aggregation** (tabular): "How many employees have a salary greater than 100000?" → `46`
- **aggregation** (tabular): "How many employees are in the dataset?" → `100`
- **aggregation** (tabular): "What is the average salary across all employees?" → `95921`
- **aggregation** (tabular): "How many employees are active?" → `82`
- **filtering** (tabular): "How many employees in Engineering have a salary greater than 80000?" → `10`
- **filtering** (tabular): "How many employees in Sales have a salary greater than 80000?" → `8`
- **filtering** (tabular): "How many employees in Marketing have a salary greater than 80000?" → `11`
- **filtering** (tabular): "How many active employees have more than 5 years of experience?" → `64`
- **filtering** (tabular): "How many active employees have more than 10 years of experience?" → `52`

</details>

## Dataset Catalog

| Dataset | Rows | Structure | CSV Support | Tabular Eligibility |
|---------|------|-----------|-------------|---------------------|
| Uniform employee records | 100 | tabular | ✓ | 100% |
| E-commerce orders with nested structures | 50 | nested | ✗ | 33% |
| Time-series analytics data | 60 | analytics | ✓ | 100% |
| Top 100 GitHub repositories | 100 | github | ✓ | 100% |
| Semi-uniform event logs | 75 | event-logs | ✗ | 50% |
| Deeply nested configuration | 1 | nested-config | ✗ | 0% |
