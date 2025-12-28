# DX Package Manager

Experimental package manager written in Rust with binary-first architecture.

## Status: Experimental

Tests pass, but npm compatibility is incomplete. Not recommended for production use.

## What Works

- Installing packages from npm registry
- Basic dependency resolution
- Lock file generation (dx.lock)
- Content-addressable storage
- Symlink/junction-based node_modules

## What Doesn't Work (Yet)

- `||` (OR) version constraints
- npm lifecycle scripts (postinstall, etc.)
- Private registry authentication
- Workspaces (partial)
- Peer dependencies (partial)
- Optional dependencies
- Many edge cases in version resolution

## Performance Reality

### Measured Results (December 2025)

| Scenario | DX | Bun | npm | Notes |
|----------|-----|-----|-----|-------|
| Cold install (lodash) | ~1.1s | ~700ms | ~5s | First install, no cache |
| Warm install (lodash) | ~3ms | ~345ms | ~3s | Package already cached |
| Cold install (react) | ~2s | ~2.3s | ~8s | 8 packages |
| Warm install (react) | ~4ms | ~1s | ~3s | All cached |

### The "125x Faster" Claim

The 125x speedup is real but only applies to warm cache scenarios where:
1. The package is already downloaded and extracted
2. The layout is pre-built in the cache
3. Installation is just creating a single symlink/junction

Cold installs are only ~2x faster than Bun, and sometimes slower.

### Why Warm Installs Are Fast

Traditional package managers (npm/yarn/pnpm/Bun) check each package and copy/link individually - O(n) time.

DX with warm cache hashes the lock file, looks up the pre-built layout, and creates a single symlink - O(1) time.

### Why Cold Installs Are Not That Fast

- Still need to download from npm registry
- Still need to extract tarballs
- Network is the bottleneck, not the package manager

## Usage

```bash
# Build
cargo build --release -p dx-pkg-cli

# Install dependencies
./target/release/dx install

# Add a package
./target/release/dx add lodash

# Remove a package
./target/release/dx remove lodash
```

## Comparison with Other Package Managers

| Feature | npm | pnpm | Bun | dx |
|---------|-----|------|-----|-----|
| Maturity | Excellent | Excellent | Good | Experimental |
| npm compat | 100% | 99% | 95% | ~70% |
| Workspaces | Yes | Yes | Yes | Partial |
| Lifecycle scripts | Yes | Yes | Yes | No |
| Private registries | Yes | Yes | Yes | No |

Recommendation: Use pnpm or Bun for real projects.

## Tests

```bash
cargo test --workspace
```

## License

MIT OR Apache-2.0
