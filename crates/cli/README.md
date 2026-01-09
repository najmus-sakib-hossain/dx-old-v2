# dx-cli

[![Crates.io](https://img.shields.io/crates/v/dx-cli.svg)](https://crates.io/crates/dx-cli)
[![Documentation](https://docs.rs/dx-cli/badge.svg)](https://docs.rs/dx-cli)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

The unified command-line interface for the DX ecosystem.

## Overview

`dx-cli` provides a single entry point for all DX tools, including the web framework compiler, font utilities, code generation, and more. It orchestrates the various DX crates into a cohesive developer experience.

## Features

- Unified CLI for all DX tools
- Project scaffolding and initialization
- Development server with hot reload
- Build and optimization commands
- Code generation utilities
- Template registry and management
- Structured logging with verbose/quiet modes
- Graceful shutdown handling

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
dx-cli = "0.1.0"
```

Or install globally:

```bash
cargo install dx-cli
```

## Usage

```bash
# Initialize a new project
dx new my-project

# Start development server
dx dev

# Build for production
dx build --release

# Run code generation
dx gen run component --param name=MyComponent

# Access font utilities
dx font search "Roboto"

# Run the style compiler
dx style ./src/styles ./dist/styles.css
```

## Global Flags

| Flag | Description |
|------|-------------|
| `-v, --verbose` | Enable debug-level logging |
| `-q, --quiet` | Suppress all non-error output |
| `--version` | Show version information |
| `--help` | Show help information |

## Subcommands

| Command | Description |
|---------|-------------|
| `new` | Create a new DX project |
| `build` | Build project for production |
| `dev` | Start development server |
| `style` | Compile styles |
| `version` | Show version information |
| `forge` | Forge daemon control (start, stop, status) |
| `tools` | Tool management (list, run, enable, disable) |
| `branch` | Branch control (status, approve, reject) |
| `config` | Configuration management |
| `cache` | Cache directory management (.dx folder) |
| `check` | Lint and check code for issues |
| `dxm` | DX Markdown commands (convert, render, validate, tokens, optimize) |
| `dxs` | DX Serializer commands (convert, tokens, benchmark, validate, format, analyze) |
| `icon` | Icon commands (search, list, get, component, stats) |
| `font` | Font commands (search, download, list, info, providers, health) |
| `media` | Media commands (search, download, providers, tools, process, scrape) |
| `gen` | Generator commands (run, list, compile, scaffold, watch, stats, registry) |
| `driven` | Driven commands (init, sync, convert, template, analyze, validate, sign, spec, hooks, steering) |
| `dcp` | DCP commands (serve, convert, info, validate, bench, tools) |
| `www` | WWW commands (new, component, route, api, build, dev, serve) |
| `security` | Security scanning and vulnerability detection |
| `convert` | Convert files to DX format (JSON, YAML, TOML, CSV, TOON → DX) |
| `tokens` | Token analysis and efficiency metrics |

## Forge Daemon (`dx forge`)

Control the Forge daemon for background processing.

```bash
# Start the daemon
dx forge start

# Check daemon status
dx forge status

# Stop the daemon
dx forge stop

# View daemon logs
dx forge logs --lines 100
```

## Code Generation (`dx gen`)

The `dx gen` command provides powerful template-based code generation.

### Generate from Template

```bash
# Generate a component
dx gen run component --param name=Counter --param with_state=true

# Generate with output path
dx gen run component --param name=Counter --output src/components/counter.rs

# Preview without writing (dry run)
dx gen run component --param name=Counter --dry-run

# Force overwrite existing files
dx gen run component --param name=Counter --force
```

### List Available Templates

```bash
# List all templates
dx gen list

# Filter by category
dx gen list --category rust

# Output as JSON
dx gen list --format json
```

### Scaffold Multi-File Projects

```bash
# Scaffold a Rust crate
dx gen scaffold rust-crate --param name=my_lib --param description="My library"

# Scaffold to specific directory
dx gen scaffold rust-crate --param name=my_lib --target ./libs
```

## Security Scanning (`dx security`)

Scan code for security vulnerabilities.

```bash
# Scan current directory
dx security scan

# Scan specific path
dx security scan ./src

# Output as JSON
dx security scan --format json

# Audit dependencies
dx security audit
```

## DCP Server (`dx dcp`)

Run the DX Communication Protocol server.

```bash
# Start DCP server
dx dcp serve

# Start on custom port
dx dcp serve --port 9000

# Validate DCP messages
dx dcp validate message.json
```

## WWW Framework (`dx www`)

Web framework commands for building applications.

```bash
# Create new component
dx www component Button

# Create new route
dx www route /users

# Build for production
dx www build

# Start dev server
dx www dev
```

## Configuration

Create a `dx.toml` in your project root:

```toml
[project]
name = "my-app"
version = "0.1.0"

[build]
target = "web"
optimize = true

[dev]
port = 3000
hot_reload = true

# Generator configuration
[generator]
template_paths = [".dx/templates", "~/.dx/templates"]
output_dir = "src/generated"
enable_patching = true

[generator.watch]
enabled = false
debounce_ms = 500
patterns = ["src/**/*.schema.json"]
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DX_LOG_LEVEL` | Log level (trace, debug, info, warn, error) | `info` |
| `DX_FORGE_PORT` | Forge daemon WebSocket port | `9876` |
| `DX_FORGE_IPC_PORT` | Forge daemon IPC port | `9877` |
| `DX_DCP_PORT` | DCP server port | `9000` |
| `DX_MCP_PORT` | MCP compatibility port | `9001` |
| `DX_DEV_PORT` | Development server port | `3000` |
| `DX_SERVE_PORT` | Production server port | `8080` |
| `DX_TEMPLATE_PATH` | Additional template search paths | - |
| `DX_CONFIG` | Path to dx.toml config file | `./dx.toml` |
| `DX_NO_COLOR` | Disable colored output | `false` |

## Output Formats

Several commands support different output formats:

```bash
# Table format (default)
dx gen list --format table

# JSON format
dx gen list --format json

# Simple/plain text
dx gen list --format simple
```

## Troubleshooting

### Daemon Connection Issues

If you're having trouble connecting to the Forge daemon:

```bash
# Check if daemon is running
dx forge status

# Restart the daemon
dx forge stop
dx forge start

# Check logs for errors
dx forge logs --lines 50
```

### Port Conflicts

If default ports are in use, configure alternatives via environment variables:

```bash
export DX_FORGE_PORT=9880
export DX_DCP_PORT=9010
dx forge start
```

### Verbose Debugging

Enable verbose output to diagnose issues:

```bash
dx --verbose forge start
# or
DX_LOG_LEVEL=debug dx forge start
```

### Cache Issues

Clear the cache if you encounter stale data:

```bash
dx cache clean
dx cache info
```

## License

This project is dual-licensed under MIT OR Apache-2.0.
