# DX-Py Project Manager

Python project lifecycle and workspace management.

[![Crate](https://img.shields.io/badge/crate-dx--py--workspace-blue)]()
[![License](https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue)]()

## Overview

The project manager handles Python project lifecycle operations including:

- Project initialization and scaffolding
- Workspace management for monorepos
- Python version management
- Build and distribution

## Features

### Project Initialization

```bash
# Create new project
dx-py init my-project

# Initialize in current directory
dx-py init .

# Specify Python version
dx-py init --python 3.12
```

### Workspace Management

Support for monorepo-style workspaces:

```toml
# pyproject.toml
[tool.dx-py.workspace]
members = ["packages/*"]
```

### Python Version Management

- Automatic Python version detection
- Version pinning via `.python-version`
- Integration with package manager

## Architecture

```
project-manager/
├── src/
│   ├── lib.rs          # Library entry point
│   ├── project.rs      # Project operations
│   ├── workspace.rs    # Workspace management
│   └── python.rs       # Python version handling
└── tests/
    └── integration/    # Integration tests
```

## Dependencies

- `dx-py-core` — Core types and utilities
- `dx-py-package-manager` — Package management integration

## Development

```bash
# Run tests
cargo test

# Build
cargo build --release
```

## See Also

- [Package Manager](../package-manager/README.md)
- [Main Documentation](../README.md)
