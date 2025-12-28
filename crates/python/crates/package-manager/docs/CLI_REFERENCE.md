# DX-Py CLI Reference

Complete reference for all DX-Py commands.

## Global Options

```
dx-py [OPTIONS] <COMMAND>

Options:
  -v, --verbose     Enable verbose output
  -q, --quiet       Suppress non-error output
  --no-color        Disable colored output
  --version         Print version information
  -h, --help        Print help information
```

## Commands Overview

| Command | Description |
|---------|-------------|
| `init` | Initialize a new project |
| `add` | Add dependencies |
| `remove` | Remove dependencies |
| `sync` | Synchronize dependencies |
| `lock` | Generate lock file |
| `install` | Install packages |
| `run` | Run a command in the project environment |
| `build` | Build the project |
| `publish` | Publish to PyPI |
| `venv` | Virtual environment management |
| `python` | Python version management |
| `tool` | Tool management |
| `x` | Run ephemeral tools |
| `pip` | pip-compatible commands |
| `cache` | Cache management |
| `completions` | Generate shell completions |

---

## Project Commands

### `dx-py init`

Initialize a new Python project.

```bash
dx-py init [OPTIONS] [PATH]

Arguments:
  [PATH]  Project directory (default: current directory)

Options:
  --name <NAME>           Project name
  --python <VERSION>      Python version (e.g., "3.12")
  --template <TEMPLATE>   Project template (library, application, cli)
  --from <FILE>           Initialize from existing requirements.txt
  --no-readme             Don't create README.md
  --no-gitignore          Don't create .gitignore
```

Examples:

```bash
# Initialize in current directory
dx-py init

# Initialize with specific Python version
dx-py init --python 3.11

# Initialize from requirements.txt
dx-py init --from requirements.txt

# Create a CLI application
dx-py init --template cli my-cli-app
```

### `dx-py add`

Add dependencies to the project.

```bash
dx-py add [OPTIONS] <PACKAGES>...

Arguments:
  <PACKAGES>...  Packages to add (e.g., "requests", "flask>=2.0")

Options:
  -d, --dev               Add as development dependency
  -g, --group <GROUP>     Add to specific dependency group
  -e, --editable          Install in editable mode
  --optional <EXTRA>      Add as optional dependency
  --no-sync               Don't sync after adding
```

Examples:

```bash
# Add a package
dx-py add requests

# Add multiple packages
dx-py add requests flask pandas

# Add with version constraint
dx-py add "requests>=2.28,<3.0"

# Add as dev dependency
dx-py add --dev pytest black mypy

# Add to custom group
dx-py add --group test pytest pytest-cov

# Add editable local package
dx-py add --editable ./my-package
```

### `dx-py remove`

Remove dependencies from the project.

```bash
dx-py remove [OPTIONS] <PACKAGES>...

Arguments:
  <PACKAGES>...  Packages to remove

Options:
  -d, --dev               Remove from development dependencies
  -g, --group <GROUP>     Remove from specific group
  --no-sync               Don't sync after removing
```

Examples:

```bash
# Remove a package
dx-py remove requests

# Remove dev dependency
dx-py remove --dev pytest
```

### `dx-py sync`

Synchronize project dependencies.

```bash
dx-py sync [OPTIONS]

Options:
  --frozen                Don't update lock file
  --no-dev                Skip development dependencies
  -g, --group <GROUP>     Include specific group (can be repeated)
  --all-groups            Include all dependency groups
  --no-install            Only update lock file, don't install
```

Examples:

```bash
# Sync all dependencies
dx-py sync

# Sync without dev dependencies
dx-py sync --no-dev

# Sync specific groups
dx-py sync --group test --group docs

# Only update lock file
dx-py sync --no-install
```

### `dx-py lock`

Generate or update the lock file.

```bash
dx-py lock [OPTIONS]

Options:
  --format <FORMAT>       Output format (dx-py, uv, requirements)
  --from <FILE>           Convert from existing lock file
  --upgrade               Upgrade all packages to latest
  --upgrade-package <PKG> Upgrade specific package
```

Examples:

```bash
# Generate lock file
dx-py lock

# Export as requirements.txt
dx-py lock --format requirements > requirements.txt

# Convert from poetry.lock
dx-py lock --from poetry.lock

# Upgrade all packages
dx-py lock --upgrade
```

### `dx-py run`

Run a command in the project environment.

```bash
dx-py run [OPTIONS] <COMMAND> [ARGS]...

Arguments:
  <COMMAND>  Command to run
  [ARGS]...  Arguments to pass to command

Options:
  --no-sync  Don't sync before running
```

Examples:

```bash
# Run pytest
dx-py run pytest

# Run with arguments
dx-py run pytest -v --cov=src

# Run Python script
dx-py run python script.py

# Run module
dx-py run python -m mymodule
```

---

## Build & Publish

### `dx-py build`

Build the project.

```bash
dx-py build [OPTIONS]

Options:
  --wheel           Build wheel only
  --sdist           Build source distribution only
  --out-dir <DIR>   Output directory (default: dist/)
```

Examples:

```bash
# Build wheel and sdist
dx-py build

# Build wheel only
dx-py build --wheel

# Build to custom directory
dx-py build --out-dir ./packages
```

### `dx-py publish`

Publish to PyPI.

```bash
dx-py publish [OPTIONS]

Options:
  --repository <URL>  Repository URL (default: PyPI)
  --token <TOKEN>     API token
  --username <USER>   Username (if not using token)
  --password <PASS>   Password (if not using token)
  --skip-existing     Skip if version already exists
```

Examples:

```bash
# Publish to PyPI
dx-py publish

# Publish to TestPyPI
dx-py publish --repository https://test.pypi.org/legacy/

# Publish with token
dx-py publish --token $PYPI_TOKEN
```

---

## Environment Management

### `dx-py venv`

Virtual environment management.

```bash
dx-py venv <SUBCOMMAND>

Subcommands:
  create    Create a virtual environment
  remove    Remove a virtual environment
  activate  Show activation command
  list      List virtual environments
```

#### `dx-py venv create`

```bash
dx-py venv create [OPTIONS] [NAME]

Arguments:
  [NAME]  Environment name (default: .venv)

Options:
  --python <VERSION>  Python version to use
  --system-site       Include system site-packages
```

Examples:

```bash
# Create default .venv
dx-py venv create

# Create with specific Python
dx-py venv create --python 3.11

# Create named environment
dx-py venv create myenv
```

### `dx-py python`

Python version management.

```bash
dx-py python <SUBCOMMAND>

Subcommands:
  install   Install a Python version
  list      List installed versions
  use       Set default Python version
  pin       Pin Python version for project
```

#### `dx-py python install`

```bash
dx-py python install <VERSION>

Arguments:
  <VERSION>  Python version (e.g., "3.12", "3.11.5")
```

Examples:

```bash
# Install Python 3.12
dx-py python install 3.12

# Install specific patch version
dx-py python install 3.11.5

# List installed versions
dx-py python list
```

---

## Tool Management

### `dx-py tool`

Manage globally installed tools.

```bash
dx-py tool <SUBCOMMAND>

Subcommands:
  install   Install a tool globally
  uninstall Remove a tool
  list      List installed tools
  upgrade   Upgrade a tool
  run       Run an installed tool
```

Examples:

```bash
# Install ruff globally
dx-py tool install ruff

# Run installed tool
dx-py tool run ruff check .

# Upgrade tool
dx-py tool upgrade ruff

# List installed tools
dx-py tool list
```

### `dx-py x`

Run ephemeral tools (like uvx/pipx run).

```bash
dx-py x <TOOL> [ARGS]...

Arguments:
  <TOOL>    Tool to run
  [ARGS]... Arguments to pass to tool
```

Examples:

```bash
# Run ruff without installing
dx-py x ruff check .

# Run black
dx-py x black --check .

# Run with specific version
dx-py x "ruff==0.1.0" check .
```

---

## pip Compatibility

### `dx-py pip`

pip-compatible commands.

```bash
dx-py pip <SUBCOMMAND>

Subcommands:
  install     Install packages
  uninstall   Uninstall packages
  freeze      Output installed packages
  list        List installed packages
  show        Show package information
  check       Check dependencies
  download    Download packages
  wheel       Build wheels
```

Examples:

```bash
# Install package
dx-py pip install requests

# Install from requirements
dx-py pip install -r requirements.txt

# Freeze installed packages
dx-py pip freeze > requirements.txt

# Show package info
dx-py pip show requests

# Check for broken dependencies
dx-py pip check
```

---

## Cache Management

### `dx-py cache`

Manage the package cache.

```bash
dx-py cache <SUBCOMMAND>

Subcommands:
  info    Show cache information
  clean   Clean the cache
  dir     Show cache directory
```

Examples:

```bash
# Show cache info
dx-py cache info

# Clean all cache
dx-py cache clean

# Clean specific package
dx-py cache clean requests

# Show cache directory
dx-py cache dir
```

---

## Shell Completions

### `dx-py completions`

Generate shell completions.

```bash
dx-py completions <SHELL>

Arguments:
  <SHELL>  Shell type (bash, zsh, fish, powershell)
```

Examples:

```bash
# Bash
dx-py completions bash > ~/.local/share/bash-completion/completions/dx-py

# Zsh
dx-py completions zsh > ~/.zfunc/_dx-py

# Fish
dx-py completions fish > ~/.config/fish/completions/dx-py.fish

# PowerShell
dx-py completions powershell >> $PROFILE
```

---

## Environment Variables

| Variable | Description |
|----------|-------------|
| `DX_PY_CACHE_DIR` | Cache directory |
| `DX_PY_INDEX_URL` | Primary package index |
| `DX_PY_EXTRA_INDEX_URLS` | Additional indexes (comma-separated) |
| `DX_PY_TRUSTED_HOSTS` | Hosts to skip SSL verification |
| `DX_PY_PYTHON_VERSION` | Default Python version |
| `DX_PY_NO_COLOR` | Disable colored output |
| `DX_PY_VERBOSE` | Enable verbose output |

---

## Exit Codes

| Code | Description |
|------|-------------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 3 | Resolution failed |
| 4 | Network error |
| 5 | Package not found |
