# DX JavaScript Tooling API Reference

This document provides a comprehensive API reference for all DX tools.

## Table of Contents

- [Runtime API](#runtime-api)
- [Package Manager API](#package-manager-api)
- [Bundler API](#bundler-api)
- [Core Types](#core-types)

---

## Runtime API

### DxRuntime

The main runtime entry point for executing JavaScript/TypeScript code.

```rust
use dx_js_runtime::{DxRuntime, DxConfig, DxResult, Value};

// Create runtime with default config
let mut runtime = DxRuntime::new()?;

// Create runtime with custom config
let config = DxConfig {
    cache_dir: PathBuf::from(".dx/cache"),
    type_check: true,
    speculation: false,
    workers: 4,
    arena_size: 256 * 1024 * 1024,
};
let mut runtime = DxRuntime::with_config(config)?;
```

#### Methods

| Method | Description | Returns |
|--------|-------------|---------|
| `new()` | Create runtime with defaults | `DxResult<DxRuntime>` |
| `with_config(config)` | Create with custom config | `DxResult<DxRuntime>` |
| `run_file(path)` | Execute a file | `DxResult<Value>` |
| `run_sync(source, filename)` | Execute source code | `DxResult<Value>` |
| `compile(source, filename)` | Compile without executing | `DxResult<CompiledModule>` |
| `cache_stats()` | Get cache statistics | `CacheStats` |

### DxConfig

Configuration options for the runtime.

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `cache_dir` | `PathBuf` | `.dx/cache` | Directory for compiled code cache |
| `type_check` | `bool` | `true` | Enable TypeScript type checking |
| `speculation` | `bool` | `false` | Enable speculative execution |
| `workers` | `usize` | CPU count | Number of worker threads |
| `arena_size` | `usize` | 256MB | Arena size per worker |

### Value

JavaScript values in Rust.

```rust
use dx_js_runtime::Value;

// Create values
let num = Value::Number(42.0);
let str = Value::String("hello".to_string());
let arr = Value::Array(vec![Value::Number(1.0), Value::Number(2.0)]);
let obj = Value::Object(Object::new());

// Check types
value.is_number();
value.is_string();
value.is_array();
value.is_object();
value.is_null();
value.is_undefined();
```

### Console API

Complete console implementation.

```rust
use dx_js_runtime::runtime::console::*;

// Timers
console_time("label");
let elapsed = console_time_end("label");  // Returns Option<f64> (ms)
console_time_log("label", &[]);

// Counters
let count = console_count("label");  // Returns u32
console_count_reset("label");

// Groups
console_group(Some("Group Name"));
console_group_end();

// Assertions
console_assert(condition, &[Value::String("message".into())]);

// Logging
console_log(&[Value::String("message".into())]);
console_warn(&[Value::String("warning".into())]);
console_error(&[Value::String("error".into())]);
console_info(&[Value::String("info".into())]);
console_debug(&[Value::String("debug".into())]);
console_table(&Value::Array(vec![]));
```

### Promise API

Promise combinators for async operations.

```rust
use dx_js_runtime::runtime::async_runtime::{Promise, PromiseAPI};

// Create promises
let resolved = PromiseAPI::resolve(Value::Number(42.0));
let rejected = PromiseAPI::reject(Value::String("error".into()));

// Combinators
let all = PromiseAPI::all(vec![p1, p2, p3]);
let race = PromiseAPI::race(vec![p1, p2, p3]);
let all_settled = PromiseAPI::all_settled(vec![p1, p2, p3]);
let any = PromiseAPI::any(vec![p1, p2, p3]);

// Check state
promise.is_settled();
promise.is_fulfilled();
promise.is_rejected();
promise.get_value();   // Option<&Value>
promise.get_reason();  // Option<&Value>
```

### Timer API

setTimeout/setInterval implementation.

```rust
use dx_js_runtime::runtime::async_runtime::{EventLoop, TimerAPI};

let mut event_loop = EventLoop::new();

// Set timers
let timeout_id = TimerAPI::set_timeout(&mut event_loop, callback, 1000);
let interval_id = TimerAPI::set_interval(&mut event_loop, callback, 500);

// Clear timers
TimerAPI::clear_timeout(&mut event_loop, timeout_id);
TimerAPI::clear_interval(&mut event_loop, interval_id);

// Run event loop
event_loop.run();
```

---

## Package Manager API

### Version

Semantic version handling.

```rust
use dx_pkg_core::version::{Version, VersionConstraint};

// Create versions
let v = Version::new(1, 2, 3);
let v = Version::parse("1.2.3")?;
let v = Version::parse("v4.17.21")?;

// Compare versions
assert!(Version::new(1, 0, 0) < Version::new(2, 0, 0));

// Encode/decode for storage
let encoded = encode_version(&v);  // u64
let decoded = decode_version(encoded);
```

### VersionConstraint

Version constraint parsing and matching.

```rust
use dx_pkg_core::version::{Version, VersionConstraint};

// Parse constraints
let exact = VersionConstraint::parse("1.2.3")?;
let caret = VersionConstraint::parse("^1.2.3")?;
let tilde = VersionConstraint::parse("~1.2.3")?;
let range = VersionConstraint::parse(">=1.0.0 <2.0.0")?;
let or = VersionConstraint::parse("^1.0.0 || ^2.0.0")?;
let any = VersionConstraint::parse("*")?;

// Check if version matches
constraint.matches(&Version::new(1, 5, 0));  // bool
```

#### Constraint Types

| Syntax | Example | Matches |
|--------|---------|---------|
| Exact | `1.2.3` | Only 1.2.3 |
| Caret | `^1.2.3` | >=1.2.3 <2.0.0 |
| Tilde | `~1.2.3` | >=1.2.3 <1.3.0 |
| Range | `>=1.0.0` | >=1.0.0 |
| Hyphen | `1.0.0 - 2.0.0` | >=1.0.0 <=2.0.0 |
| OR | `^1.0.0 \|\| ^2.0.0` | Either range |
| Any | `*` or `latest` | Any version |

### Hash Functions

Fast content hashing.

```rust
use dx_pkg_core::hash::{xxhash64, xxhash128, ContentHash};

// Hash data
let hash64 = xxhash64(data);   // u64
let hash128 = xxhash128(data); // u128

// Content hash for packages
let content_hash = ContentHash::compute(data);
```

### Platform Utilities

Cross-platform path and symlink handling.

```rust
use dx_pkg_core::platform::*;

// Path normalization
let normalized = normalize_path(path);
let unix_path = to_unix_path(path);

// Safety check
if is_safe_path(path) {
    // Path doesn't escape root
}

// Symlinks
create_symlink(source, target)?;  // Unix symlink
create_junction(source, target)?; // Windows junction
```

---

## Bundler API

### BundleConfig

Configuration for bundling.

```rust
use dx_bundle_core::{BundleConfig, ModuleFormat, Target};

let config = BundleConfig {
    entry: PathBuf::from("src/index.ts"),
    output: PathBuf::from("dist/bundle.js"),
    format: ModuleFormat::ESM,
    target: Target::ES2020,
    minify: true,
    sourcemap: true,
    ..Default::default()
};
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `entry` | `PathBuf` | required | Entry point file |
| `output` | `PathBuf` | required | Output file path |
| `format` | `ModuleFormat` | `ESM` | Output format |
| `target` | `Target` | `ESNext` | Target environment |
| `minify` | `bool` | `false` | Enable minification |
| `sourcemap` | `bool` | `true` | Generate source maps |

### ModuleFormat

Output module formats.

| Format | Description |
|--------|-------------|
| `ESM` | ES Modules (import/export) |
| `CJS` | CommonJS (require/exports) |
| `IIFE` | Immediately Invoked Function Expression |
| `UMD` | Universal Module Definition |

### FileWatcher

File system watching for development.

```rust
use dx_bundle_core::{FileWatcher, WatchConfig};

// Create watcher
let config = WatchConfig {
    debounce_ms: 100,
    extensions: vec!["js", "ts", "tsx"].into_iter().map(String::from).collect(),
    ignore_dirs: vec!["node_modules", ".git"].into_iter().map(String::from).collect(),
};
let mut watcher = FileWatcher::new(config)?;

// Watch directories
watcher.watch(Path::new("src"))?;

// Wait for changes
let changed_files = watcher.wait_for_changes();
```

### HmrServer

Hot Module Replacement server.

```rust
use dx_bundle_core::{HmrServer, HmrUpdate};

let mut server = HmrServer::new();

// Register client
let rx = server.register_client();

// Notify clients of update
server.notify(HmrUpdate {
    module_id: "src/app.tsx".to_string(),
    hash: "abc123".to_string(),
    full_reload: false,
    changed_files: vec![PathBuf::from("src/app.tsx")],
}).await;

// Get client count
let count = server.client_count();
```

### Module Resolution

AST-based module resolution.

```rust
use dx_bundle_core::resolve::{ModuleResolver, ResolveConditions, parse_module};

// Parse module for imports/exports
let result = parse_module(source, filename)?;
for import in result.imports {
    println!("Import: {} from {}", import.name, import.source);
}

// Resolve module paths
let resolver = ModuleResolver::new(root_dir);
let resolved = resolver.resolve("./utils", "src/index.ts", &conditions)?;
```

---

## Core Types

### Error Types

Unified error handling across all tools.

```rust
use dx_js_runtime::error::{DxError, DxResult};

// Error variants
DxError::ParseError(message)
DxError::TypeError { message }
DxError::ReferenceError { name }
DxError::SyntaxError { message, line, column }
DxError::ModuleNotFound(specifier)
DxError::PackageInstallError { package, version, reason, suggestion }
DxError::NetworkError { message, url }

// Helper constructors
DxError::not_a_function("undefined")
DxError::cannot_read_property("foo", "null")
DxError::json_parse_error("Unexpected token", 5, 10)
DxError::module_not_found_detailed("lodash", "./src/index.js", &searched_paths)

// User-friendly messages
let message = error.user_message();
```

### ContentHash

Content-addressable hashing for caching.

```rust
use dx_bundle_core::ContentHash;

// Compute hash
let hash = ContentHash::compute(data);

// Compare hashes
if hash1 == hash2 {
    // Content is identical
}

// Use as cache key
cache.get(&hash);
cache.store(&hash, data);
```

---

## CLI Reference

### dx-js (Runtime)

```bash
dx-js [OPTIONS] <FILE>

Arguments:
  <FILE>  JavaScript/TypeScript file to run

Options:
  -v, --verbose  Enable verbose output
  --version      Show version
  -h, --help     Show help
```

### dx (Package Manager)

```bash
dx <COMMAND>

Commands:
  install   Install dependencies from package.json
  add       Add a package to dependencies
  remove    Remove a package
  update    Update packages to latest compatible versions
  list      List installed packages
  outdated  Show packages with newer versions available
  audit     Check for security vulnerabilities
  version   Show version

Global Options:
  -v, --verbose  Enable verbose output
```

### dx-bundle (Bundler)

```bash
dx-bundle bundle <ENTRY> [OPTIONS]

Arguments:
  <ENTRY>  Entry point file

Options:
  -o, --output <FILE>    Output file [default: dist/bundle.js]
  -f, --format <FORMAT>  Module format (esm/cjs/iife/umd) [default: esm]
  -t, --target <TARGET>  Target environment [default: esnext]
  -m, --minify           Enable minification
  --sourcemap            Generate source maps [default: true]
  -w, --watch            Watch for changes
  --cache                Enable cache [default: true]
  --cache-dir <DIR>      Cache directory [default: .dx-cache]
  -j, --threads <N>      Number of threads [default: auto]
```

---

## See Also

- [Getting Started Guide](./GETTING_STARTED.md)
- [Architecture Overview](./ARCHITECTURE.md)
- [Performance Benchmarks](./BENCHMARKS.md)
