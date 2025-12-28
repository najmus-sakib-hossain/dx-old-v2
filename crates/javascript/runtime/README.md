# DX JavaScript Runtime

JavaScript/TypeScript runtime with JIT compilation.

## Installation

```bash
cargo build --release -p dx-js-runtime
```

## Usage

```bash
# Run JavaScript
dx-js script.js

# Run TypeScript (types stripped)
dx-js app.ts

# Interactive REPL
dx-js

# Debug with Chrome DevTools
dx-js --inspect script.js
dx-js --inspect=9230 script.js
dx-js --inspect-brk script.js  # Break on first line
```

## Language Features

| Feature | Status |
|---------|--------|
| Variables (let, const, var) | ✅ |
| Functions (declarations, expressions, arrow) | ✅ |
| Closures | ✅ |
| Classes (inheritance, static, getters/setters) | ✅ |
| Control flow (if/else, for, while, switch, try/catch) | ✅ |
| Async/await | ✅ |
| Promises | ✅ |
| ES Modules (import/export) | ✅ |
| CommonJS (require/module.exports) | ✅ |
| Dynamic import() | ✅ |
| Destructuring | ✅ |
| Spread/rest operators | ✅ |
| Template literals | ✅ |
| TypeScript | ✅ (types stripped) |

## Runtime Features

| Feature | Status |
|---------|--------|
| console API | ✅ |
| setTimeout/setInterval | ✅ |
| Promises | ✅ |
| Event loop (microtasks/macrotasks) | ✅ |
| Garbage collection | ✅ |
| REPL | ✅ |
| Debugger (Chrome DevTools Protocol) | ✅ |
| .env file loading | ✅ |
| JSON imports | ✅ |
| WASM imports | ✅ |

## Node.js Compatibility

| Module | Status |
|--------|--------|
| fs | ✅ (readFile, writeFile, readdir, stat, mkdir, rm) |
| path | ✅ (join, resolve, dirname, basename, extname, parse) |
| process | ✅ (env, argv, cwd, exit, platform, arch) |
| http | ✅ (basic server/client) |
| crypto | ✅ (basic hashing) |
| events | ✅ (EventEmitter) |
| child_process | ✅ (spawn, exec) |

## Examples

### Basic

```javascript
const add = (a, b) => a + b;
console.log(add(1, 2)); // 3
```

### Async/Await

```javascript
async function fetchData() {
  const response = await fetch('https://api.example.com/data');
  return response.json();
}
```

### Classes

```javascript
class Animal {
  constructor(name) {
    this.name = name;
  }
}

class Dog extends Animal {
  speak() {
    console.log(`${this.name} barks`);
  }
}

new Dog('Rex').speak();
```

### Modules

```javascript
// math.js
export const add = (a, b) => a + b;

// main.js
import { add } from './math.js';
console.log(add(1, 2));
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `DX_DEBUG` | Enable debug output |
| `DX_CACHE_DIR` | Custom cache directory |
| `DX_NO_CACHE` | Disable code cache |
| `NODE_ENV` | Environment for .env loading |

## .env File Loading

Automatically loads environment files in order:
1. `.env`
2. `.env.local`
3. `.env.{NODE_ENV}` (e.g., `.env.production`)
4. `.env.{NODE_ENV}.local`

## Architecture

- Parser: OXC (fast JS/TS parsing)
- Compiler: Cranelift JIT (native code generation)
- Memory: Arena allocator with generational GC
- Cache: Persistent code cache

## License

MIT OR Apache-2.0
