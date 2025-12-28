# DX Test Runner

Fast parallel test runner written in Rust.

## Status: Beta

All tests pass. Executes 50 tests in 0.79ms.

## Usage

```bash
# Build
cargo build --release -p dx-test-cli

# Run tests
./target/release/dx-test

# Watch mode
./target/release/dx-test --watch

# Verbose output
./target/release/dx-test --verbose

# Filter tests
./target/release/dx-test "math"

# Cache stats
./target/release/dx-test cache

# Clear cache
./target/release/dx-test clear
```

## Performance

| Metric | Value |
|--------|-------|
| 50 tests | 0.79ms execution |
| Discovery | ~180ms (cold), ~5ms (warm) |
| Parallelism | 12 cores |

### Architecture

- O(1) layout cache (memory-mapped)
- Custom bytecode VM
- Work-stealing parallel executor
- Binary test format

## Test Format

```javascript
// tests/math.test.js
test('addition', () => {
  expect(1 + 1).toBe(2);
});

test('multiplication', () => {
  expect(2 * 3).toBe(6);
});
```

## Supported Assertions

```javascript
expect(value).toBe(expected)        // Strict equality
expect(value).toEqual(expected)     // Deep equality
expect(value).toBeTruthy()          // Truthy check
expect(value).toBeFalsy()           // Falsy check
expect(value).toBeNull()            // Null check
expect(value).toBeUndefined()       // Undefined check
expect(value).toContain(item)       // Contains
expect(fn).toThrow()                // Throws
```

## Features

- ✅ Parallel execution
- ✅ Test caching
- ✅ Watch mode
- ✅ Pattern filtering

## Limitations

- No mocking/spying
- No code coverage
- No snapshot testing
- Simple assertions only

## Tests

```bash
cargo test --workspace
```

## License

MIT OR Apache-2.0
