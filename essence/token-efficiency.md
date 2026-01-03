# DX Serializer Token Efficiency Benchmark

Comparing TOON format vs DX Serializer (.dsr) format on 4 example datasets.

> **Key Rule:** Use commas as separators when text contains spaces, use spaces otherwise.

## Claude Tokenizer

```
🎯 Mixed structure (objects + arrays + tables)
   │
   TOON               █████████████████░░░       78 tokens
   DX Serializer      ████████████████░░░░       73 tokens   (−6.4% vs TOON)

🔗 Nested objects in tables
   │
   TOON               ████████████████████       94 tokens
   DX Serializer      ██████████████████░░       85 tokens   (−9.6% vs TOON)

📦 Deep nesting with embedded arrays
   │
   TOON               ██████████████████░░       83 tokens
   DX Serializer      ██████████████░░░░░░       65 tokens   (−21.7% vs TOON)

⚙️ Simple configuration
   │
   TOON               █████████░░░░░░░░░░░       42 tokens
   DX Serializer      ███████░░░░░░░░░░░░░       34 tokens   (−19.0% vs TOON)

──────────────────────────────────────────────────────────────────────
📊 Total
   │
   TOON               ████████████████████      297 tokens
   DX Serializer      █████████████████░░░      257 tokens   (−13.5% vs TOON)
```

## OpenAI (GPT-4) Tokenizer

```
🎯 Mixed structure (objects + arrays + tables)
   │
   TOON               █████████████████░░░       74 tokens
   DX Serializer      ████████████████░░░░       69 tokens   (−6.8% vs TOON)

🔗 Nested objects in tables
   │
   TOON               ████████████████████       89 tokens
   DX Serializer      ██████████████████░░       81 tokens   (−9.0% vs TOON)

📦 Deep nesting with embedded arrays
   │
   TOON               ██████████████████░░       79 tokens
   DX Serializer      ██████████████░░░░░░       62 tokens   (−21.5% vs TOON)

⚙️ Simple configuration
   │
   TOON               █████████░░░░░░░░░░░       40 tokens
   DX Serializer      ███████░░░░░░░░░░░░░       33 tokens   (−17.5% vs TOON)

──────────────────────────────────────────────────────────────────────
📊 Total
   │
   TOON               ████████████████████      282 tokens
   DX Serializer      █████████████████░░░      245 tokens   (−13.1% vs TOON)
```

## Gemini Tokenizer

```
🎯 Mixed structure (objects + arrays + tables)
   │
   TOON               █████████████████░░░       85 tokens
   DX Serializer      ███████████████░░░░░       79 tokens   (−7.1% vs TOON)

🔗 Nested objects in tables
   │
   TOON               ████████████████████      102 tokens
   DX Serializer      ██████████████████░░       92 tokens   (−9.8% vs TOON)

📦 Deep nesting with embedded arrays
   │
   TOON               ██████████████████░░       90 tokens
   DX Serializer      ██████████████░░░░░░       71 tokens   (−21.1% vs TOON)

⚙️ Simple configuration
   │
   TOON               █████████░░░░░░░░░░░       45 tokens
   DX Serializer      ███████░░░░░░░░░░░░░       37 tokens   (−17.8% vs TOON)

──────────────────────────────────────────────────────────────────────
📊 Total
   │
   TOON               ████████████████████      322 tokens
   DX Serializer      █████████████████░░░      279 tokens   (−13.4% vs TOON)
```

## Other Models Tokenizer

```
🎯 Mixed structure (objects + arrays + tables)
   │
   TOON               ████████████████░░░░       80 tokens
   DX Serializer      ███████████████░░░░░       75 tokens   (−6.3% vs TOON)

🔗 Nested objects in tables
   │
   TOON               ████████████████████       97 tokens
   DX Serializer      ██████████████████░░       87 tokens   (−10.3% vs TOON)

📦 Deep nesting with embedded arrays
   │
   TOON               ██████████████████░░       86 tokens
   DX Serializer      ██████████████░░░░░░       67 tokens   (−22.1% vs TOON)

⚙️ Simple configuration
   │
   TOON               █████████░░░░░░░░░░░       43 tokens
   DX Serializer      ███████░░░░░░░░░░░░░       35 tokens   (−18.6% vs TOON)

──────────────────────────────────────────────────────────────────────
📊 Total
   │
   TOON               ████████████████████      306 tokens
   DX Serializer      █████████████████░░░      264 tokens   (−13.7% vs TOON)
```

## Summary: Average Savings by Tokenizer

| Tokenizer | TOON Total | DX Serializer Total | Savings |
|-----------|------------|---------------------|---------|
| Claude | 297 tokens | 257 tokens | **−13.5%** |
| OpenAI (GPT-4) | 282 tokens | 245 tokens | **−13.1%** |
| Gemini | 322 tokens | 279 tokens | **−13.4%** |
| Other Models | 306 tokens | 264 tokens | **−13.7%** |

## Detailed Comparison (OpenAI Tokenizer)

| Example | TOON | DX Serializer | Savings |
|---------|------|---------------|---------|
| 🎯 Mixed structure (objects + arrays + tables) | 74 tokens | 69 tokens | **−6.8%** |
| 🔗 Nested objects in tables | 89 tokens | 81 tokens | **−9.0%** |
| 📦 Deep nesting with embedded arrays | 79 tokens | 62 tokens | **−21.5%** |
| ⚙️ Simple configuration | 40 tokens | 33 tokens | **−17.5%** |
| **Total** | **282 tokens** | **245 tokens** | **−13.1%** |

## Format Examples

<details>
<summary><strong>Show side-by-side examples</strong></summary>

### Mixed Structure

**TOON:**
```yaml
context:
  task: Our favorite hikes together
  location: Boulder
  season: spring_2025
friends[3]: ana,luis,sam
hikes[3]{id,name,distanceKm,elevationGain,companion,wasSunny}:
  1,Blue Lake Trail,7.5,320,ana,true
  2,Ridge Overlook,9.2,540,luis,false
  3,Wildflower Loop,5.1,180,sam,true
```

**DX Serializer (.dsr):**
```
context[task=Our favorite hikes together,location=Boulder,season=spring_2025]
friends:3=ana,luis,sam
hikes(id,name,distanceKm,elevationGain,companion,wasSunny)[
1,Blue Lake Trail,7.5,320,ana,true
2,Ridge Overlook,9.2,540,luis,false
3,Wildflower Loop,5.1,180,sam,true]
```

### Simple Config

**TOON:**
```yaml
config:
  host: localhost
  port: 8080
  debug: true
  maxConnections: 100
database:
  url: postgres://localhost:5432/mydb
  pool: 10
  timeout: 30
```

**DX Serializer (.dsr):**
```
config[host=localhost,port=8080,debug=true,maxConnections=100]
database[url=postgres://localhost:5432/mydb,pool=10,timeout=30]
```

</details>

## Key Differences

| Feature | TOON | DX Serializer |
|---------|------|---------------|
| Separator (with spaces in text) | Comma `,` | Comma `,` |
| Separator (no spaces in text) | Comma `,` | Space ` ` |
| Array length | `[N]{fields}:` | `:N=` or `(schema)[` |
| Object syntax | YAML-like indentation | `name[key=value]` |
| Nested objects | `{key: value}` | `(value,value)` |
| Quotes | Always for strings with commas | Only when ambiguous |
