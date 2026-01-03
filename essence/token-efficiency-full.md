# DX Serializer vs TOON Token Efficiency Benchmark

Comprehensive comparison using the same real-world datasets that TOON benchmarks against.

> **DX Serializer Rules:**
> - Use commas as separators when text contains spaces
> - Use spaces as separators when no text has spaces
> - Only quote strings with escape characters (`\n`, `\,`, etc.)

## Mixed-Structure Track

Datasets with nested or semi-uniform structures. CSV excluded as it cannot properly represent these structures.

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
   ├─ vs JSON          ( −41.7%)               14,427 tokens
   ├─ vs JSON compact  (  −6.1%)                8,957 tokens
   ├─ vs YAML          ( −34.3%)               12,822 tokens
   └─ vs XML           ( −47.2%)               15,928 tokens
```

## Flat-Only Track

Datasets with flat tabular structures where CSV is applicable.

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
   ├─ vs JSON          ( −58.9%)               18,436 tokens
   ├─ vs JSON compact  ( −43.7%)               13,460 tokens
   ├─ vs YAML          ( −54.0%)               16,488 tokens
   └─ vs XML           ( −65.0%)               21,646 tokens
```

## Overall Summary

| Format | Total Tokens | vs JSON | vs TOON |
|--------|-------------|---------|---------|
| JSON | 32,863 | — | +105.5% |
| JSON compact | 22,417 | −31.8% | +40.2% |
| YAML | 29,310 | −10.8% | +83.3% |
| XML | 37,574 | +14.3% | +135.0% |
| **TOON** | **15,991** | **−51.3%** | — |
| **DX Serializer** | **11,994** | **−63.5%** | **−25.0%** |

## Key Findings

✅ **DX Serializer saves 25.0% more tokens than TOON** across all datasets
✅ Both formats significantly outperform JSON (−63.5% for DSR, −51.4% for TOON)

<details>
<summary><strong>Show detailed format examples</strong></summary>

### 📈 Time-series analytics data (first 5 records)

**JSON:**
```json
{
  "metrics": [
    {
      "date": "2025-01-01",
      "views": 6621,
      "clicks": 265,
      "conversions": 29,
      "revenue": 8669.84,
      "bounceRate": 0.57
    },
    {
      "date": "2025-01-02",
      "views": 6693,
      "clicks": 201,
      "conversions": 28,
      "revenue": 6350.68,
      "bounceRate": 0.63
    },
    {
      "date": "2025-01-03",
      "views": 6958,
      "clicks": 278,
      "conversions": 36,
      "revenue": 3529.44,
      "bounceRate": 0.53
    },
    {
      "date": "2025-01-04",
      "views": 3435,
      "clicks": 103,
      "conversions": 13,
      "revenue": 3481.66,
      "bounceRate": 0.64
    },
    {
      "date": "2025-01-05",
      "views": 2945,
      "clicks": 147,
      "conversions": 18,
      "revenue": 2546.82,
      "bounceRate": 0.41
    }
  ]
}
```

**TOON:**
```
metrics[5]{date,views,clicks,conversions,revenue,bounceRate}:
  2025-01-01,6621,265,29,8669.84,0.57
  2025-01-02,6693,201,28,6350.68,0.63
  2025-01-03,6958,278,36,3529.44,0.53
  2025-01-04,3435,103,13,3481.66,0.64
  2025-01-05,2945,147,18,2546.82,0.41
```

**DX Serializer (.dsr):**
```
metrics:5(date,views,clicks,conversions,revenue,bounceRate)[
2025-01-01,6621,265,29,8669.84,0.57
2025-01-02,6693,201,28,6350.68,0.63
2025-01-03,6958,278,36,3529.44,0.53
2025-01-04,3435,103,13,3481.66,0.64
2025-01-05,2945,147,18,2546.82,0.41]
```

### 🧩 Deeply nested configuration (partial)

**JSON:**
```json
{
  "environment": "staging",
  "version": "2.6.20",
  "database": {
    "host": "db.example.com",
    "port": 5432,
    "pool": {
      "min": 2,
      "max": 37,
      "idleTimeout": 30000
    }
  }
}
```

**TOON:**
```
environment: staging
version: 2.6.20
database:
  host: db.example.com
  port: 5432
  pool:
    min: 2
    max: 37
    idleTimeout: 30000
```

**DX Serializer (.dsr):**
```
environment=staging
version=2.6.20
database[host=db.example.com,port=5432,pool=min=2
max=37
idleTimeout=30000]
```

</details>
