# DX Bundler

Fast JavaScript/TypeScript bundler written in Rust.

## Status: Beta

All tests pass. Basic bundling works.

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

# Cache stats
./target/release/dx-bundle cache
```

## CLI Options

| Option | Default | Description |
|--------|---------|-------------|
| `--output, -o` | `dist/bundle.js` | Output file |
| `--format, -f` | `esm` | esm, cjs, iife, umd |
| `--minify, -m` | `false` | Minify output |
| `--sourcemap` | `true` | Generate source maps |
| `--watch, -w` | `false` | Watch mode |
| `--target, -t` | `esnext` | Target environment |

## Performance

| Operation | Time |
|-----------|------|
| Small bundle | ~3ms |
| SIMD scan | ~0.1ms |

### Architecture

- SIMD pattern matching for imports/exports
- Parallel module processing
- Binary cache format
- Arena allocator

## Features

- ✅ ES modules (import/export)
- ✅ CommonJS (require/module.exports)
- ✅ TypeScript (types stripped)
- ✅ JSX transformation
- ✅ Source maps
- ✅ Watch mode
- ✅ Multiple output formats

## Limitations

- Basic tree shaking
- No code splitting
- No CSS bundling
- Dynamic imports with variables not supported

## Tests

```bash
cargo test --workspace
```

## License

MIT OR Apache-2.0
