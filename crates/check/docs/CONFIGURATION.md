# dx-check Configuration Guide

This guide covers all configuration options for dx-check.

## Configuration File

dx-check looks for configuration in the following order:
1. `dx.toml` in the current directory
2. `dx.toml` in parent directories (up to project root)
3. `biome.json` (for Biome compatibility)
4. Default configuration

## dx.toml Format

```toml
[rules]
recommended = true
auto_fix = false

[rules.rules."rule-name"]
severity = "warn"  # off, warn, error
options = { key = "value" }

[format]
use_tabs = false
indent_width = 2
line_width = 80
quote_style = "double"
semicolons = "always"

[paths]
include = ["src/**", "tests/**"]
exclude = ["node_modules/**", "dist/**"]

[cache]
enabled = true
directory = ".dx-cache"

[parallel]
threads = 0  # 0 = auto-detect
```

## Section Reference

### [rules]

Controls which rules are enabled and their configuration.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `recommended` | boolean | `true` | Enable recommended rules |
| `auto_fix` | boolean | `false` | Automatically apply fixes |

### [rules.rules."rule-name"]

Configure individual rules.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `severity` | string | varies | `"off"`, `"warn"`, or `"error"` |
| `options` | object | `{}` | Rule-specific options |

Example:
```toml
[rules.rules."no-console"]
severity = "error"

[rules.rules."eqeqeq"]
severity = "warn"
options = { allow_null = true }
```

### [format]

Formatter configuration.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `use_tabs` | boolean | `false` | Use tabs instead of spaces |
| `indent_width` | integer | `2` | Number of spaces per indent |
| `line_width` | integer | `80` | Maximum line width |
| `quote_style` | string | `"double"` | `"single"` or `"double"` |
| `semicolons` | string | `"always"` | `"always"` or `"as_needed"` |
| `trailing_comma` | string | `"multi_line"` | `"always"`, `"never"`, `"multi_line"` |

### [paths]

File inclusion and exclusion patterns.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `include` | array | `["**/*"]` | Glob patterns to include |
| `exclude` | array | see below | Glob patterns to exclude |

Default exclusions:
- `node_modules/**`
- `dist/**`
- `build/**`
- `target/**`
- `.git/**`
- `*.min.js`

Example:
```toml
[paths]
include = ["src/**/*.ts", "tests/**/*.ts"]
exclude = ["**/*.test.ts", "**/__mocks__/**"]
```

### [cache]

AST cache configuration.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `enabled` | boolean | `true` | Enable AST caching |
| `directory` | string | `".dx-cache"` | Cache directory path |
| `max_size_mb` | integer | `1024` | Maximum cache size in MB |

### [parallel]

Parallel processing configuration.

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `threads` | integer | `0` | Number of threads (0 = auto) |
| `chunk_size` | integer | `100` | Files per work chunk |

## Environment Variables

dx-check supports environment variable substitution in paths:

```toml
[cache]
directory = "$HOME/.dx-cache"

[paths]
include = ["${PROJECT_ROOT}/src/**"]
```

## Glob Pattern Overrides

Apply different configurations to specific file patterns:

```toml
[[overrides]]
files = ["tests/**"]
rules = { "no-console" = "off" }

[[overrides]]
files = ["*.config.js"]
rules = { "no-unused-vars" = "off" }
```

## Biome Compatibility

dx-check can read `biome.json` configuration files:

```json
{
  "linter": {
    "enabled": true,
    "rules": {
      "suspicious": {
        "noConsole": "warn"
      }
    }
  }
}
```

## CLI Overrides

CLI arguments override configuration file settings:

```bash
# Override rule severity
dx-check --rule no-console=error .

# Override threads
dx-check --threads 4 .

# Disable cache
dx-check --no-cache .
```

## Configuration Priority

Settings are applied in this order (later overrides earlier):

1. Default configuration
2. `biome.json` (if present)
3. `dx.toml` (if present)
4. CLI arguments

## Example Configurations

### Minimal

```toml
[rules]
recommended = true
```

### Strict

```toml
[rules]
recommended = true

[rules.rules."no-console"]
severity = "error"

[rules.rules."no-debugger"]
severity = "error"

[rules.rules."eqeqeq"]
severity = "error"
```

### TypeScript Project

```toml
[rules]
recommended = true

[paths]
include = ["src/**/*.ts", "src/**/*.tsx"]
exclude = ["**/*.d.ts", "**/*.test.ts"]

[format]
indent_width = 2
quote_style = "single"
semicolons = "always"
```

### Monorepo

```toml
[rules]
recommended = true

[paths]
include = ["packages/*/src/**", "apps/*/src/**"]
exclude = ["**/node_modules/**", "**/dist/**"]

[parallel]
threads = 8
chunk_size = 50
```

## Validation

dx-check validates configuration on load and reports specific errors:

```
error: Invalid configuration
  --> dx.toml:5:1
    | severity = "invalid"
    | ^^^^^^^^^^^^^^^^^^^^
  = expected one of: off, warn, error
```

## Migration from ESLint

Convert `.eslintrc.json` to `dx.toml`:

| ESLint | dx-check |
|--------|----------|
| `"off"` or `0` | `severity = "off"` |
| `"warn"` or `1` | `severity = "warn"` |
| `"error"` or `2` | `severity = "error"` |
| `ignorePatterns` | `[paths] exclude` |
| `overrides` | `[[overrides]]` |
