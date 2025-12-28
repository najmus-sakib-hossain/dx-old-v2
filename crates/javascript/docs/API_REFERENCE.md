# API Reference

## Package Manager CLI

### Commands

| Command | Description |
|---------|-------------|
| `dx init` | Initialize a new project |
| `dx install` | Install all dependencies |
| `dx add <pkg>` | Add a package |
| `dx add <pkg> --dev` | Add a dev dependency |
| `dx remove <pkg>` | Remove a package |
| `dx update` | Update packages |
| `dx run <script>` | Run a package.json script |
| `dx exec <cmd>` | Run command with node_modules/.bin in PATH |
| `dx dlx <pkg>` | Download and run a package |
| `dx list` | List installed packages |
| `dx outdated` | Show outdated packages |
| `dx audit` | Security audit |

### Version Syntax

| Syntax | Example | Description |
|--------|---------|-------------|
| Exact | `1.2.3` | Exact version |
| Caret | `^1.2.3` | Compatible (>=1.2.3 <2.0.0) |
| Tilde | `~1.2.3` | Patch updates (>=1.2.3 <1.3.0) |
| Range | `>=1.0.0` | Version range |
| Hyphen | `1.0.0 - 2.0.0` | Inclusive range |
| Any | `*` | Any version |

## Runtime CLI

### Commands

```bash
dx-js <file>              # Run a file
dx-js                     # Start REPL
dx-js --inspect <file>    # Debug with DevTools
dx-js --inspect-brk <file> # Break on first line
```

### Environment Variables

| Variable | Description |
|----------|-------------|
| `DX_DEBUG` | Enable debug output |
| `DX_CACHE_DIR` | Custom cache directory |
| `DX_NO_CACHE` | Disable code cache |
| `NODE_ENV` | Environment for .env loading |

### Rust API

```rust
use dx_js_runtime::{DxRuntime, DxConfig};

// Create runtime
let mut runtime = DxRuntime::new()?;

// Run a file
let result = runtime.run_file("script.js")?;

// Run source code
let result = runtime.run_sync("console.log('hello')", "inline.js")?;

// With configuration
let config = DxConfig {
    cache_dir: PathBuf::from(".dx/cache"),
    workers: 4,
    arena_size: 256 * 1024 * 1024,
};
let runtime = DxRuntime::with_config(config)?;
```

## Bundler CLI

### Commands

```bash
dx-bundle bundle <entry> -o <output>
dx-bundle cache           # Show cache stats
dx-bundle clear           # Clear cache
```

### Options

| Option | Default | Description |
|--------|---------|-------------|
| `--output, -o` | `dist/bundle.js` | Output file |
| `--format, -f` | `esm` | Output format (esm, cjs, iife, umd) |
| `--minify, -m` | `false` | Minify output |
| `--sourcemap` | `true` | Generate source maps |
| `--watch, -w` | `false` | Watch mode |
| `--target, -t` | `esnext` | Target environment |

## Test Runner CLI

### Commands

```bash
dx-test                   # Run all tests
dx-test <pattern>         # Filter by pattern
dx-test --watch           # Watch mode
dx-test --verbose         # Verbose output
dx-test --coverage        # With coverage
dx-test --updateSnapshot  # Update snapshots
dx-test cache             # Show cache stats
dx-test clear             # Clear cache
```

### Options

| Option | Description |
|--------|-------------|
| `--watch, -w` | Watch for changes |
| `--verbose, -v` | Verbose output |
| `--coverage` | Generate coverage report |
| `--coverage-threshold <n>` | Minimum coverage percentage |
| `--updateSnapshot, -u` | Update snapshots |

### Test API

```javascript
// Test definition
test('description', () => { ... });
test('description', async () => { ... });

// Grouping
describe('group', () => {
  test('test', () => { ... });
});

// Assertions
expect(value).toBe(expected);
expect(value).toEqual(expected);
expect(value).toBeTruthy();
expect(value).toBeFalsy();
expect(value).toBeNull();
expect(value).toBeUndefined();
expect(value).toContain(item);
expect(fn).toThrow();
expect(value).toMatchSnapshot();

// Mocking
const fn = jest.fn();
jest.spyOn(obj, 'method');
jest.mock('./module');

// Timers
jest.useFakeTimers();
jest.advanceTimersByTime(1000);
jest.runAllTimers();
jest.useRealTimers();
```

## Error Types

```rust
use dx_js_runtime::error::DxError;

DxError::ParseError(message)
DxError::TypeError { message }
DxError::ReferenceError { name }
DxError::ModuleNotFound(specifier)
DxError::PackageInstallError { package, version, reason, suggestion }
```

## See Also

- [Getting Started](./GETTING_STARTED.md)
- [Benchmarks](./BENCHMARKS.md)
