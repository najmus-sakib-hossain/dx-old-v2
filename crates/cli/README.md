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
dx init my-project

# Start development server
dx dev

# Build for production
dx build --release

# Run code generation
dx gen run component --param name=MyComponent

# Access font utilities
dx font search "Roboto"

# Run the style compiler
dx style compile ./src/styles
```

## Subcommands

| Command | Description |
|---------|-------------|
| `init` | Initialize a new DX project |
| `dev` | Start development server |
| `build` | Build project for production |
| `gen` | Code generation utilities |
| `font` | Font search and download |
| `style` | CSS/style compilation |
| `check` | Lint and validate project |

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

### Initialize Template Directory

```bash
# Create .dx/templates/ directory
dx gen init

# Include example templates
dx gen init --examples
```

### Compile Templates

```bash
# Compile a Handlebars template to binary .dxt format
dx gen compile component.dxt.hbs

# Specify output path
dx gen compile component.dxt.hbs --output component.dxt

# Validate only (no output)
dx gen compile component.dxt.hbs --check
```

### Scaffold Multi-File Projects

```bash
# Scaffold a Rust crate
dx gen scaffold rust-crate --param name=my_lib --param description="My library"

# Scaffold to specific directory
dx gen scaffold rust-crate --param name=my_lib --target ./libs

# Scaffold a React component with tests and stories
dx gen scaffold react-component --param name=Button --param withStory=true

# Scaffold an API endpoint
dx gen scaffold api-endpoint --param name=getUsers --param path=/users --param method=GET
```

### Watch Mode

```bash
# Watch for file changes and regenerate
dx gen watch

# Use custom config file
dx gen watch --config my-dx.toml
```

### View Statistics

```bash
# Show generation metrics and token savings
dx gen stats

# Reset statistics
dx gen stats --reset

# Output as JSON
dx gen stats --format json
```

### Registry Operations

```bash
# Search for templates in the registry
dx gen registry search component

# Install a template from the registry
dx gen registry install @dx/react-component

# Publish a template to the registry
dx gen registry publish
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
# Template search paths
template_paths = [".dx/templates", "~/.dx/templates"]

# Default output directory
output_dir = "src/generated"

# Enable XOR patching for incremental updates
enable_patching = true

# Watch mode configuration
[generator.watch]
enabled = false
debounce_ms = 500
patterns = ["src/**/*.schema.json"]

# Hook definitions - auto-generate when files change
[[generator.hooks]]
trigger = "src/schemas/*.json"
template = "model"
output = "src/models/{{ name | pascal_case }}.rs"

[[generator.hooks]]
trigger = "src/api/*.yaml"
template = "api-client"
output = "src/clients/{{ name }}.ts"
```

## Template Parameters

Parameters can be passed in several formats:

```bash
# Key=value pairs
dx gen run component --param name=Counter --param with_state=true

# Multiple values (arrays)
dx gen run component --param name=Counter --param fields=id,name,email

# JSON values
dx gen run component --param config='{"debug": true}'
```

## Output Formats

Several commands support different output formats:

```bash
# Table format (default)
dx gen list --format table

# JSON format
dx gen list --format json

# Plain text
dx gen list --format plain
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DX_TEMPLATE_PATH` | Additional template search paths | - |
| `DX_CONFIG` | Path to dx.toml config file | `./dx.toml` |
| `DX_NO_COLOR` | Disable colored output | `false` |

## License

This project is dual-licensed under MIT OR Apache-2.0.
