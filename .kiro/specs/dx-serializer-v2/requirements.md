# DX Serializer V2 - LLM Token-Efficient Format

## Overview

DX Serializer V2 is an enhanced token-efficient serialization format designed specifically for Large Language Models (LLMs). It improves upon V1 by using commas as separators and introducing length prefixes for arrays.

## Key Changes from V1

| Feature | V1 (Original) | V2 (New) |
|---------|---------------|----------|
| Item Separator | Space | Comma |
| Array Format | `friends=ana luis sam` | `friends:3=ana,luis,sam` |
| Naming Convention | camelCase required | Plain text (commas handle separation) |
| String Quoting | Strings with spaces | Strings with commas |

## Requirements

### REQ-1: Comma Separators
- Use commas (`,`) instead of spaces as item separators
- Example: `config[host=localhost,port=8080,debug=true]`

### REQ-2: Length Prefixes
- Arrays must include length prefix with colon (`:`)
- Format: `name:N=item1,item2,...,itemN`
- Example: `friends:3=sumon,saif,arko`

### REQ-3: No CamelCase Requirement
- Plain text field names are allowed
- Spaces in field names require quoting
- Example: `hikes(id,name,distance km,elevation gain)`

### REQ-4: Quoted Strings
- Strings containing commas must be quoted
- Escape sequences: `\"`, `\\`, `\n`, `\t`, `\,`
- Example: `"Hello, World"`

### REQ-5: Tabular Arrays
- Schema uses comma-separated field names
- Rows use comma-separated values
- Example:
```dx
metrics(date,views,clicks)[
2025-01-01,5200,180
2025-01-02,6100,220]
```

### REQ-6: Nested Objects
- Nested schemas use parentheses
- Example: `logs(timestamp,level,error(message,retryable))`

### REQ-7: Embedded Arrays
- Array fields marked with `[]`
- Example: `orders(id,items(sku,qty)[])`

## Format Specification

### Objects
```
name[key=value,key2=value2]
```

### Arrays with Length Prefix
```
name:N=item1,item2,...,itemN
```

### Tabular Arrays
```
name(col1,col2,col3)[
val1,val2,val3
val1,val2,val3]
```

### Nested Objects in Tables
```
name(field1,nested(a,b),field2)[
val1,(nestedA,nestedB),val2]
```

### Embedded Arrays in Tables
```
name(field,items(x,y)[],field2)[
(val1,[(x1,y1),(x2,y2)],val2)]
```

## Token Efficiency Goals

- 30-50% token savings compared to JSON/TOON
- Optimized for GPT-4o, Claude Sonnet 4, Gemini 3
- Minimal quoting overhead
- Compact representation without sacrificing readability

## Implementation Files

- `crates/serializer/src/llm/dx_format_v2/` - Rust implementation
- `extension/src/llmParserV2.ts` - TypeScript parser for VSCode
- `essence/` - Test files and benchmarks
