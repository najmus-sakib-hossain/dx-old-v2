# dx-check VS Code Extension Guide

This guide covers the VS Code extension integration for dx-check.

## Installation

The dx-check LSP is integrated into the `vscode-dx` extension.

### Prerequisites

1. Build dx-check with LSP support:
   ```bash
   cargo build -p dx-check --release --features lsp
   ```

2. Ensure the binary is in your PATH or configure the path in settings.

### Extension Setup

1. Install the vscode-dx extension
2. The extension will automatically detect and start the dx-check LSP server

## Configuration

### VS Code Settings

Add to your `settings.json`:

```json
{
  "dx.check.enable": true,
  "dx.check.executablePath": "",
  "dx.check.lintOnSave": true,
  "dx.check.lintOnType": true,
  "dx.check.autoFix": false,
  "dx.check.configPath": ""
}
```

### Settings Reference

| Setting | Type | Default | Description |
|---------|------|---------|-------------|
| `dx.check.enable` | boolean | `true` | Enable/disable dx-check |
| `dx.check.executablePath` | string | `""` | Path to dx-check binary (auto-detected if empty) |
| `dx.check.lintOnSave` | boolean | `true` | Lint when files are saved |
| `dx.check.lintOnType` | boolean | `true` | Lint as you type |
| `dx.check.autoFix` | boolean | `false` | Auto-apply fixes on save |
| `dx.check.configPath` | string | `""` | Path to dx.toml (auto-detected if empty) |

## Features

### Real-time Diagnostics

Diagnostics appear in the Problems panel and as inline squiggles:

- Errors: Red squiggles
- Warnings: Yellow squiggles

### Quick Fixes

For fixable rules, click the lightbulb icon or press `Ctrl+.` to see available fixes:

- **Fix**: Apply the fix for this diagnostic
- **Fix all**: Apply all fixes of this type in the file

### Hover Documentation

Hover over a diagnostic to see:

- Rule name and description
- Link to documentation
- Whether the rule is fixable

### Commands

Access via Command Palette (`Ctrl+Shift+P`):

| Command | Description |
|---------|-------------|
| `DX: Lint Current File` | Run dx-check on the current file |
| `DX: Lint Workspace` | Run dx-check on the entire workspace |
| `DX: Fix Current File` | Apply all fixes to the current file |
| `DX: Fix Workspace` | Apply all fixes to the workspace |
| `DX: Show Rules` | Display available rules |
| `DX: Restart Server` | Restart the LSP server |

### Status Bar

The status bar shows:

- dx-check status (running/stopped)
- Diagnostic counts for the current file

Click the status bar item to see more options.

## Supported Languages

The extension activates for these file types:

- JavaScript (`.js`, `.mjs`, `.cjs`)
- TypeScript (`.ts`, `.mts`, `.cts`)
- JSX (`.jsx`)
- TSX (`.tsx`)
- JSON (`.json`)
- Markdown (`.md`)

## Troubleshooting

### LSP Server Not Starting

1. Check that dx-check is built with LSP support:
   ```bash
   dx-check lsp --help
   ```

2. Verify the executable path in settings

3. Check the Output panel (`View > Output > DX Check`)

### Diagnostics Not Appearing

1. Ensure `dx.check.enable` is `true`
2. Check that the file type is supported
3. Verify your `dx.toml` configuration

### Performance Issues

If linting is slow:

1. Disable `dx.check.lintOnType` and use `dx.check.lintOnSave` only
2. Add exclusion patterns in `dx.toml`:
   ```toml
   [paths]
   exclude = ["node_modules/**", "dist/**", "*.min.js"]
   ```

### Server Crashes

If the server crashes repeatedly:

1. Check the Output panel for error messages
2. Try restarting: `DX: Restart Server`
3. Report issues with reproduction steps

## Configuration Hot-Reload

The extension watches for changes to `dx.toml` and automatically reloads configuration. No restart required.

## Workspace Trust

The extension respects VS Code's Workspace Trust feature. In untrusted workspaces:

- LSP server will not start automatically
- Manual commands are disabled

## Multi-root Workspaces

In multi-root workspaces, each workspace folder can have its own `dx.toml`. The extension will use the appropriate configuration for each file.

## Integration with Other Extensions

### Prettier

dx-check formatting can coexist with Prettier. Configure your default formatter per language:

```json
{
  "[javascript]": {
    "editor.defaultFormatter": "dx.vscode-dx"
  },
  "[json]": {
    "editor.defaultFormatter": "esbenp.prettier-vscode"
  }
}
```

### ESLint

If migrating from ESLint, you can run both temporarily:

```json
{
  "eslint.enable": true,
  "dx.check.enable": true
}
```

Once satisfied with dx-check, disable ESLint:

```json
{
  "eslint.enable": false
}
```

## Keyboard Shortcuts

Default shortcuts (customizable in Keyboard Shortcuts):

| Action | Shortcut |
|--------|----------|
| Quick Fix | `Ctrl+.` |
| Go to Next Problem | `F8` |
| Go to Previous Problem | `Shift+F8` |

## Logs and Debugging

Enable verbose logging:

```json
{
  "dx.check.trace.server": "verbose"
}
```

View logs in Output panel: `View > Output > DX Check`
