# dx-check

A fast, multi-language linter built in Rust with binary rule serialization.

[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-green.svg)](LICENSE)

## Features

- **Multi-language support**: JavaScript, TypeScript, Python, Go, Rust, PHP, Markdown, TOML, Kotlin, C, C++, CSS, JSON, HTML, YAML
- **Binary rule format**: Fast rule loading via dx-serializer
- **Parallel processing**: Multi-threaded file checking with rayon
- **LSP server**: Real-time diagnostics in your editor
- **Auto-fix**: Automatic fixes for many rules
- **Multiple output formats**: Pretty, compact, JSON, GitHub Actions, JUnit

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

# Analyze project
dx-check analyze

# List available rules
dx-check rule list
```

## CLI Reference

```
dx-check [OPTIONS] [PATHS]... [COMMAND]

Commands:
  check     Check files for issues (default)
  format    Format files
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

## License

MIT OR Apache-2.0
