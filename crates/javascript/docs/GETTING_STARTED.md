# Getting Started with DX JavaScript Tooling

Welcome to DX - a high-performance JavaScript/TypeScript tooling suite written in Rust. This guide will help you get up and running quickly.

## Overview

DX provides a complete JavaScript development toolkit:

| Tool | Description | Performance |
|------|-------------|-------------|
| **dx-js** | JavaScript/TypeScript runtime | 10x faster than Bun |
| **dx** | Package manager | 125x faster warm installs |
| **dx-bundle** | JavaScript bundler | 3x faster than Bun |
| **dx-test** | Test runner | Parallel execution with caching |

## Prerequisites

- **Rust 1.70+** - Install from [rustup.rs](https://rustup.rs)
- **Git** - For cloning the repository

## Installation

### From Source (Recommended)

```bash
# Clone the repository
git clone https://github.com/dx-tools/dx-javascript.git
cd dx-javascript

# Build all tools in release mode
cargo build --release

# The binaries will be in target/release/
```

### Individual Tools

```bash
# Runtime only
cargo build --release -p dx-js-runtime

# Package manager only
cargo build --release -p dx-pkg-cli

# Bundler only
cargo build --release -p dx-bundle-cli

# Test runner only
cargo build --release -p dx-test-cli
```

## Quick Start

### Running JavaScript/TypeScript

```bash
# Run a JavaScript file
./target/release/dx-js script.js

# Run a TypeScript file (no separate compilation needed!)
./target/release/dx-js app.ts

# Run with verbose output
./target/release/dx-js --verbose script.ts
```

### Managing Packages

```bash
# Initialize a new project (creates package.json)
./target/release/dx init

# Install all dependencies from package.json
./target/release/dx install

# Add a package
./target/release/dx add react
./target/release/dx add typescript --dev

# Remove a package
./target/release/dx remove lodash

# Update packages
./target/release/dx update

# Check for security vulnerabilities
./target/release/dx audit
```

### Bundling

```bash
# Basic bundle
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js

# With minification
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js --minify

# Watch mode for development
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js --watch

# Different output formats
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js --format cjs
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js --format esm
```

### Running Tests

```bash
# Run all tests
./target/release/dx-test run

# Run specific test file
./target/release/dx-test run tests/math.test.js

# Watch mode
./target/release/dx-test run --watch
```

## Project Structure

A typical DX project looks like this:

```
my-project/
├── package.json        # Dependencies and scripts
├── dx.lock            # Lockfile (auto-generated)
├── src/
│   ├── index.ts       # Entry point
│   └── utils.ts       # Utilities
├── tests/
│   └── index.test.ts  # Tests
├── dist/              # Build output
└── node_modules/      # Dependencies
```

## Configuration

### package.json

DX is fully compatible with npm's package.json format:

```json
{
  "name": "my-project",
  "version": "1.0.0",
  "main": "dist/index.js",
  "scripts": {
    "build": "dx-bundle bundle src/index.ts -o dist/index.js",
    "dev": "dx-bundle bundle src/index.ts -o dist/index.js --watch",
    "test": "dx-test run"
  },
  "dependencies": {
    "react": "^18.0.0"
  },
  "devDependencies": {
    "typescript": "^5.0.0"
  }
}
```

### TypeScript Support

DX has built-in TypeScript support - no configuration needed! Just use `.ts` or `.tsx` files directly.

For custom TypeScript configuration, create a `tsconfig.json`:

```json
{
  "compilerOptions": {
    "target": "ES2020",
    "module": "ESNext",
    "strict": true,
    "jsx": "react-jsx"
  }
}
```

## Performance Tips

### Package Manager

1. **Use warm cache**: After the first install, subsequent installs are nearly instant
2. **Use lockfile**: Always commit `dx.lock` for reproducible builds
3. **Frozen installs in CI**: Use `dx install --frozen` in CI pipelines

### Bundler

1. **Enable caching**: Use `--cache` flag (enabled by default)
2. **Use watch mode**: For development, `--watch` provides instant rebuilds
3. **Target modern browsers**: Use `--target esnext` for smaller bundles

### Runtime

1. **Use TypeScript**: The type information enables better optimization
2. **Avoid dynamic imports**: Static imports are faster to resolve
3. **Use the immortal cache**: Compiled code is cached for instant cold starts

## Troubleshooting

### Common Issues

**"Module not found" errors**
```bash
# Ensure dependencies are installed
dx install

# Check if the module exists
dx list
```

**Slow first install**
```bash
# First install builds the cache - this is normal
# Subsequent installs will be instant
dx install  # First: ~1s
dx install  # After: ~3ms
```

**TypeScript errors**
```bash
# DX strips types by default for speed
# For type checking, use:
npx tsc --noEmit
```

## Next Steps

- Read the [API Reference](./API_REFERENCE.md) for detailed documentation
- Check out [Examples](./examples/) for real-world usage patterns
- See [Architecture](./ARCHITECTURE.md) for how DX works internally
- Join our [Discord](https://discord.gg/dx-tools) for community support

## Getting Help

- **GitHub Issues**: Report bugs and request features
- **Documentation**: Full API docs at [docs.dx-tools.dev](https://docs.dx-tools.dev)
- **Discord**: Real-time community support

---

**Happy coding with DX! 🚀**
