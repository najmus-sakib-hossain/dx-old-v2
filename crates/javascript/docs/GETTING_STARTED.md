# Getting Started

## Prerequisites

- Rust 1.70+ ([rustup.rs](https://rustup.rs))
- Git

## Installation

```bash
git clone <repository>
cd dx-javascript
cargo build --release
```

Binaries are built to `target/release/`:
- `dx` - Package manager
- `dx-js` - Runtime
- `dx-bundle` - Bundler
- `dx-test` - Test runner

## Package Manager

### Create a Project

```bash
mkdir my-project && cd my-project
dx init
```

### Add Dependencies

```bash
dx add lodash
dx add react react-dom
dx add typescript --dev
```

### Install Dependencies

```bash
dx install
```

### Run Scripts

```bash
dx run build
dx run test
```

## Runtime

### Run JavaScript

```bash
dx-js script.js
```

### Run TypeScript

```bash
dx-js app.ts
```

### Interactive REPL

```bash
dx-js
```

### Example Script

```javascript
// script.js
const add = (a, b) => a + b;
console.log(add(1, 2)); // 3

async function main() {
  const data = await fetch('https://api.example.com/data');
  console.log(await data.json());
}

main();
```

## Bundler

### Bundle a File

```bash
dx-bundle bundle src/index.ts -o dist/bundle.js
```

### With Options

```bash
dx-bundle bundle src/index.ts \
  --output dist/bundle.js \
  --format esm \
  --minify \
  --sourcemap
```

### Watch Mode

```bash
dx-bundle bundle src/index.ts -o dist/bundle.js --watch
```

## Test Runner

### Create a Test

```javascript
// tests/math.test.js
describe('Math', () => {
  test('adds numbers', () => {
    expect(1 + 1).toBe(2);
  });
});
```

### Run Tests

```bash
dx-test
```

### With Coverage

```bash
dx-test --coverage
```

## Next Steps

- [API Reference](./API_REFERENCE.md) - Detailed API documentation
- [Benchmarks](./BENCHMARKS.md) - Performance information
- Component READMEs for specific features
