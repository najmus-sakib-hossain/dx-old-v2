# DX Package Manager

Fast npm-compatible package manager with O(1) warm cache installs.

## Status: Beta

All 182 tests pass. Verified working with real npm packages.

## Verified Working

- ✅ lodash
- ✅ react  
- ✅ express
- ✅ axios
- ✅ typescript

## Usage

```bash
# Build
cargo build --release -p dx-pkg-cli

# Add packages
./target/release/dx add lodash
./target/release/dx add react
./target/release/dx add typescript --dev

# Install all dependencies
./target/release/dx install

# Remove package
./target/release/dx remove lodash

# List installed
./target/release/dx list

# Check outdated
./target/release/dx outdated

# Security audit
./target/release/dx audit
```

## Performance

| Operation | Time | Notes |
|-----------|------|-------|
| Warm install | ~2ms | O(1) symlink to cached layout |
| Cold install (single pkg) | ~150ms | Download + extract + link |
| Add package | ~1-2s | Fetch from npm registry |

### How It Works

1. First install downloads and extracts packages to `~/.dx/extracted/`
2. Creates pre-built layout in cache
3. Subsequent installs just symlink to cached layout - O(1)

```
~/.dx/
├── extracted/           # Packages extracted once
│   ├── lodash-4.17.21/
│   └── react-19.2.3/
└── layouts/             # Pre-built node_modules
    └── {hash}/          # Symlinked on install
```

## Features

- ✅ npm registry compatible
- ✅ Semantic versioning (^, ~, ranges)
- ✅ Lock file generation
- ✅ Dev dependencies
- ✅ Content-addressable storage
- ✅ Symlink/junction-based linking

## Limitations

- Single package per `add` command (use multiple commands)
- Some lifecycle scripts may not run
- Private registries not yet supported
- Workspaces partially supported

## Tests

```bash
cargo test --workspace  # 182 tests pass
```

## License

MIT OR Apache-2.0
