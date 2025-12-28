# Getting Started with DX

DX is a fast JavaScript/TypeScript toolchain written in Rust.

## Prerequisites

- Rust 1.70+ ([rustup.rs](https://rustup.rs))

## Installation

```bash
# Clone and build
git clone <repo>
cd dx-javascript
cargo build --release
```

Binaries in `target/release/`:
- `dx` - Package manager
- `dx-js` - Runtime
- `dx-bundle` - Bundler
- `dx-test` - Test runner

## Package Manager

```bash
# Create project
mkdir my-project && cd my-project
echo '{"name":"my-project","version":"1.0.0","dependencies":{}}' > package.json

# Add packages
./target/release/dx add lodash
./target/release/dx add react
./target/release/dx add typescript --dev

# Install
./target/release/dx install
```

## Runtime

```bash
# Create script
cat > script.js << 'EOF'
let x = 10;
let y = 20;
console.log(x + y);
console.log(x * y);
EOF

# Run
./target/release/dx-js script.js
```

Output:
```
30
200
```

## Bundler

```bash
# Create entry
mkdir -p src
cat > src/index.js << 'EOF'
export const add = (a, b) => a + b;
console.log(add(1, 2));
EOF

# Bundle
./target/release/dx-bundle bundle src/index.js -o dist/bundle.js
```

## Test Runner

```bash
# Create test
mkdir -p tests
cat > tests/math.test.js << 'EOF'
test('addition', () => {
  expect(1 + 1).toBe(2);
});
EOF

# Run
./target/release/dx-test
```

## Next Steps

- See [BENCHMARKS.md](./BENCHMARKS.md) for performance data
- See [API_REFERENCE.md](./API_REFERENCE.md) for API docs
- Check component READMEs for details
