# DX Compatibility Layer

Partial Node.js and Bun API compatibility for the DX runtime.

## Status: Experimental

Some APIs work. Tests pass. Coverage is incomplete.

## What's Implemented

### Node.js APIs (Partial)

| Module | Status | Notes |
|--------|--------|-------|
| console | ✅ Working | log, warn, error, time, etc. |
| path | ✅ Working | join, resolve, dirname, etc. |
| fs | ⚠️ Partial | readFile, writeFile basics |
| crypto | ⚠️ Partial | hash functions only |
| buffer | ⚠️ Partial | Basic operations |
| events | ⚠️ Partial | EventEmitter basics |
| stream | ⚠️ Partial | Readable/Writable basics |
| http | ❌ Not implemented | |
| https | ❌ Not implemented | |
| net | ❌ Not implemented | |
| child_process | ⚠️ Partial | spawn basics |
| os | ⚠️ Partial | platform, arch |
| url | ✅ Working | URL parsing |
| util | ⚠️ Partial | promisify, format |

### Web APIs (Partial)

| API | Status | Notes |
|-----|--------|-------|
| fetch | ⚠️ Partial | Basic GET/POST |
| Headers | ✅ Working | |
| Request | ⚠️ Partial | |
| Response | ⚠️ Partial | |
| URL | ✅ Working | |
| URLSearchParams | ✅ Working | |
| TextEncoder | ✅ Working | |
| TextDecoder | ✅ Working | |
| ReadableStream | ⚠️ Partial | |
| WritableStream | ⚠️ Partial | |
| WebSocket | ❌ Not implemented | |

### Bun APIs (Partial)

| API | Status | Notes |
|-----|--------|-------|
| Bun.file | ⚠️ Partial | |
| Bun.write | ⚠️ Partial | |
| Bun.serve | ❌ Not implemented | |
| Bun.spawn | ⚠️ Partial | |
| Bun.hash | ✅ Working | |
| Bun.password | ⚠️ Partial | |
| Bun.gzip | ⚠️ Partial | |
| Bun.sqlite | ❌ Not implemented | |

## Performance Claims

The previous README claimed "10-50x performance gains." This is misleading.

### Reality

- Some operations (hashing, compression) can be faster due to Rust implementations
- Most operations are comparable or slower due to incomplete optimization
- Network operations are not implemented
- File I/O is basic

### What Might Be Faster

| Operation | Potential Speedup | Notes |
|-----------|-------------------|-------|
| SHA256 hashing | ~2x | SIMD-accelerated |
| Gzip compression | ~1.5x | Native implementation |
| Path operations | ~2x | No JS overhead |

### What's Probably Slower

- Anything involving the event loop
- Complex async operations
- Operations falling back to JS

## Usage

```rust
use dx_js_compatibility::*;

// Use Node.js-compatible APIs
let path = path::join(&["src", "index.ts"]);
let hash = crypto::sha256(data);
```

## Tests

```bash
cargo test --workspace
```

All property tests pass with 100+ iterations.

## Project Structure

```
compatibility/
├── crates/
│   ├── dx-compat-node/    # Node.js APIs
│   ├── dx-compat-web/     # Web APIs
│   ├── dx-compat-bun/     # Bun APIs
│   ├── dx-compat-html/    # HTML rewriter
│   ├── dx-compat-hmr/     # Hot module replacement
│   ├── dx-compat-ffi/     # Foreign function interface
│   ├── dx-compat-sqlite/  # SQLite (stub)
│   ├── dx-compat-s3/      # S3 (stub)
│   ├── dx-compat-shell/   # Shell scripting
│   ├── dx-compat-plugin/  # Plugin system
│   ├── dx-compat-macro/   # Compile-time macros
│   └── dx-compat-compile/ # Single executable compilation
└── tests/                 # Property tests
```

## Comparison with Bun

| Feature | Bun | dx-compat |
|---------|-----|-----------|
| Node.js compat | ~95% | ~30% |
| Web APIs | ~90% | ~40% |
| Bun APIs | 100% | ~20% |
| npm packages | Most work | Many don't |

Recommendation: Use Bun if you need Node.js/Bun compatibility.

## License

MIT OR Apache-2.0
