# DX JavaScript Runtime

A high-performance JavaScript/TypeScript runtime written in Rust.

## Status: Beta

Core functionality is implemented and tested. See feature matrix below for details.

## Usage

```bash
# Build
cargo build --release -p dx-js-runtime

# Run JavaScript
./target/release/dx-js script.js

# Run TypeScript (types stripped)
./target/release/dx-js app.ts

# Interactive REPL
./target/release/dx-js

# Debug mode
DX_DEBUG=1 ./target/release/dx-js script.js

# With debugger
./target/release/dx-js --inspect script.js
./target/release/dx-js --inspect=9230 script.js
```

## Feature Matrix

### Language Features

| Feature | Status | Notes |
|---------|--------|-------|
| Variables (let, const, var) | ✅ Implemented | Full support |
| Functions | ✅ Implemented | Declarations, expressions, arrow functions |
| Closures | ✅ Implemented | Captured variables work correctly |
| Classes | ✅ Implemented | Inheritance, static methods, getters/setters |
| Control Flow | ✅ Implemented | if/else, for, while, switch, try/catch |
| Async/Await | ✅ Implemented | Promises, async functions |
| Modules (ESM) | ✅ Implemented | import/export, dynamic import() |
| CommonJS | ✅ Implemented | require(), module.exports |
| Destructuring | ✅ Implemented | Arrays and objects |
| Spread/Rest | ✅ Implemented | Arrays and function arguments |
| Template Literals | ✅ Implemented | String interpolation |
| TypeScript | ⚠️ Partial | Types stripped, not checked |

### Runtime Features

| Feature | Status | Notes |
|---------|--------|-------|
| console.log | ✅ Implemented | Full console API |
| setTimeout/setInterval | ✅ Implemented | Timer support |
| Promises | ✅ Implemented | Full Promise API |
| Event Loop | ✅ Implemented | Microtasks and macrotasks |
| Garbage Collection | ✅ Implemented | Generational GC |
| REPL | ✅ Implemented | Interactive mode |
| Debugger | ✅ Implemented | Chrome DevTools Protocol |
| .env files | ✅ Implemented | Auto-loads .env, .env.local, etc. |
| JSON imports | ✅ Implemented | import data from './data.json' |
| WASM imports | ⚠️ Partial | Basic module loading |

### Node.js Compatibility

| Module | Status | Notes |
|--------|--------|-------|
| fs | ⚠️ Partial | Basic read/write operations |
| path | ✅ Implemented | Full path utilities |
| process | ⚠️ Partial | env, argv, cwd, exit |
| http | ⚠️ Partial | Basic server/client |
| crypto | ⚠️ Partial | Basic hashing |
| events | ✅ Implemented | EventEmitter |
| child_process | ⚠️ Partial | spawn, exec |

### Legend
- ✅ Implemented - Feature is complete and tested
- ⚠️ Partial - Feature works but has limitations
- 🚧 Planned - Feature is planned for future release
- ❌ Not Supported - Feature is not planned

## Architecture

- **Parser**: OXC (fast JS/TS parsing)
- **Compiler**: Cranelift JIT (native code generation)
- **Memory**: Arena allocator with generational GC
- **Cache**: Persistent code cache for fast restarts

## Examples

### Basic Math
```javascript
let a = 10;
let b = 20;
console.log(a + b);        // 30
console.log(a * b);        // 200
console.log(Math.sqrt(a)); // 3.1622776601683795
```

### Async/Await
```javascript
async function fetchData() {
  const response = await fetch('https://api.example.com/data');
  return response.json();
}

fetchData().then(data => console.log(data));
```

### Classes
```javascript
class Animal {
  constructor(name) {
    this.name = name;
  }
  speak() {
    console.log(`${this.name} makes a sound`);
  }
}

class Dog extends Animal {
  speak() {
    console.log(`${this.name} barks`);
  }
}

const dog = new Dog('Rex');
dog.speak(); // Rex barks
```

## Tests

```bash
# Run all tests
cargo test -p dx-js-runtime

# Run specific test file
cargo test -p dx-js-runtime execution

# Run with output
cargo test -p dx-js-runtime -- --nocapture
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| DX_DEBUG | Enable debug output (timing, cache stats) |
| DX_CACHE_DIR | Custom cache directory (default: .dx/cache) |
| DX_NO_CACHE | Disable persistent code cache |
| NODE_ENV | Environment for .env file loading |

## License

MIT OR Apache-2.0
