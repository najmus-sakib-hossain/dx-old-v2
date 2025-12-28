# DX Compatibility Layer

Partial Node.js and Web API compatibility for DX runtime.

## Status: Beta

All tests pass including property tests.

## Implemented APIs

### Node.js (Partial)

| Module | Status |
|--------|--------|
| console | ✅ Working |
| path | ✅ Working |
| fs | ⚠️ Partial |
| crypto | ⚠️ Partial (hash functions) |
| buffer | ⚠️ Partial |
| events | ⚠️ Partial |
| stream | ⚠️ Partial |
| url | ✅ Working |
| util | ⚠️ Partial |

### Web APIs (Partial)

| API | Status |
|-----|--------|
| fetch | ⚠️ Partial |
| Headers | ✅ Working |
| URL | ✅ Working |
| URLSearchParams | ✅ Working |
| TextEncoder | ✅ Working |
| TextDecoder | ✅ Working |
| ReadableStream | ⚠️ Partial |
| WritableStream | ⚠️ Partial |

## Usage

```rust
use dx_js_compatibility::*;

// Path operations
let joined = path::join(&["src", "index.ts"]);

// Crypto
let hash = crypto::sha256(data);
```

## Tests

```bash
cargo test --workspace
```

All property tests pass with 100+ iterations.

## License

MIT OR Apache-2.0
