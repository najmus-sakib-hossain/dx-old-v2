# DX JavaScript Tooling API Reference

API documentation for DX tools. Note: These are experimental APIs subject to change.

## Runtime API

### Basic Usage

```rust
use dx_js_runtime::{DxRuntime, DxConfig};

// Create runtime with defaults
let mut runtime = DxRuntime::new()?;

// Run a file
let result = runtime.run_file("script.js")?;

// Run source code
let result = runtime.run_sync("console.log('hello')", "inline.js")?;
```

### Configuration

```rust
let config = DxConfig {
    cache_dir: PathBuf::from(".dx/cache"),
    type_check: false,  // Types are stripped, not checked
    workers: 4,
    arena_size: 256 * 1024 * 1024,
};
let runtime = DxRuntime::with_config(config)?;
```

### Supported Builtins

| Builtin | Status | Notes |
|---------|--------|-------|
| console.log/warn/error | ✅ Working | |
| console.time/timeEnd | ✅ Working | |
| JSON.parse/stringify | ✅ Working | |
| Math.* | ✅ Working | |
| String methods | ⚠️ Partial | |
| Array methods | ⚠️ Partial | |
| Object methods | ⚠️ Partial | |
| Promise | ⚠️ Partial | |
| setTimeout/setInterval | ⚠️ Partial | |

## Package Manager API

### CLI Commands

```bash
# Install all dependencies
dx install

# Add a package
dx add <package>
dx add <package>@<version>
dx add <package> --dev

# Remove a package
dx remove <package>

# Update packages
dx update
```

### Version Constraints

| Syntax | Supported | Notes |
|--------|-----------|-------|
| `1.2.3` | ✅ | Exact version |
| `^1.2.3` | ✅ | Compatible with |
| `~1.2.3` | ✅ | Approximately |
| `>=1.0.0` | ✅ | Range |
| `1.0.0 - 2.0.0` | ✅ | Hyphen range |
| `^1.0.0 \|\| ^2.0.0` | ⚠️ Partial | OR syntax |
| `*` | ✅ | Any version |

## Bundler API

### CLI Commands

```bash
# Basic bundle
dx-bundle bundle <entry> -o <output>

# With options
dx-bundle bundle src/index.ts \
  --output dist/bundle.js \
  --format esm \
  --minify \
  --sourcemap
```

### Options

| Option | Default | Description |
|--------|---------|-------------|
| `--output, -o` | `dist/bundle.js` | Output file |
| `--format, -f` | `esm` | esm, cjs, or iife |
| `--minify, -m` | `false` | Minify output |
| `--sourcemap` | `true` | Generate source map |
| `--watch, -w` | `false` | Watch mode |
| `--target, -t` | `esnext` | Target environment |

### Supported Features

| Feature | Status | Notes |
|---------|--------|-------|
| ES modules | ✅ Working | |
| CommonJS | ✅ Working | |
| TypeScript | ✅ Working | Types stripped |
| JSX | ✅ Working | |
| JSON imports | ✅ Working | |
| Dynamic imports | ⚠️ Partial | Literal paths only |
| Code splitting | ❌ Not implemented | |
| Tree shaking | ⚠️ Basic | |

## Test Runner API

### CLI Commands

```bash
# Run all tests
dx-test

# Watch mode
dx-test --watch

# Verbose output
dx-test --verbose
```

### Test File Format

```javascript
// tests/example.test.js
test('description', () => {
  expect(value).toBe(expected);
});
```

### Supported Matchers

```javascript
expect(value).toBe(expected)        // Strict equality (===)
expect(value).toEqual(expected)     // Deep equality
expect(value).toBeTruthy()          // Truthy check
expect(value).toBeFalsy()           // Falsy check
expect(value).toBeNull()            // === null
expect(value).toBeUndefined()       // === undefined
expect(value).toContain(item)       // Array/string contains
expect(fn).toThrow()                // Function throws
```

### Not Supported

- `describe()` blocks (tests are flat)
- `beforeEach`/`afterEach` hooks
- `test.skip`/`test.only`
- Mocking/spying
- Snapshots
- Code coverage

## Error Types

```rust
use dx_js_runtime::error::DxError;

// Common error variants
DxError::ParseError(message)
DxError::TypeError { message }
DxError::ReferenceError { name }
DxError::ModuleNotFound(specifier)
DxError::PackageInstallError { package, version, reason, suggestion }
```

## Platform Support

| Platform | Status | Notes |
|----------|--------|-------|
| Linux x86_64 | ✅ Tested | |
| macOS x86_64 | ⚠️ Should work | Less tested |
| macOS ARM64 | ⚠️ Should work | Less tested |
| Windows x86_64 | ✅ Tested | |

## Limitations Summary

### Runtime
- Not all Node.js APIs
- No debugger
- No source maps in errors
- Limited async support

### Package Manager
- No lifecycle scripts
- No private registries
- Partial workspace support
- Some version constraints unsupported

### Bundler
- No code splitting
- No CSS
- No assets
- Basic tree shaking

### Test Runner
- No mocking
- No coverage
- No snapshots
- Simple assertions only

## See Also

- [Getting Started](./GETTING_STARTED.md)
- [Benchmarks](./BENCHMARKS.md)
- Component READMEs for detailed information
