# DX-Py Installation Guide

This guide covers installing DX-Py on Windows, macOS, and Linux.

## Quick Install

### Using Pre-built Binaries (Recommended)

Download the latest release for your platform:

```bash
# Linux/macOS
curl -LsSf https://github.com/dx-py/dx-py/releases/latest/download/dx-py-$(uname -s)-$(uname -m).tar.gz | tar xzf - -C ~/.local/bin

# Windows (PowerShell)
irm https://github.com/dx-py/dx-py/releases/latest/download/dx-py-windows-x64.zip -OutFile dx-py.zip
Expand-Archive dx-py.zip -DestinationPath $env:LOCALAPPDATA\dx-py
$env:PATH += ";$env:LOCALAPPDATA\dx-py"
```

### Using Cargo (From Source)

If you have Rust installed:

```bash
cargo install dx-py-cli
```

Or build from source:

```bash
git clone https://github.com/dx-py/dx-py.git
cd dx-py/crates/package-manager
cargo build --release --package dx-py-cli
```

The binary will be at `target/release/dx-py` (or `dx-py.exe` on Windows).

## Platform-Specific Instructions

### Windows

1. Download `dx-py-windows-x64.zip` from releases
2. Extract to a directory (e.g., `C:\Program Files\dx-py`)
3. Add to PATH:
   - Open System Properties → Advanced → Environment Variables
   - Add `C:\Program Files\dx-py` to your PATH

Or using PowerShell:

```powershell
# Add to user PATH
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
[Environment]::SetEnvironmentVariable("PATH", "$userPath;C:\Program Files\dx-py", "User")
```

### macOS

Using Homebrew (coming soon):

```bash
brew install dx-py
```

Manual installation:

```bash
# Download and extract
curl -LsSf https://github.com/dx-py/dx-py/releases/latest/download/dx-py-darwin-arm64.tar.gz | tar xzf -

# Move to /usr/local/bin
sudo mv dx-py /usr/local/bin/

# Verify installation
dx-py --version
```

### Linux

Using the install script:

```bash
curl -LsSf https://dx-py.dev/install.sh | sh
```

Manual installation:

```bash
# Download for your architecture
# x86_64
curl -LsSf https://github.com/dx-py/dx-py/releases/latest/download/dx-py-linux-x64.tar.gz | tar xzf -

# ARM64
curl -LsSf https://github.com/dx-py/dx-py/releases/latest/download/dx-py-linux-arm64.tar.gz | tar xzf -

# Move to ~/.local/bin (or /usr/local/bin)
mkdir -p ~/.local/bin
mv dx-py ~/.local/bin/

# Add to PATH (add to ~/.bashrc or ~/.zshrc)
export PATH="$HOME/.local/bin:$PATH"
```

## Verifying Installation

```bash
# Check version
dx-py --version

# Check help
dx-py --help

# Test with a simple command
dx-py pip --version
```

## Shell Completions

Generate shell completions for your shell:

```bash
# Bash
dx-py completions bash > ~/.local/share/bash-completion/completions/dx-py

# Zsh
dx-py completions zsh > ~/.zfunc/_dx-py

# Fish
dx-py completions fish > ~/.config/fish/completions/dx-py.fish

# PowerShell
dx-py completions powershell > $PROFILE.CurrentUserAllHosts
```

## Configuration

DX-Py uses a layered configuration system:

1. **Environment variables** (highest priority)
2. **Project config** (`pyproject.toml [tool.dx-py]`)
3. **Global config** (`~/.config/dx-py/config.toml`)
4. **Defaults** (lowest priority)

### Global Configuration

Create `~/.config/dx-py/config.toml`:

```toml
[index]
# Primary package index
url = "https://pypi.org/simple/"

# Additional indexes
extra-urls = [
    "https://download.pytorch.org/whl/cpu",
]

[cache]
# Cache directory (default: ~/.cache/dx-py)
dir = "~/.cache/dx-py"

# Maximum cache size in GB
max-size = 10

[python]
# Default Python version for new projects
default-version = "3.12"

# Where to install Python versions
install-dir = "~/.local/share/dx-py/python"
```

### Project Configuration

Add to your `pyproject.toml`:

```toml
[tool.dx-py]
# Python version for this project
python-version = "3.11"

# Additional index URLs
extra-index-urls = ["https://my-private-pypi.com/simple/"]

# Trusted hosts (skip SSL verification)
trusted-hosts = ["my-private-pypi.com"]
```

## Upgrading

```bash
# Using cargo
cargo install dx-py-cli --force

# Using the install script
curl -LsSf https://dx-py.dev/install.sh | sh

# Manual: download new binary and replace
```

## Uninstalling

```bash
# Remove binary
rm ~/.local/bin/dx-py  # Linux/macOS
# or
del "$env:LOCALAPPDATA\dx-py\dx-py.exe"  # Windows

# Remove cache (optional)
rm -rf ~/.cache/dx-py

# Remove config (optional)
rm -rf ~/.config/dx-py
```

## Troubleshooting

### "command not found: dx-py"

Make sure the installation directory is in your PATH:

```bash
# Check if dx-py is in PATH
which dx-py  # Linux/macOS
where dx-py  # Windows

# Add to PATH if needed
export PATH="$HOME/.local/bin:$PATH"
```

### Permission denied

On Linux/macOS, make sure the binary is executable:

```bash
chmod +x ~/.local/bin/dx-py
```

### SSL certificate errors

If you're behind a corporate proxy:

```bash
# Set trusted hosts
dx-py config set trusted-hosts "pypi.org,files.pythonhosted.org"

# Or use environment variable
export DX_PY_TRUSTED_HOSTS="pypi.org,files.pythonhosted.org"
```

### Slow downloads

Try using a mirror:

```bash
# Use Tsinghua mirror (China)
dx-py config set index-url "https://pypi.tuna.tsinghua.edu.cn/simple/"

# Use Aliyun mirror (China)
dx-py config set index-url "https://mirrors.aliyun.com/pypi/simple/"
```

## Next Steps

- Read the [Migration Guide](MIGRATION.md) if coming from pip/uv
- Check the [CLI Reference](CLI_REFERENCE.md) for all commands
- See [Performance](../PERFORMANCE.md) for benchmark results
