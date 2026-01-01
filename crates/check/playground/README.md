# dx-check Playground

This directory contains sample files for testing dx-check's multi-language formatting and linting capabilities.

## Directory Structure

```
playground/
├── cpp/
│   ├── sample.cpp    # C++ source file
│   └── sample.h      # C++ header file
├── go/
│   └── sample.go     # Go source file
├── kotlin/
│   ├── Sample.kt     # Kotlin source file
│   └── Sample.kts    # Kotlin script file
├── markdown/
│   └── sample.md     # Markdown file
├── php/
│   └── sample.php    # PHP source file
├── python/
│   ├── sample.py     # Python source file
│   └── sample.pyi    # Python stub file
├── rust/
│   └── sample.rs     # Rust source file
└── toml/
    └── sample.toml   # TOML configuration file
```

## Usage

### Format all files (check mode)

```bash
dx-check format playground/
```

### Format all files (write mode)

```bash
dx-check format --write playground/
```

### Lint all files

```bash
dx-check lint playground/
```

### Check specific language

```bash
# Python only
dx-check format playground/python/

# Rust only
dx-check lint playground/rust/

# C++ only
dx-check check playground/cpp/
```

## Sample File Contents

Each sample file contains:

- A `Stack` class/struct implementation
- A `Calculator` class with operation history
- A `fibonacci` function
- A `is_palindrome` function
- Main function demonstrating usage

This provides consistent test cases across all supported languages.
