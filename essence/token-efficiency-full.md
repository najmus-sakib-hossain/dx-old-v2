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
   TOON                ██████████░░░░░░░░░░     4,432 tokens
   DX Serializer       ██████░░░░░░░░░░░░░░     2,491 tokens   (-43.8% vs TOON)
   ├─ vs JSON          ( −49.1%)                8,710 tokens
   ├─ vs JSON compact  ( −12.4%)                5,062 tokens
   ├─ vs YAML          ( −43.6%)                7,858 tokens
   └─ vs XML           ( −52.0%)                9,233 tokens

🧾 Semi-uniform event logs  ┊  Tabular: 50%
   │
   TOON                ██████████████░░░░░░     3,518 tokens
   DX Serializer       ███████░░░░░░░░░░░░░     1,737 tokens   (-50.6% vs TOON)
   ├─ vs JSON          ( −28.2%)                4,900 tokens
   ├─ vs JSON compact  (  +2.0%)                3,450 tokens
   ├─ vs YAML          ( −18.9%)                4,337 tokens
   └─ vs XML           ( −37.9%)                5,669 tokens

🧩 Deeply nested configuration  ┊  Tabular: 0%
   │
   TOON                ███████████░░░░░░░░░       408 tokens
   DX Serializer       ████████░░░░░░░░░░░░       283 tokens   (-30.6% vs TOON)
   ├─ vs JSON          ( −43.2%)                  718 tokens
   ├─ vs JSON compact  (  +6.0%)                  385 tokens
   ├─ vs YAML          ( −23.6%)                  534 tokens
   └─ vs XML           ( −55.7%)                  922 tokens

──────────────────────────────────── Total ────────────────────────────────────
   TOON                ████████████░░░░░░░░     8,358 tokens
   DX Serializer       ██████░░░░░░░░░░░░░░     4,511 tokens   (-46.0% vs TOON)
   ├─ vs JSON          ( −41.7%)               14,328 tokens
   ├─ vs JSON compact  (  −6.1%)                8,897 tokens
   ├─ vs YAML          ( −34.3%)               12,729 tokens
   └─ vs XML           ( −47.2%)               15,824 tokens
```

## Flat-Only Track

Datasets with flat tabular structures where CSV is applicable.

```
👥 Uniform employee records  ┊  Tabular: 100%
   │
   CSV                 ███████████████████░     1,682 tokens
   TOON                ███████░░░░░░░░░░░░░     1,736 tokens   (+3.2% vs CSV)
   DX Serializer       ██████░░░░░░░░░░░░░░     1,685 tokens   (-2.9% vs TOON)
   ├─ vs JSON          ( −66.9%)                5,249 tokens
   ├─ vs JSON compact  ( −51.7%)                3,597 tokens
   ├─ vs YAML          ( −61.6%)                4,521 tokens
   └─ vs XML           ( −72.6%)                6,329 tokens

📈 Time-series analytics data  ┊  Tabular: 100%
   │
   CSV                 ███████████████████░       546 tokens
   TOON                █████░░░░░░░░░░░░░░░       580 tokens   (+6.2% vs CSV)
   DX Serializer       █████░░░░░░░░░░░░░░░       549 tokens   (-5.3% vs TOON)
   ├─ vs JSON          ( −75.7%)                2,385 tokens
   ├─ vs JSON compact  ( −61.7%)                1,513 tokens
   ├─ vs YAML          ( −71.3%)                2,021 tokens
   └─ vs XML           ( −80.6%)                2,989 tokens

⭐ Top 100 GitHub repositories  ┊  Tabular: 100%
   │
   CSV                 ████████████████████     5,196 tokens
   TOON                ██████████░░░░░░░░░░     5,251 tokens   (+1.1% vs CSV)
   DX Serializer       ██████████░░░░░░░░░░     5,200 tokens   (-1.0% vs TOON)
   ├─ vs JSON          ( −51.3%)               10,790 tokens
   ├─ vs JSON compact  ( −37.0%)                8,338 tokens
   ├─ vs YAML          ( −47.1%)                9,920 tokens
   └─ vs XML           ( −57.4%)               12,315 tokens

──────────────────────────────────── Total ────────────────────────────────────
   CSV                 ████████████████████     7,424 tokens
   TOON                ████████████████████     7,567 tokens   (+1.9% vs CSV)
   DX Serializer       ████████████████████     7,434 tokens   (-1.8% vs TOON)
   ├─ vs JSON          ( −58.9%)               18,424 tokens
   ├─ vs JSON compact  ( −43.7%)               13,448 tokens
   ├─ vs YAML          ( −54.0%)               16,462 tokens
   └─ vs XML           ( −65.0%)               21,633 tokens
```

## Overall Summary

| Format | Total Tokens | vs JSON | vs TOON |
|--------|-------------|---------|---------|
| JSON | 32,752 | — | +105.7% |
| JSON compact | 22,345 | −31.8% | +40.3% |
| YAML | 29,191 | −10.9% | +83.3% |
| XML | 37,457 | +14.4% | +135.2% |
| **TOON** | **15,925** | **−51.4%** | — |
| **DX Serializer** | **11,945** | **−63.5%** | **-25.0%** |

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
