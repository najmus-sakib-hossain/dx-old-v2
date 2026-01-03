# DX Serializer LLM Format (.dsr)

The most token-efficient serialization format for Large Language Models.

## Overview

DX Serializer LLM Format (`.dsr`) is designed specifically for LLM context windows, achieving **25% fewer tokens than TOON** and **63.5% fewer tokens than JSON** while maintaining full data fidelity and human readability.

## Token Efficiency

Benchmarked on 6 real-world datasets (386 records) using TOON's methodology:

| Format | Tokens | vs JSON | vs TOON |
|--------|--------|---------|---------|
| JSON | 32,863 | — | +105.5% |
| JSON compact | 22,417 | −31.8% | +40.2% |
| YAML | 29,310 | −10.8% | +83.3% |
| XML | 37,574 | +14.3% | +135.0% |
| TOON | 15,991 | −51.3% | — |
| **DX Serializer** | **11,989** | **−63.5%** | **−25.0%** |

### By Dataset Type

| Dataset | Records | TOON | DSR | Savings |
|---------|---------|------|-----|---------|
| Employee records | 100 | 1,750 | 1,699 | −2.9% |
| E-commerce orders (nested) | 50 | 4,424 | 2,483 | −43.9% |
| Analytics metrics | 60 | 578 | 548 | −5.2% |
| GitHub repositories | 100 | 5,251 | 5,200 | −1.0% |
| Event logs (semi-uniform) | 75 | 3,579 | 1,775 | −50.4% |
| Nested config | 1 | 409 | 284 | −30.6% |

### By Structure Type

| Structure | TOON | DSR | Savings |
|-----------|------|-----|---------|
| Mixed (nested/semi-uniform) | 8,412 | 4,542 | −46.0% |
| Flat (tabular) | 7,579 | 7,447 | −1.7% |

DSR excels on nested and semi-uniform data structures, achieving up to 50% token savings.

## Format Specification

### Core Syntax Rules

1. **Commas separate values** when text contains spaces
2. **Length prefix** for tables: `name:COUNT(schema)[rows]`
3. **No quotes needed** for text with spaces (commas handle separation)
4. **Quotes only** for escaped characters (`\n`, `\,`, `\\`)
5. **Parentheses** for nested objects: `(field1,field2)`
6. **Brackets** for arrays and tables: `[items]`

### Syntax Elements

| Element | Syntax | Example |
|---------|--------|---------|
| Key-value object | `name[key=value,...]` | `config[host=localhost,port=8080]` |
| Simple array | `name:COUNT=item1,item2,...` | `tags:3=rust,wasm,llm` |
| Table with schema | `name:COUNT(col1,col2,...)[rows]` | `users:2(id,name)[1,Alice\n2,Bob]` |
| Nested object | `(field1,field2,...)` | `(John Doe,john@example.com)` |
| Nested array | `[(item1)(item2)]` | `[(SKU-1,2,29.99)(SKU-2,1,49.99)]` |
| Optional/null field | Empty value | `2025-01-15,info,/api,200,45,` |

## Examples

### 1. Mixed Data (Context + Arrays + Tables)

```dsr
context[task=Our favorite hikes together,location=Boulder,season=spring_2025]
friends:3=ana,luis,sam
hikes:3(id,name,distanceKm,elevationGain,companion,wasSunny)[
1,Blue Lake Trail,7.5,320,ana,true
2,Ridge Overlook,9.2,540,luis,false
3,Wildflower Loop,5.1,180,sam,true]
```

**Equivalent JSON (2.3x more tokens):**
```json
{
  "context": {"task": "Our favorite hikes together", "location": "Boulder", "season": "spring_2025"},
  "friends": ["ana", "luis", "sam"],
  "hikes": [
    {"id": 1, "name": "Blue Lake Trail", "distanceKm": 7.5, "elevationGain": 320, "companion": "ana", "wasSunny": true},
    {"id": 2, "name": "Ridge Overlook", "distanceKm": 9.2, "elevationGain": 540, "companion": "luis", "wasSunny": false},
    {"id": 3, "name": "Wildflower Loop", "distanceKm": 5.1, "elevationGain": 180, "companion": "sam", "wasSunny": true}
  ]
}
```

### 2. Semi-Uniform Data (Optional Nested Fields)

```dsr
logs:4(timestamp,level,endpoint,statusCode,responseTime,error(message,retryable))[
2025-01-15T10:23:45Z,info,/api/users,200,45,
2025-01-15T10:24:12Z,error,/api/orders,500,120,(Database timeout,true)
2025-01-15T10:25:03Z,info,/api/products,200,32,
2025-01-15T10:26:47Z,warn,/api/payment,429,5,(Rate limit exceeded,true)]
```

Note: Empty trailing comma indicates null/missing `error` field.

### 3. Deeply Nested Structures

```dsr
orders:2(orderId,customer(name,email),items(sku,quantity,price)[],total,status)[
(ORD-001,(Alice Chen,alice@example.com),[(WIDGET-A,2,29.99)(GADGET-B,1,49.99)],109.97,shipped)
(ORD-002,(Bob Smith,bob@example.com),[(THING-C,3,15)],45,delivered)]
```

Schema breakdown:
- `orderId` - string
- `customer(name,email)` - nested object with 2 fields
- `items(sku,quantity,price)[]` - array of nested objects
- `total` - number
- `status` - string

### 4. Configuration Objects

```dsr
config[host=localhost,port=8080,debug=true,maxConnections=100]
database[url=postgres://localhost:5432/mydb,pool=10,timeout=30]
```

### 5. Time-Series Analytics

```dsr
metrics:60(date,views,clicks,conversions,revenue,bounceRate)[
2025-01-01,4836,193,19,1852.5,0.49
2025-01-02,6525,196,25,1542.5,0.64
2025-01-03,7927,238,31,3857.33,0.61
...]
```

## Format Comparison

### TOON Format
```
metrics[2]{date,views,clicks,conversions,revenue,bounceRate}:
  2025-01-01,6621,265,29,8669.84,0.57
  2025-01-02,6693,201,28,6350.68,0.63
```

### DX Serializer Format
```
metrics:2(date,views,clicks,conversions,revenue,bounceRate)[
2025-01-01,6621,265,29,8669.84,0.57
2025-01-02,6693,201,28,6350.68,0.63]
```

### JSON Format
```json
{"metrics":[{"date":"2025-01-01","views":6621,"clicks":265,"conversions":29,"revenue":8669.84,"bounceRate":0.57},{"date":"2025-01-02","views":6693,"clicks":201,"conversions":28,"revenue":6350.68,"bounceRate":0.63}]}
```

## Why DSR is More Efficient

### 1. Length Prefix Instead of Row Count Syntax
```
TOON:  metrics[2]{schema}:     # 2 extra characters for []
DSR:   metrics:2(schema)[      # Colon is 1 character
```

### 2. No Indentation Required
```
TOON:  Requires 2-space indentation per row
DSR:   No indentation, rows are inline
```

### 3. Closing Bracket Placement
```
TOON:  Implicit end (newline-based)
DSR:   Explicit ] at end (1 character, but enables single-line)
```

### 4. Nested Object Efficiency
```
TOON:  customer: {name: "Alice", email: "alice@example.com"}
DSR:   (Alice,alice@example.com)
```

### 5. No Quotes for Text with Spaces
```
JSON:  "name": "Alice Chen"
DSR:   Alice Chen              # Commas separate, no quotes needed
```

## Data Types

| Type | DSR Representation | Example |
|------|-------------------|---------|
| String | Raw text | `hello world` |
| Number | Raw number | `42`, `3.14`, `-17` |
| Boolean | `true` / `false` | `true` |
| Null | Empty (trailing comma) | `value1,,value3` |
| Array | `name:COUNT=items` | `tags:3=a,b,c` |
| Object | `name[key=value,...]` | `config[port=8080]` |
| Table | `name:COUNT(schema)[rows]` | `users:2(id,name)[...]` |
| Nested | `(field1,field2)` | `(John,john@example.com)` |

## Escaping Rules

| Character | Escape Sequence |
|-----------|-----------------|
| Newline | `\n` |
| Comma | `\,` |
| Backslash | `\\` |
| Parenthesis | `\(` `\)` |
| Bracket | `\[` `\]` |

Quotes are only required when a value contains escape sequences:
```dsr
message="Line 1\nLine 2"
```

## File Extension

- `.dsr` - DX Serializer format files

## Benchmark Methodology

- **Token counting:** Character-based approximation (~4 chars/token, matching `o200k_base`)
- **Datasets:** Same 6 real-world datasets used by TOON benchmarks
- **Data source:** GitHub repos from `integrations/toon/benchmarks/data/github-repos.json`
- **Reproducible:** Run `node essence/benchmark-complete.js`

## Running Benchmarks

```bash
cd essence
node benchmark-complete.js   # Full benchmark with 87 accuracy questions
node benchmark-full.js       # Token efficiency only
```

## Generated Files

```
essence/
├── benchmark-complete.js     # Full benchmark script
├── benchmark-full.js         # Token efficiency benchmark
├── benchmark-results.md      # Detailed results
├── questions.json            # 87 questions for accuracy testing
├── example1_mixed.dsr        # Mixed data example
├── example2_nested.dsr       # Semi-uniform data example
├── example3_deep.dsr         # Deeply nested example
├── example4_config.dsr       # Configuration example
└── datasets/                 # Generated benchmark files
    ├── analytics.dsr
    ├── employees.dsr
    ├── event-logs.dsr
    ├── github.dsr
    ├── nested.dsr
    ├── nested-config.dsr
    └── tabular.dsr
```

## Use Cases

### LLM Context Optimization
Reduce token usage by 25-50% when passing structured data to LLMs, enabling:
- More data in context windows
- Lower API costs
- Faster inference

### Data Exchange
Human-readable format that's easy to:
- Read and understand
- Edit manually
- Version control (diff-friendly)

### Configuration Files
Compact alternative to JSON/YAML for config files:
```dsr
server[host=0.0.0.0,port=3000,workers=4]
database[url=postgres://localhost/mydb,pool=10]
cache[enabled=true,ttl=3600]
```

## License

MIT License
