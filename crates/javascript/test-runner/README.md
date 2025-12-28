# DX Test Runner

Experimental test runner written in Rust.

## Status: Experimental

Simple tests work. Tests pass. Not production-ready.

## What Works

- Basic test discovery
- Simple assertions (expect, toBe, toEqual)
- Parallel test execution
- Test caching
- Basic watch mode

## What Doesn't Work (Yet)

- Mocking/spying
- Code coverage
- Snapshot testing
- Complex matchers
- Test isolation
- beforeEach/afterEach hooks
- describe.skip/test.only
- Most Jest/Vitest features

## Performance

### Measured Results (December 2025)

| Scenario | DX | Bun | Notes |
|----------|-----|-----|-------|
| 50 simple tests (cold) | ~104ms | ~297ms | First run |
| 50 simple tests (warm) | ~11ms | ~297ms | With cache |
| Test execution only | ~0.5ms | ~247ms | Excluding discovery |

### The "26x Faster" Claim

The 26x speedup is measured on:
- 50 very simple tests (math, strings, arrays)
- Warm cache (tests already compiled)
- Our custom bytecode VM vs Bun's JSCore

### Caveats

- Complex test suites are untested
- Tests with async/await may be slower
- Tests requiring mocks won't work
- Real-world test suites have more overhead

### Why It Can Be Fast

1. O(1) layout cache - memory-mapped test index
2. Custom bytecode VM - no V8/JSCore overhead
3. Parallel execution with work-stealing
4. Binary test format

### Why It Might Be Slow

1. Missing features mean workarounds
2. Complex assertions not optimized
3. No JIT for test code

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
```

## Test File Format

```javascript
// tests/math.test.js
test('addition works', () => {
  expect(1 + 1).toBe(2);
});

test('multiplication works', () => {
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
expect(value).toContain(item)       // Array/string contains
expect(fn).toThrow()                // Throws error
```

## Comparison with Other Test Runners

| Feature | Jest | Vitest | Bun | dx-test |
|---------|------|--------|-----|---------|
| Maturity | Excellent | Excellent | Good | Experimental |
| Mocking | Yes | Yes | Yes | No |
| Coverage | Yes | Yes | Yes | No |
| Snapshots | Yes | Yes | Yes | No |
| Watch mode | Yes | Yes | Yes | Basic |
| Speed | Slow | Fast | Fast | Fast (simple tests) |

Recommendation: Use Vitest or Bun test for real projects.

## Tests

```bash
cargo test --workspace
```

## Project Structure

```
test-runner/
├── crates/
│   ├── dx-test-core/      # Core types
│   ├── dx-test-cache/     # Test layout cache
│   ├── dx-test-vm/        # Bytecode VM
│   ├── dx-test-executor/  # Parallel executor
│   └── dx-test-cli/       # CLI
└── tests/                 # Example test files
```

## License

MIT OR Apache-2.0
