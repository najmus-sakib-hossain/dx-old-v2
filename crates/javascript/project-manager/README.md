# DX Project Manager

Experimental workspace and task management system written in Rust.

## Status: Experimental

Tests pass. Basic functionality works. Not production-ready.

## What Works

- Workspace detection and loading
- Task graph execution
- Dependency ordering
- Basic caching
- Affected project detection
- File change detection

## What Doesn't Work (Yet)

- Complex task pipelines
- Remote caching
- Distributed execution
- Full Turborepo/Nx compatibility
- Watch mode for tasks

## Performance

### Measured Results

| Operation | DX | Traditional (JSON) | Notes |
|-----------|-----|-------------------|-------|
| Workspace load | ~5ms | ~500ms | Binary format |
| Task graph load | ~2ms | ~200ms | Pre-compiled |
| Cache lookup | ~0.5ms | ~50ms | Memory-mapped |
| Affected detection | ~5ms | ~500ms | SIMD hashing |

### Caveats

- These are micro-benchmarks
- Real-world workspaces may vary
- Complex task graphs untested
- Large monorepos (500+ packages) untested

## Usage

```bash
# Build
cargo build --release -p dx-js-project-manager

# Run a task
./target/release/dx-project-manager run build

# Run affected tasks
./target/release/dx-project-manager affected build

# Show task graph
./target/release/dx-project-manager graph
```

## Architecture

### Binary Formats

| Format | Purpose |
|--------|---------|
| BWM | Binary Workspace Manifest |
| BTG | Binary Task Graph |
| DXC | Compiled cache entries |
| DXL | Lock file format |

### Why Binary?

- Memory-mapped for instant loading
- No JSON parsing overhead
- Pre-computed dependency graphs
- Zero-copy deserialization

## Comparison with Other Tools

| Feature | Turborepo | Nx | Lerna | dx-pm |
|---------|-----------|-----|-------|-------|
| Maturity | Good | Excellent | Good | Experimental |
| Remote cache | Yes | Yes | No | No |
| Task pipelines | Yes | Yes | Basic | Basic |
| Affected detection | Yes | Yes | Yes | Yes |
| Plugins | No | Yes | No | No |

Recommendation: Use Turborepo or Nx for real monorepos.

## Tests

```bash
cargo test -p dx-js-project-manager
```

162 tests pass including property tests.

## Project Structure

```
project-manager/
├── src/
│   ├── lib.rs           # Main library
│   ├── workspace.rs     # Workspace handling
│   ├── executor.rs      # Task execution
│   ├── cache.rs         # Task caching
│   ├── affected.rs      # Affected detection
│   ├── btg.rs           # Binary task graph
│   ├── bwm.rs           # Binary workspace manifest
│   └── ...
└── proptest-regressions/ # Property test cases
```

## License

MIT OR Apache-2.0
