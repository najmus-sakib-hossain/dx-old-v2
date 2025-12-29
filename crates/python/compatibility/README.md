# DX-Py Compatibility Layer

A comprehensive compatibility layer for DX-Py that ensures seamless operation across different Python environments, runtime configurations, and package manager ecosystems.

## Features

### Environment Marker Evaluation (PEP 508)

Full support for PEP 508 environment markers:

```rust
use dx_py_compability::markers::MarkerEvaluator;

let evaluator = MarkerEvaluator::new();
let result = evaluator.evaluate("sys_platform == 'linux' and python_version >= '3.10'");
```

Supported markers:
- `os_name`, `sys_platform`, `platform_machine`, `platform_system`
- `platform_release`, `platform_version`
- `python_version`, `python_full_version`
- `implementation_name`, `implementation_version`
- `extra`

### Platform Detection

Automatic detection of platform capabilities:

```rust
use dx_py_compability::platform::PlatformDetector;

let detector = PlatformDetector::new();
let platform = detector.detect();

println!("OS: {}", platform.os);
println!("Arch: {}", platform.arch);
println!("Python ABI: {}", platform.python_abi);
```

### Wheel Tag Matching

PEP 425 compliant wheel tag parsing and compatibility checking:

```rust
use dx_py_compability::platform::WheelTagMatcher;

let matcher = WheelTagMatcher::new();
let tags = matcher.parse_wheel_filename("numpy-1.24.0-cp311-cp311-manylinux_2_17_x86_64.whl");

if matcher.is_compatible(&tags) {
    println!("Wheel is compatible with current platform");
}
```

### Configuration Management

Layered configuration with environment variable support:

```rust
use dx_py_compability::config::Config;

let config = Config::load()?;

// Priority: env vars > project config > global config > defaults
println!("Index URL: {}", config.index_url);
println!("Cache dir: {}", config.cache_dir);
```

### pip Command Compatibility

Drop-in replacement for common pip commands:

```bash
# These commands work identically to pip
dx-py pip install requests
dx-py pip freeze
dx-py pip list
dx-py pip show numpy
```

## Architecture

```
dx-py-compability/
├── src/
│   ├── cli/           # pip-compatible CLI commands
│   │   ├── pip.rs     # pip subcommand implementation
│   │   └── runner.rs  # Command execution
│   ├── config/        # Configuration management
│   │   ├── types.rs   # Config types
│   │   └── serde_impl.rs
│   ├── markers/       # PEP 508 marker evaluation
│   │   ├── parser.rs  # Marker expression parser
│   │   ├── evaluator.rs
│   │   └── cache.rs   # Evaluation caching
│   ├── packages/      # Package compatibility
│   │   ├── verifier.rs
│   │   └── import_checker.rs
│   ├── platform/      # Platform detection
│   │   ├── detector.rs
│   │   ├── wheel_tags.rs
│   │   └── manylinux.rs
│   ├── runtime/       # Python runtime detection
│   │   ├── detector.rs
│   │   ├── capabilities.rs
│   │   └── version.rs
│   └── venv/          # Virtual environment support
└── tests/
    ├── integration_tests.rs
    └── property_tests.rs
```

## Testing

```bash
# Run all tests
cargo test

# Run property-based tests
cargo test --test property_tests

# Run integration tests
cargo test --test integration_tests
```

## Performance

The compatibility layer is designed for minimal overhead:

- Marker evaluation: ~100ns per expression (cached)
- Platform detection: ~1μs (cached at startup)
- Wheel tag matching: ~500ns per wheel

## License

MIT OR Apache-2.0
