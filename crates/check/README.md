# dx-check

A fast, multi-language linter and formatter built in Rust with binary rule serialization.

[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-green.svg)](LICENSE)

## Performance

dx-check is designed for speed. Here are the key performance characteristics:

| Metric | Target | Notes |
|--------|--------|-------|
| Single file check | <5ms | For files under 10KB |
| 100 files | <500ms | Parallel processing |
| 1000 files | <5s | With caching enabled |
| Rule loading | <1ms | Binary rule format |
| Scanner throughput | >1GB/s | SIMD-accelerated |

> **Note**: Performance varies based on file size, rule configuration, and hardware. Run `cargo bench -p dx-check` to measure performance on your system. See [Benchmark Methodology](#benchmark-methodology) for details.

### Running Benchmarks

```bash
# Run all benchmarks
cargo bench -p dx-check

# Run specific benchmark group
cargo bench -p dx-check -- regression

# Compare against other tools (requires ESLint/Biome installed)
cd crates/check/scripts
pwsh benchmark_comparison.ps1
```

## Features

- **Multi-language support**: JavaScript, TypeScript, Python, Go, Rust, PHP, Markdown, TOML, Kotlin, C, C++, CSS, JSON, HTML, YAML
- **Binary rule format**: Fast rule loading via dx-serializer
- **Parallel processing**: Multi-threaded file checking with rayon
- **LSP server**: Real-time diagnostics in your editor
- **Auto-fix**: Automatic fixes for many rules
- **Multiple output formats**: Pretty, compact, JSON, GitHub Actions, JUnit
- **Check and Write modes**: Preview changes before applying or write directly

## Installation

```bash
# Build from source
cargo build -p dx-check --release

# Binary will be at target/release/dx-check
```

## Quick Start

```bash
# Check current directory
dx-check .

# Check with auto-fix
dx-check --fix .

# Check specific files
dx-check src/main.ts src/utils.ts

# Format files (check mode - shows diff without modifying)
dx-check format .

# Format files (write mode - applies changes)
dx-check format --write .

# Lint files
dx-check lint .

# Analyze project
dx-check analyze

# List available rules
dx-check rule list
```

## Multi-Language Support

dx-check provides unified formatting and linting for multiple programming languages through a single CLI interface.

### Supported Languages and Extensions

| Language | Extensions | Formatter | Linter | Type |
|----------|------------|-----------|--------|------|
| **Python** | `.py`, `.pyi` | ruff_python_formatter | Syntax validation | Library |
| **C/C++** | `.c`, `.cpp`, `.cc`, `.cxx`, `.h`, `.hpp`, `.hxx` | clang-format | clang-tidy | External |
| **Go** | `.go` | gofmt.rs | Syntax validation + gold | Library |
| **Rust** | `.rs` | rustfmt | cargo clippy | External |
| **PHP** | `.php` | mago-formatter | mago-linter + semantics | Library |
| **Kotlin** | `.kt`, `.kts` | ktlint | ktlint | External |
| **Markdown** | `.md`, `.markdown` | rumdl | rumdl rules (50+) | Library |
| **TOML** | `.toml` | taplo | taplo parser + DOM | Library |
| **JavaScript/TypeScript** | `.js`, `.jsx`, `.ts`, `.tsx` | oxc | oxc | Native |

### Language-Specific Features

#### Python
- Uses ruff_python_formatter for PEP 8 compliant formatting
- Distinguishes between source files (`.py`) and stub files (`.pyi`)
- Syntax validation via AST parsing

#### C/C++
- Uses clang-format with style detection (`.clang-format` or Google default)
- Uses clang-tidy for comprehensive linting
- Automatic language standard selection: C11 for C files, C++17 for C++ files

#### Go
- Pure Rust implementation via gofmt.rs
- Syntax validation via parser
- Optional gold linter when `go.mod` exists

#### Rust
- Uses rustfmt with config detection (`rustfmt.toml`, `.rustfmt.toml`)
- Uses cargo clippy for linting
- Defaults to Rust edition 2021

#### PHP
- Uses mago-formatter for formatting
- Comprehensive linting via mago-linter and mago-semantics
- Reports parse errors and semantic issues

#### Kotlin
- Uses ktlint for both formatting and linting
- Supports `.kt` (source) and `.kts` (script) files

#### Markdown
- Uses rumdl with 50+ Markdown rules
- Preserves original line endings (LF, CRLF, CR)
- Auto-fix support via FixCoordinator

#### TOML
- Uses taplo for formatting
- Validates syntax and semantics via DOM validation

## CLI Reference

```
dx-check [OPTIONS] [PATHS]... [COMMAND]

Commands:
  check     Check files for issues (default)
  format    Format files
  lint      Lint files for issues (multi-language support)
  init      Initialize configuration
  analyze   Show project analysis
  rule      Manage rules
  cache     Manage cache
  watch     Run in watch mode
  lsp       Start LSP server

Options:
  -f, --fix              Apply safe fixes automatically
  --format <FORMAT>      Output format [pretty, compact, json, github, junit]
  -t, --threads <NUM>    Number of threads (0 = auto)
  -v, --verbose          Enable verbose output
  -q, --quiet            Suppress output except errors
  -c, --config <FILE>    Configuration file path
      --no-cache         Disable caching
  -h, --help             Print help
  -V, --version          Print version
```

### Format Command

```bash
# Check formatting (default - shows diff without modifying files)
dx-check format .

# Apply formatting changes to files
dx-check format --write .

# Format specific files
dx-check format --write src/main.py src/utils.go
```

### Lint Command

```bash
# Lint all supported files
dx-check lint .

# Lint with JSON output
dx-check lint --format json .

# Lint specific files
dx-check lint src/main.rs src/lib.rs
```

### Check Command

```bash
# Check files (lint + format check)
dx-check check .

# Check with auto-fix
dx-check check --fix .

# Check and write formatting changes
dx-check check --write .
```

## External Tool Requirements

Some languages require external tools to be installed. dx-check will attempt automatic installation when tools are missing, or provide installation instructions.

### C/C++ (clang-format, clang-tidy)

**Windows:**
```bash
# Chocolatey
choco install llvm

# Scoop
scoop install llvm
```

**macOS:**
```bash
# Homebrew
brew install llvm

# Xcode Command Line Tools
xcode-select --install
```

**Linux:**
```bash
# Debian/Ubuntu
sudo apt-get install clang-format clang-tidy

# Fedora/RHEL
sudo dnf install clang-tools-extra

# Arch Linux
sudo pacman -S clang
```

### Rust (rustfmt, clippy)

```bash
# Via rustup (all platforms)
rustup component add rustfmt
rustup component add clippy
```

### Kotlin (ktlint)

**Windows:**
```bash
# Chocolatey
choco install ktlint

# Scoop
scoop install ktlint
```

**macOS:**
```bash
# Homebrew
brew install ktlint
```

**Linux:**
```bash
# Snap
sudo snap install ktlint

# Manual
curl -sSLO https://github.com/pinterest/ktlint/releases/download/1.0.0/ktlint
chmod +x ktlint
sudo mv ktlint /usr/local/bin/
```

## Configuration

Create `dx.toml` in your project root:

```toml
[rules]
recommended = true
auto_fix = false

[rules.rules."no-console"]
severity = "warn"

[format]
indent_width = 2
line_width = 80
quote_style = "double"
semicolons = "always"

[cache]
enabled = true
directory = ".dx-cache"

[parallel]
threads = 0  # 0 = auto-detect
```

See [CONFIGURATION.md](docs/CONFIGURATION.md) for full configuration options.

## Built-in Rules

| Rule | Category | Fixable | Description |
|------|----------|---------|-------------|
| `no-console` | suspicious | ✅ | Disallow console statements |
| `no-debugger` | suspicious | ✅ | Disallow debugger statements |
| `no-unused-vars` | correctness | ❌ | Disallow unused variables |
| `eqeqeq` | suspicious | ✅ | Require === and !== |
| `prefer-const` | style | ✅ | Prefer const over let |
| `no-var` | style | ✅ | Disallow var declarations |
| `no-eval` | security | ❌ | Disallow eval() |
| `no-with` | suspicious | ❌ | Disallow with statements |

See [RULES.md](docs/RULES.md) for the complete rule reference.

## Output Formats

```bash
# Pretty (default) - colorized terminal output
dx-check .

# Compact - one line per diagnostic
dx-check --format compact .

# JSON - for programmatic processing
dx-check --format json .

# GitHub Actions annotations
dx-check --format github .

# JUnit XML for CI systems
dx-check --format junit . > results.xml
```

## LSP Server

dx-check includes a Language Server Protocol implementation for IDE integration.

```bash
# Build with LSP support
cargo build -p dx-check --release --features lsp

# Start LSP server
dx-check lsp
```

The LSP server supports:
- Real-time diagnostics as you type
- Quick fixes for auto-fixable rules
- Rule documentation on hover
- Configuration hot-reload

See [EXTENSION.md](docs/EXTENSION.md) for VS Code integration.

## API Usage

```rust
use dx_check::{Checker, CheckerConfig};
use std::path::Path;

// Create checker with default config
let config = CheckerConfig::default();
let checker = Checker::new(config);

// Check a single file
let diagnostics = checker.check_file(Path::new("src/main.ts"))?;

// Check a directory
let result = checker.check_path(Path::new("./src"))?;

println!("Checked {} files", result.files_checked);
println!("Found {} errors, {} warnings", result.error_count(), result.warning_count());
```

## Development

```bash
# Build
cargo build -p dx-check --release

# Test
cargo test -p dx-check --release

# Lint
cargo clippy -p dx-check

# Format
cargo fmt -p dx-check

# Run benchmarks
cargo bench -p dx-check

# Generate documentation
cargo doc -p dx-check --no-deps
```

See [CONTRIBUTING.md](docs/CONTRIBUTING.md) for contribution guidelines.

## Documentation

- [CONFIGURATION.md](docs/CONFIGURATION.md) - Configuration options
- [RULES.md](docs/RULES.md) - Rule reference
- [EXTENSION.md](docs/EXTENSION.md) - VS Code extension guide
- [CONTRIBUTING.md](docs/CONTRIBUTING.md) - Contribution guide
- [ARCHITECTURE.md](docs/ARCHITECTURE.md) - Internal architecture
- [DX_CHECK.md](docs/DX_CHECK.md) - Technical documentation

## Benchmark Methodology

Performance claims are based on benchmarks run using the [Criterion](https://github.com/bheisler/criterion.rs) framework. The benchmark suite includes:

### Test Categories

1. **Single File Benchmarks**: Measure parse + lint time for individual files of varying sizes
2. **Multi-File Benchmarks**: Measure parallel processing performance with 10-500 files
3. **Scanner Benchmarks**: Measure SIMD pattern scanning throughput
4. **Cache Benchmarks**: Measure cache hit/miss performance
5. **Regression Benchmarks**: Track performance over time to detect regressions

### Test Environment

Benchmarks are run with:
- Release build (`--release` flag)
- Warm-up period of 3 seconds
- Multiple iterations for statistical significance
- 95% confidence intervals

### Running Your Own Benchmarks

```bash
# Full benchmark suite
cargo bench -p dx-check

# Specific benchmark group
cargo bench -p dx-check -- single_file
cargo bench -p dx-check -- multi_file
cargo bench -p dx-check -- regression

# Generate HTML report
cargo bench -p dx-check -- --save-baseline main

# Compare against baseline
cargo bench -p dx-check -- --baseline main
```

### Comparison Methodology

When comparing against other tools (ESLint, Biome):
- Same test files are used across all tools
- Cold start (no caching) measurements
- Multiple iterations averaged
- Results may vary based on configuration and rule sets

## Experimental Features

The following features are experimental and may change:

- **WASM Plugins** (`--features wasm-plugins`): Load custom rules as WebAssembly modules
- **Cloud Sync** (`dx-check cloud`): Sync configurations across teams
- **Binary LSP Protocol**: Experimental binary protocol for faster IDE communication

## License

MIT OR Apache-2.0
