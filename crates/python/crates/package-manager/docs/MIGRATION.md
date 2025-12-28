# Migration Guide: From pip/uv to DX-Py

This guide helps you migrate from pip, uv, or other Python package managers to DX-Py.

## Quick Reference

| pip | uv | dx-py | Description |
|-----|-----|-------|-------------|
| `pip install pkg` | `uv pip install pkg` | `dx-py add pkg` | Install package |
| `pip install -r requirements.txt` | `uv pip install -r requirements.txt` | `dx-py sync` | Install from requirements |
| `pip uninstall pkg` | `uv pip uninstall pkg` | `dx-py remove pkg` | Remove package |
| `pip freeze` | `uv pip freeze` | `dx-py pip freeze` | List installed packages |
| `pip list` | `uv pip list` | `dx-py pip list` | List packages with versions |
| `python -m venv .venv` | `uv venv` | `dx-py venv create` | Create virtual environment |
| `pip install -e .` | `uv pip install -e .` | `dx-py add --editable .` | Editable install |

## Migration from pip

### Basic Usage

```bash
# pip
pip install requests flask pandas

# dx-py
dx-py add requests flask pandas
```

### Requirements Files

DX-Py can read existing `requirements.txt` files:

```bash
# pip
pip install -r requirements.txt

# dx-py (reads requirements.txt automatically)
dx-py sync

# Or explicitly
dx-py pip install -r requirements.txt
```

### Virtual Environments

```bash
# pip
python -m venv .venv
source .venv/bin/activate  # Linux/macOS
.venv\Scripts\activate     # Windows
pip install -r requirements.txt

# dx-py (all-in-one)
dx-py venv create
dx-py sync
```

### Editable Installs

```bash
# pip
pip install -e .
pip install -e ./my-package

# dx-py
dx-py add --editable .
dx-py add --editable ./my-package
```

### pip Commands Compatibility

DX-Py provides a `pip` subcommand for compatibility:

```bash
# These work the same way
dx-py pip install requests
dx-py pip uninstall requests
dx-py pip freeze
dx-py pip list
dx-py pip show requests
dx-py pip check
```

## Migration from uv

### Basic Commands

```bash
# uv
uv pip install requests
uv pip sync requirements.txt
uv venv

# dx-py
dx-py add requests
dx-py sync
dx-py venv create
```

### Lock Files

DX-Py can read `uv.lock` files:

```bash
# If you have an existing uv.lock
dx-py sync  # Reads uv.lock automatically

# Export to uv.lock format
dx-py lock --format uv
```

### Python Version Management

```bash
# uv
uv python install 3.12
uv python pin 3.12

# dx-py
dx-py python install 3.12
dx-py python use 3.12
```

### Tool Management

```bash
# uv (uvx)
uvx ruff check .
uvx black .

# dx-py
dx-py x ruff check .
dx-py x black .

# Or install globally
dx-py tool install ruff
ruff check .
```

## Migration from Poetry

### Project Structure

Poetry uses `pyproject.toml` with `[tool.poetry]` section. DX-Py reads this automatically:

```toml
# Your existing pyproject.toml
[tool.poetry]
name = "my-project"
version = "0.1.0"

[tool.poetry.dependencies]
python = "^3.10"
requests = "^2.28"
flask = "^2.0"

[tool.poetry.group.dev.dependencies]
pytest = "^7.0"
```

DX-Py will read this and install dependencies:

```bash
# Poetry
poetry install

# dx-py (reads [tool.poetry] automatically)
dx-py sync
```

### Lock File Conversion

```bash
# Convert poetry.lock to dx-py format
dx-py lock --from poetry.lock

# Or just sync (auto-detects poetry.lock)
dx-py sync
```

### Dependency Groups

```bash
# Poetry
poetry install --with dev,test

# dx-py
dx-py sync --group dev --group test
```

## Migration from Pipenv

### Pipfile Support

DX-Py can read `Pipfile` and `Pipfile.lock`:

```bash
# Pipenv
pipenv install
pipenv install --dev

# dx-py (reads Pipfile automatically)
dx-py sync
dx-py sync --group dev
```

### Lock File Conversion

```bash
# Convert Pipfile.lock
dx-py lock --from Pipfile.lock
```

## Project Configuration

### Converting to pyproject.toml

If you're using `requirements.txt`, consider migrating to `pyproject.toml`:

```bash
# Generate pyproject.toml from requirements.txt
dx-py init --from requirements.txt
```

This creates:

```toml
[project]
name = "my-project"
version = "0.1.0"
requires-python = ">=3.10"
dependencies = [
    "requests>=2.28.0",
    "flask>=2.0.0",
    # ... converted from requirements.txt
]

[project.optional-dependencies]
dev = [
    "pytest>=7.0.0",
    # ... from requirements-dev.txt if present
]
```

### DX-Py Specific Configuration

Add DX-Py specific settings:

```toml
[tool.dx-py]
# Python version for this project
python-version = "3.11"

# Workspace configuration (for monorepos)
[tool.dx-py.workspace]
members = ["packages/*"]
```

## Common Migration Scenarios

### Scenario 1: Simple pip Project

```bash
# Before (pip)
python -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt

# After (dx-py)
dx-py sync
```

### Scenario 2: Poetry Project

```bash
# Before (poetry)
poetry install
poetry run pytest

# After (dx-py)
dx-py sync
dx-py run pytest
```

### Scenario 3: Monorepo with Multiple Packages

```bash
# Before (manual)
cd package-a && pip install -e .
cd ../package-b && pip install -e .

# After (dx-py workspace)
# pyproject.toml at root:
# [tool.dx-py.workspace]
# members = ["package-a", "package-b"]

dx-py sync  # Installs all workspace members
```

### Scenario 4: CI/CD Pipeline

```yaml
# Before (pip)
- name: Install dependencies
  run: |
    python -m venv .venv
    source .venv/bin/activate
    pip install -r requirements.txt

# After (dx-py)
- name: Install dependencies
  run: dx-py sync
```

## Performance Comparison

After migration, you'll see significant performance improvements:

| Operation | pip | uv | dx-py |
|-----------|-----|-----|-------|
| Install (cold) | ~10s | ~4s | ~1.9s |
| Install (warm) | ~5s | ~0.5s | ~0.35ms |
| Resolution | ~2s | ~0.3s | ~0.15s |

## Troubleshooting Migration

### "Package not found" errors

Make sure your index URLs are configured:

```bash
# Check current configuration
dx-py config show

# Add extra index
dx-py config set extra-index-urls "https://my-private-pypi.com/simple/"
```

### Version conflicts

DX-Py uses PubGrub for resolution, which may find different solutions than pip:

```bash
# See detailed resolution
dx-py add package --verbose

# Force a specific version
dx-py add "package==1.2.3"
```

### Missing development dependencies

```bash
# Install with dev dependencies
dx-py sync --group dev

# Or add to pyproject.toml
[project.optional-dependencies]
dev = ["pytest", "black", "mypy"]
```

## Getting Help

- [Installation Guide](INSTALLATION.md)
- [CLI Reference](CLI_REFERENCE.md)
- [GitHub Issues](https://github.com/dx-py/dx-py/issues)
