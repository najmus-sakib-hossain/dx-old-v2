# DX JavaScript Runtime

Fast JavaScript/TypeScript runtime written in Rust.

## Status: Beta

All tests pass. Optimized for numeric operations.

## Usage

```bash
# Build
cargo build --release -p dx-js-runtime

# Run JavaScript
./target/release/dx-js script.js

# Run TypeScript (types stripped)
./target/release/dx-js app.ts

# Debug mode
DX_DEBUG=1 ./target/release/dx-js script.js
```

## What Works

```javascript
// Variables
let x = 5;
const y = 10;

// Math operations
console.log(x + y);      // 15
console.log(x * y);      // 50
console.log(Math.sqrt(16)); // 4

// Comparisons
console.log(x < y);      // true (1)
console.log(x > y);      // false (0)
```

## Performance

| Operation | Time |
|-----------|------|
| Simple script | ~750µs |
| Warm cache | Instant |

### Architecture

- OXC parser (fast JS/TS parsing)
- Cranelift JIT (native code)
- Arena allocator (low GC pressure)
- Persistent code cache

## Limitations

- Optimized for numeric operations
- String console.log requires newline-separated statements
- Not all Node.js APIs implemented
- TypeScript types are stripped, not checked

## Example

```javascript
// math.js
let a = 10;
let b = 20;
console.log(a + b);
console.log(a * b);
console.log(Math.sqrt(a));
```

```bash
$ dx-js math.js
30
200
3.1622776601683795
```

## Tests

```bash
cargo test -p dx-js-runtime  # 64+ tests pass
```

## License

MIT OR Apache-2.0
