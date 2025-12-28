# Getting Started with DX JavaScript Tooling

DX is an experimental JavaScript/TypeScript tooling suite written in Rust. This guide helps you try it out.

## Warning

**This is experimental software.** It's not production-ready. Use for learning and experimentation only.

## What You Get

| Tool | What It Does | Status |
|------|--------------|--------|
| dx-js | Run JS/TS files | Experimental |
| dx | Install npm packages | Experimental |
| dx-bundle | Bundle JS projects | Experimental |
| dx-test | Run tests | Experimental |

## Prerequisites

- Rust 1.70+ ([rustup.rs](https://rustup.rs))
- Git

## Installation

```bash
# Clone the repository
git clone <repo-url>
cd dx-javascript

# Build all tools (takes a few minutes)
cargo build --release
```

Binaries will be in `target/release/`.

## Quick Start

### Running JavaScript/TypeScript

```bash
# Run a JavaScript file
./target/release/dx-js script.js

# Run a TypeScript file (types are stripped, not checked)
./target/release/dx-js app.ts
```

**Limitations:**
- Not all Node.js APIs work
- Complex TypeScript may fail
- No debugger support

### Installing Packages

```bash
# Install dependencies from package.json
./target/release/dx install

# Add a package
./target/release/dx add lodash
```

**Limitations:**
- Some packages won't work (postinstall scripts, etc.)
- Private registries not supported
- Version constraints with `||` not fully supported

### Bundling

```bash
# Bundle a project
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js

# With minification
./target/release/dx-bundle bundle src/index.ts -o dist/bundle.js --minify
```

**Limitations:**
- No code splitting
- Basic tree shaking only
- Some npm packages won't bundle correctly

### Running Tests

```bash
# Run tests
./target/release/dx-test
```

**Limitations:**
- Simple assertions only
- No mocking
- No code coverage

## Project Structure

A typical project:

```
my-project/
├── package.json
├── dx.lock          # Generated lock file
├── src/
│   └── index.ts
├── tests/
│   └── index.test.js
└── node_modules/    # Installed packages
```

## When to Use DX

**Good for:**
- Learning how JS tooling works
- Experimenting with Rust-based tools
- Simple scripts and projects
- Benchmarking specific operations

**Not good for:**
- Production applications
- Projects with complex dependencies
- Anything requiring full Node.js compatibility

## Comparison with Alternatives

| Need | Use This Instead |
|------|------------------|
| Production runtime | Bun or Node.js |
| Package management | pnpm or Bun |
| Bundling | esbuild or Bun |
| Testing | Vitest or Bun test |

## Troubleshooting

### "Module not found"

```bash
# Make sure packages are installed
./target/release/dx install
```

### TypeScript errors

DX strips types without checking them. For type checking:
```bash
npx tsc --noEmit
```

### Package won't install

Some packages require:
- Lifecycle scripts (not supported)
- Native modules (not supported)
- Specific Node.js APIs (may not be implemented)

Try using npm/pnpm instead.

### Build fails

```bash
# Make sure Rust is up to date
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

## Getting Help

- Check the component READMEs for specific limitations
- Look at the tests for usage examples
- File issues on GitHub for bugs

## Next Steps

- Read [BENCHMARKS.md](./BENCHMARKS.md) for performance details
- Read [API_REFERENCE.md](./API_REFERENCE.md) for API documentation
- Check individual component READMEs for details

## License

MIT OR Apache-2.0
