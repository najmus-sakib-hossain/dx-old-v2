# CLI Reference

Complete command-line reference for DX-Py package manager.

## Global Options

| Option | Description |
|--------|-------------|
| `-h, --help` | Show help message |
| `-V, --version` | Show version |
| `-v, --verbose` | Verbose output |
| `-q, --quiet` | Suppress output |

## Commands

### init

Initialize a new Python project.

```bash
dx-py init [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `--python <VERSION>` | Python version (default: 3.12) |
| `--name <NAME>` | Project name |
| `--lib` | Create library project |
| `--app` | Create application project |

**Examples:**

```bash
dx-py init
dx-py init --python 3.11
dx-py init --name my-project --lib
```

### add

Add dependencies to the project.

```bash
dx-py add [OPTIONS] <PACKAGES>...
```

| Option | Description |
|--------|-------------|
| `--dev` | Add as development dependency |
| `--optional <GROUP>` | Add to optional group |
| `--editable` | Install in editable mode |

**Examples:**

```bash
dx-py add requests
dx-py add numpy pandas matplotlib
dx-py add --dev pytest black mypy
dx-py add --optional docs sphinx
```

### remove

Remove dependencies from the project.

```bash
dx-py remove <PACKAGES>...
```

**Examples:**

```bash
dx-py remove requests
dx-py remove numpy pandas
```

### lock

Generate lock file from dependencies.

```bash
dx-py lock [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `--upgrade` | Upgrade all packages |
| `--upgrade-package <PKG>` | Upgrade specific package |

**Examples:**

```bash
dx-py lock
dx-py lock --upgrade
dx-py lock --upgrade-package requests
```

### sync

Install packages from lock file.

```bash
dx-py sync [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `--no-dev` | Skip development dependencies |
| `--frozen` | Fail if lock file is outdated |

**Examples:**

```bash
dx-py sync
dx-py sync --no-dev
dx-py sync --frozen
```

### install

Lock and sync (convenience command).

```bash
dx-py install [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `--no-dev` | Skip development dependencies |

**Examples:**

```bash
dx-py install
dx-py install --no-dev
```

### run

Run a command in the virtual environment.

```bash
dx-py run <COMMAND> [ARGS]...
```

**Examples:**

```bash
dx-py run python main.py
dx-py run pytest -v
dx-py run black .
```

### python

Python version management.

```bash
dx-py python <SUBCOMMAND>
```

| Subcommand | Description |
|------------|-------------|
| `install <VERSION>` | Install Python version |
| `uninstall <VERSION>` | Uninstall Python version |
| `list` | List installed versions |
| `pin <VERSION>` | Pin project to version |

**Examples:**

```bash
dx-py python install 3.12.0
dx-py python list
dx-py python pin 3.12.0
```

### tool

Global tool management (pipx replacement).

```bash
dx-py tool <SUBCOMMAND>
```

| Subcommand | Description |
|------------|-------------|
| `install <PACKAGE>` | Install global tool |
| `uninstall <PACKAGE>` | Uninstall global tool |
| `list` | List installed tools |
| `run <TOOL> [ARGS]` | Run tool without installing |

**Examples:**

```bash
dx-py tool install black
dx-py tool run ruff check .
dx-py tool list
```

### build

Build package for distribution.

```bash
dx-py build [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `--wheel` | Build wheel only |
| `--sdist` | Build source distribution only |
| `-o, --out <DIR>` | Output directory |

**Examples:**

```bash
dx-py build
dx-py build --wheel
dx-py build -o dist/
```

### publish

Publish package to PyPI.

```bash
dx-py publish [OPTIONS]
```

| Option | Description |
|--------|-------------|
| `--token <TOKEN>` | PyPI API token |
| `--repository <URL>` | Repository URL |
| `--dry-run` | Validate without uploading |

**Examples:**

```bash
dx-py publish --token $PYPI_TOKEN
dx-py publish --repository https://test.pypi.org/legacy/
```

### completions

Generate shell completions.

```bash
dx-py completions <SHELL>
```

| Shell | Output |
|-------|--------|
| `bash` | Bash completions |
| `zsh` | Zsh completions |
| `fish` | Fish completions |
| `powershell` | PowerShell completions |

**Examples:**

```bash
dx-py completions bash > ~/.bash_completion.d/dx-py
dx-py completions zsh > ~/.zfunc/_dx-py
dx-py completions fish > ~/.config/fish/completions/dx-py.fish
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `DX_PY_PYTHON_VERSION` | Default Python version |
| `DX_PY_INDEX_URL` | PyPI index URL |
| `DX_PY_EXTRA_INDEX_URLS` | Additional index URLs (comma-separated) |
| `DX_PY_CACHE_DIR` | Cache directory |
| `DX_PY_NO_CACHE` | Disable caching |
| `DX_PY_OFFLINE` | Offline mode |

## Exit Codes

| Code | Description |
|------|-------------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 3 | Resolution failed |
| 4 | Network error |
| 5 | File system error |
