# DX Serializer V2 Format Specification

## Overview

DX Serializer V2 is an enhanced token-efficient serialization format optimized for LLM consumption. It builds on V1 with key improvements for better tokenization and readability.

## Key Changes from V1

| Feature | V1 | V2 |
|---------|----|----|
| Item separator | Space | Comma |
| Array length | Implicit | Explicit prefix: `name:3=a,b,c` |
| Key naming | camelCase required | Plain text allowed |
| Quotes | For strings with spaces | For strings with commas/special chars |

## Syntax Reference

### Objects
```
name[key=value,key2=value2]
```

Example:
```
config[host=localhost,port=8080,debug=true]
```

### Arrays with Length Prefix
```
name:N=item1,item2,...,itemN
```

Example:
```
friends:3=sumon,saif,arko
```

### Tabular Arrays
```
name(col1,col2,col3)[
val1,val2,val3
val1,val2,val3]
```

Example:
```
metrics(date,views,clicks)[
2025-01-01,5200,180
2025-01-02,6100,220]
```

### Nested Objects in Tables
```
name(field,nested(a,b))[
val,(nestedA,nestedB)]
```

Example:
```
logs(timestamp,level,error(message,retryable))[
"2025-01-15T10:23:45Z",info
"2025-01-15T10:24:12Z",error,("Database timeout",true)]
```

### Embedded Arrays in Tables
```
name(items(x,y)[])[
[(x1,y1)(x2,y2)]]
```

Example:
```
orders(order id,items(sku,qty)[])[
(ORD-001,[(WIDGET-A,2)(GADGET-B,1)])]
```

## Quoting Rules

Strings must be quoted when they contain:
- Commas `,`
- Parentheses `()` 
- Brackets `[]`
- Equals `=`
- Colons `:`
- Spaces
- Newlines, tabs, or other whitespace
- Backslashes or quotes

Escape sequences in quoted strings:
- `\"` - literal quote
- `\\` - literal backslash
- `\n` - newline
- `\t` - tab
- `\r` - carriage return
- `\,` - literal comma

## Token Efficiency

V2 achieves ~40-60% token savings compared to JSON by:
1. Eliminating redundant punctuation (no `{}` `[]` `:` for every field)
2. Using comma separators (single token) instead of spaces
3. Length prefixes help LLMs parse arrays without counting
4. Schema-based tables eliminate repeated key names
5. No indentation overhead

## API Usage

### Rust

```rust
use dx_serializer::llm::dx_format_v2::{
    parse_v2, serialize_v2, serialize_object_v2, 
    serialize_table_v2, SerializerV2, DxV2Value
};

// Parse
let statements = parse_v2("config[host=localhost,port=8080]")?;

// Serialize object
let mut obj = IndexMap::new();
obj.insert("host".to_string(), DxV2Value::String("localhost".to_string()));
obj.insert("port".to_string(), DxV2Value::Number(8080.0));
let output = serialize_object_v2("config", &obj);

// Serialize array with length prefix
let items = vec![DxV2Value::string("a"), DxV2Value::string("b")];
let output = SerializerV2::serialize_array_with_length("items", &items);
// Output: items:2=a,b
```

## Examples

See the `essence/` folder for complete examples:
- `example1_mixed.dx` - Mixed objects, arrays, and tables
- `example2_nested.dx` - Nested objects in tables
- `example3_deep.dx` - Deep nesting with embedded arrays
- `example4_config.dx` - Simple configuration objects
