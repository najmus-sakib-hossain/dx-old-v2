# DX JavaScript Runtime

Experimental JavaScript/TypeScript runtime written in Rust.

## Status: Experimental

All tests pass, but this is not production-ready. Use for experimentation only.

## What Works

- Basic JavaScript execution
- TypeScript (types stripped, not checked)
- Console API (log, warn, error, time, etc.)
- Basic async/await
- Simple module imports
- Math operations
- String/Array/Object basics

## What Doesn't Work (Yet)

- Full Node.js API compatibility
- Complex TypeScript generics
- WebAssembly
- Debugger/source maps
- Many built-in objects (Map, Set, WeakMap, etc. are partial)
- Network APIs
- File system APIs (partial)

## Performance

We've measured faster execution than Bun on simple scripts:

| Test Type | Measured Speedup | Notes |
|-----------|------------------|-------|
| Simple console.log | ~6-7x | Startup + execution |
| Math operations | ~6-7x | Pure computation |
| TypeScript files | ~80x | Includes TS stripping |

**Caveats:**
- These are micro-benchmarks on simple scripts
- Complex applications are untested
- Your results will vary based on workload
- Bun has more features and better compatibility

### Why It Can Be Fast

1. **OXC Parser** - One of the fastest JS parsers
2. **Cranelift JIT** - Compiles to native code
3. **Arena Allocator** - Reduces GC pressure
4. **Code Cache** - Compiled code persists to disk

### Why It Might Be Slow

1. **Missing optimizations** - V8/JSC have decades of work
2. **Incomplete builtins** - Many operations fall back to slow paths
3. **No inline caching** - Property access is not optimized
4. **Single-threaded** - No worker threads yet

## Usage

```bash
# Build
cargo build --release -p dx-js-runtime

# Run JavaScript
./target/release/dx-js script.js

# Run TypeScript
./target/release/dx-js app.ts

# Verbose output
./target/release/dx-js --verbose script.ts
```

## Architecture

```
Source Code (JS/TS)
       ↓
OXC Parser → AST
       ↓
Type Solver (basic inference)
       ↓
MIR (typed intermediate representation)
       ↓
Cranelift → Native Code
       ↓
Execution
```

## Tests

```bash
cargo test -p dx-js-runtime
```

All 64+ tests pass as of December 2025.

## Benchmarks

```bash
cargo bench -p dx-js-runtime
```

## Project Structure

```
runtime/
├── src/
│   ├── lib.rs           # Entry point
│   ├── compiler/        # Parser, type solver, codegen
│   ├── runtime/         # Builtins, async, memory
│   ├── value/           # JS value representation
│   ├── cache/           # Compiled code cache
│   └── snapshot/        # Serialization
├── tests/               # Integration tests
└── benches/             # Criterion benchmarks
```

## Comparison with Bun

| Feature | Bun | dx-js |
|---------|-----|-------|
| Node.js compat | Excellent | Partial |
| npm packages | Full support | Limited |
| TypeScript | Full | Types stripped only |
| Performance | Very fast | Fast on simple code |
| Maturity | Production | Experimental |
| Community | Large | None |

**Recommendation:** Use Bun for real projects. Use dx-js for learning/experimentation.

## License

MIT OR Apache-2.0
