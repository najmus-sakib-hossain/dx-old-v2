# DX Project Manager

Workspace and task management system written in Rust.

## Status: Beta

162 tests pass including property tests.

## Features

- ✅ Workspace detection
- ✅ Task graph execution
- ✅ Dependency ordering
- ✅ Task caching
- ✅ Affected detection
- ✅ File change detection

## Usage

```bash
# Build
cargo build --release -p dx-js-project-manager

# Run task
./target/release/dx-project-manager run build

# Affected tasks
./target/release/dx-project-manager affected build

# Show graph
./target/release/dx-project-manager graph
```

## Architecture

Uses binary formats for fast loading:

| Format | Purpose |
|--------|---------|
| BWM | Binary Workspace Manifest |
| BTG | Binary Task Graph |
| DXC | Cache entries |

## Tests

```bash
cargo test -p dx-js-project-manager  # 162 tests pass
```

## License

MIT OR Apache-2.0
