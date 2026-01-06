# DX-Check Troubleshooting Guide

This guide helps you diagnose and resolve common issues with dx-check.

## Common Issues

### 1. "Command not found" Error

**Symptom**: Running `dx-check` returns "command not found" or similar error.

**Solutions**:
1. Ensure dx-check is installed and in your PATH:
   ```bash
   # Check if dx-check is in PATH
   which dx-check  # Unix
   where dx-check  # Windows
   ```

2. If building from source, ensure the binary is accessible:
   ```bash
   # Add to PATH temporarily
   export PATH="$PATH:/path/to/dx/target/release"
   
   # Or create an alias
   alias dx-check="/path/to/dx/target/release/dx-check"
   ```

### 2. External Tool Not Found

**Symptom**: Error message like "clang-format not found" or "rustfmt not found".

**Solutions**:
1. Install the required external tool (see README.md for installation instructions)
2. Ensure the tool is in your PATH
3. dx-check will provide installation instructions when a tool is missing

**Example for Rust tools**:
```bash
rustup component add rustfmt
rustup component add clippy
```

### 3. Configuration Not Loading

**Symptom**: dx-check ignores your `dx.toml` configuration.

**Solutions**:
1. Ensure `dx.toml` is in the project root or a parent directory
2. Check for syntax errors in the TOML file:
   ```bash
   dx-check analyze  # Shows detected configuration
   ```
3. Use the `--config` flag to specify a custom path:
   ```bash
   dx-check --config ./custom/dx.toml .
   ```

### 4. Slow Performance

**Symptom**: dx-check takes a long time to process files.

**Solutions**:
1. Enable caching (enabled by default):
   ```toml
   [cache]
   enabled = true
   directory = ".dx-cache"
   ```

2. Increase thread count:
   ```bash
   dx-check --threads 8 .
   ```

3. Exclude unnecessary directories:
   ```toml
   exclude = ["node_modules", "target", "dist", ".git"]
   ```

4. Check cache status:
   ```bash
   dx-check cache stats
   ```

### 5. False Positives

**Symptom**: dx-check reports issues that aren't actually problems.

**Solutions**:
1. Disable specific rules:
   ```toml
   [rules.rules."rule-name"]
   severity = "off"
   ```

2. Use inline comments to disable rules:
   ```javascript
   // dx-check-disable-next-line no-console
   console.log("Debug message");
   ```

3. Report the issue on GitHub if it's a bug

### 6. LSP Server Not Starting

**Symptom**: VS Code extension shows "LSP server failed to start".

**Solutions**:
1. Ensure dx-check was built with LSP support:
   ```bash
   cargo build -p dx-check --release --features lsp
   ```

2. Check the extension output panel for errors:
   - View → Output → Select "DX Check" from dropdown

3. Restart the LSP server:
   - Command Palette → "DX Check: Restart Server"

4. Check if another process is using the same port

### 7. Memory Issues

**Symptom**: dx-check crashes or uses excessive memory on large codebases.

**Solutions**:
1. Clear the cache:
   ```bash
   dx-check cache clear
   ```

2. Reduce cache size:
   ```toml
   [cache]
   max_size = "512MB"
   ```

3. Process files in smaller batches:
   ```bash
   dx-check src/module1
   dx-check src/module2
   ```

### 8. Plugin Loading Failures

**Symptom**: Custom plugins fail to load.

**Solutions**:
1. Check plugin manifest (`dx-plugin.toml`) syntax
2. Ensure plugin binary is compatible with your platform
3. Check plugin logs:
   ```bash
   dx-check --verbose plugin list
   ```

4. For WASM plugins, ensure the feature is enabled:
   ```bash
   cargo build -p dx-check --features wasm-plugins
   ```

### 9. CI Integration Issues

**Symptom**: dx-check works locally but fails in CI.

**Solutions**:
1. Ensure the same version is used locally and in CI
2. Check that all external tools are installed in CI
3. Use appropriate output format:
   ```bash
   dx-check --format github .  # For GitHub Actions
   dx-check --format junit . > results.xml  # For JUnit
   ```

4. Check exit codes:
   - 0: No errors
   - 1: Lint errors found
   - 2: Internal error

### 10. Encoding Issues

**Symptom**: Files with non-ASCII characters cause errors.

**Solutions**:
1. Ensure files are UTF-8 encoded
2. Check for BOM (Byte Order Mark) issues
3. Use `--verbose` to see which files are causing issues

## Debugging

### Enable Verbose Output

```bash
dx-check --verbose .
```

### Enable Debug Logging

```bash
RUST_LOG=debug dx-check .
```

### Check Version Information

```bash
dx-check --version
```

### Analyze Project Configuration

```bash
dx-check analyze
```

## Getting Help

If you're still experiencing issues:

1. Check the [GitHub Issues](https://github.com/dx-dev/dx/issues) for similar problems
2. Create a new issue with:
   - dx-check version (`dx-check --version`)
   - Operating system and version
   - Steps to reproduce
   - Expected vs actual behavior
   - Relevant configuration files
   - Error messages (with `--verbose` output)

## Performance Tips

1. **Use caching**: Keep caching enabled for repeated runs
2. **Exclude large directories**: Add `node_modules`, `target`, etc. to exclude list
3. **Use parallel processing**: dx-check uses all cores by default
4. **Incremental checking**: Only check changed files in CI
5. **Binary rule format**: Pre-compile rules for faster loading
