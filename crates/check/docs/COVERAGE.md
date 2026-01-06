# Code Coverage Guide

This document explains how to generate and view code coverage reports for dx-check.

## Prerequisites

Install one of the following coverage tools:

### Option 1: cargo-llvm-cov (Recommended)

```bash
cargo install cargo-llvm-cov
```

### Option 2: cargo-tarpaulin

```bash
cargo install cargo-tarpaulin
```

## Generating Coverage Reports

### Using cargo-llvm-cov

```bash
# Generate HTML report
cargo llvm-cov --html -p dx-check

# Generate JSON report
cargo llvm-cov --json -p dx-check --output-path coverage.json

# Generate LCOV report (for CI integration)
cargo llvm-cov --lcov -p dx-check --output-path lcov.info

# Show coverage summary in terminal
cargo llvm-cov -p dx-check

# Include all features
cargo llvm-cov --all-features -p dx-check
```

### Using cargo-tarpaulin

```bash
# Generate HTML report
cargo tarpaulin -p dx-check --out Html

# Generate LCOV report
cargo tarpaulin -p dx-check --out Lcov

# Generate multiple formats
cargo tarpaulin -p dx-check --out Html --out Lcov --out Json
```

## Viewing Reports

### HTML Reports

After generating an HTML report, open it in your browser:

```bash
# cargo-llvm-cov
open target/llvm-cov/html/index.html

# cargo-tarpaulin
open tarpaulin-report.html
```

### Coverage Thresholds

The project targets the following coverage thresholds:

| Module | Target Coverage |
|--------|-----------------|
| Core (engine, rules) | 80% |
| CLI | 70% |
| Language handlers | 75% |
| Cache | 80% |
| Overall | 80% |

## CI Integration

### GitHub Actions

Add to your workflow:

```yaml
- name: Install cargo-llvm-cov
  uses: taiki-e/install-action@cargo-llvm-cov

- name: Generate coverage report
  run: cargo llvm-cov --lcov --output-path lcov.info -p dx-check

- name: Upload coverage to Codecov
  uses: codecov/codecov-action@v3
  with:
    files: lcov.info
    fail_ci_if_error: true
```

### GitLab CI

```yaml
coverage:
  stage: test
  script:
    - cargo install cargo-llvm-cov
    - cargo llvm-cov --lcov --output-path lcov.info -p dx-check
  coverage: '/^TOTAL.*\s+(\d+(?:\.\d+)?)%/'
  artifacts:
    reports:
      coverage_report:
        coverage_format: cobertura
        path: coverage.xml
```

## Excluding Code from Coverage

Use `#[cfg(not(tarpaulin_include))]` or `#[coverage(off)]` (nightly) to exclude code:

```rust
#[cfg(not(tarpaulin_include))]
fn debug_only_function() {
    // This won't be counted in coverage
}
```

## Troubleshooting

### Low Coverage Numbers

1. Ensure all test files are being run
2. Check that feature flags are enabled for optional code
3. Verify that integration tests are included

### Missing Source Files

If source files are missing from the report:

```bash
# Ensure source files are compiled with coverage
RUSTFLAGS="-C instrument-coverage" cargo build -p dx-check
```

### Slow Coverage Generation

For faster iteration:

```bash
# Run coverage on specific test
cargo llvm-cov --lib -p dx-check -- test_name

# Skip doc tests
cargo llvm-cov --lib --bins -p dx-check
```
