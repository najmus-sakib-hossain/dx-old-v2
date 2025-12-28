# DX Bundler

Experimental JavaScript bundler written in Rust.

## Status: Experimental

Basic bundling works. Tests pass. Not production-ready.

## What Works

- Basic JavaScript bundling
- TypeScript (types stripped)
- ES modules (import/export)
- CommonJS (require/module.exports)
- JSX transformation
- Basic source maps
- File watching (basic)

## What Doesn't Work (Yet)

- Dynamic imports with variables
- Code splitting
- Tree shaking (basic only)
- CSS bundling
- Asset handling
- Many npm packages with complex setups
- Hot Module Replacement

## Performance

### Measured Results (December 2025)

| Scenario | DX | Bun | esbuild | Notes |
|----------|-----|-----|---------|-------|
| Small project (10 modules) | ~20ms | ~68ms | ~50ms | Cold start |
| Small project (warm) | ~8ms | ~22ms | ~20ms | With cache |
| Medium project (100 modules) | ~100ms | ~200ms | ~150ms | Estimated |

### Caveats

- Large projects (1000+ modules) are untested
- Complex dependency graphs may be slow
- Source map generation adds overhead
- These numbers are from limited testing

### Why It Can Be Fast

1. SIMD pattern matching for imports/exports
2. Arena allocator reduces allocations
3. Parallel module processing
4. Binary cache format

### Why It Might Be Slow

1. Less mature than esbuild/Bun
2. Missing optimizations
3. Some operations fall back to slow paths

## Usage

```bash
# Build
cargo build --release -p dx-bundle-cli

# Basic bundle
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js

# With options
./target/release/dx-bundle bundle src/index.ts \
  --output dist/bundle.js \
  --format esm \
  --minify \
  --sourcemap

# Watch mode
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js --watch
```

## CLI Options

| Option | Default | Description |
|--------|---------|-------------|
| `--output, -o` | `dist/bundle.js` | Output file |
| `--format, -f` | `esm` | Output format (esm/cjs/iife) |
| `--minify, -m` | `false` | Enable minification |
| `--sourcemap` | `true` | Generate source maps |
| `--watch, -w` | `false` | Watch for changes |
| `--target, -t` | `esnext` | Target environment |

## Architecture

```
Source Files
     ↓
SIMD Scanner (find imports/exports)
     ↓
Parallel Module Processing
     ↓
Unified Pipeline (JSX + TS + ES6 in one pass)
     ↓
Binary IR
     ↓
Output Generation
```

## Comparison with Other Bundlers

| Feature | Webpack | esbuild | Bun | dx-bundle |
|---------|---------|---------|-----|-----------|
| Maturity | Excellent | Excellent | Good | Experimental |
| Plugin ecosystem | Huge | Growing | Small | None |
| Code splitting | Yes | Yes | Yes | No |
| Tree shaking | Yes | Yes | Yes | Basic |
| CSS | Yes | Yes | Yes | No |
| Speed | Slow | Very Fast | Very Fast | Fast |

Recommendation: Use esbuild or Bun for real projects.

## Tests

```bash
cargo test --workspace
```

## Project Structure

```
bundler/
├── crates/
│   ├── dx-bundle-core/      # Core types, arena allocator
│   ├── dx-bundle-scanner/   # SIMD import/export scanning
│   ├── dx-bundle-pipeline/  # Unified transformation pipeline
│   ├── dx-bundle-parallel/  # Parallel processing
│   ├── dx-bundle-cache/     # Persistent cache
│   ├── dx-bundle-ir/        # Binary intermediate representation
│   ├── dx-bundle-emit/      # Output generation
│   ├── dx-bundle-delta/     # Incremental bundling
│   ├── dx-bundle-dxm/       # Binary module format
│   └── dx-bundle-cli/       # CLI
```

## License

MIT OR Apache-2.0
