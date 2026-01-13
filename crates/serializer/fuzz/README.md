# Fuzzing dx-serializer

This directory contains fuzz targets for testing the dx-serializer crate with [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz).

## Prerequisites

Install cargo-fuzz:

```bash
cargo install cargo-fuzz
```

## Running Fuzz Tests

### Fuzz the main parse() function

```bash
cargo fuzz run parse
```

### Fuzz llm_to_document() conversion

```bash
cargo fuzz run llm_to_doc
```

### Fuzz machine_to_document() conversion

```bash
cargo fuzz run machine_to_doc
```

## Running for a Specific Duration

Run fuzzing for 1 hour (3600 seconds):

```bash
cargo fuzz run parse -- -max_total_time=3600
```

## Viewing Crashes

If a crash is found, it will be saved in `artifacts/<target_name>/`:

```bash
ls artifacts/parse/
```

To reproduce a crash:

```bash
cargo fuzz run parse artifacts/parse/crash-<hash>
```

## Adding Crashes as Regression Tests

When a crash is found and fixed, add the input to the corpus to prevent regression:

```bash
cp artifacts/parse/crash-<hash> corpus/parse/
```

## Corpus Management

The `corpus/` directory contains test inputs that have been found to exercise different code paths. These are automatically managed by libFuzzer but can be manually curated.

## Coverage

To see code coverage from fuzzing:

```bash
cargo fuzz coverage parse
```

## Targets

- **parse**: Fuzzes the main `parse()` entry point with arbitrary byte sequences
- **llm_to_doc**: Fuzzes `llm_to_document()` with UTF-8 strings
- **machine_to_doc**: Fuzzes `machine_to_document()` with UTF-8 strings

## Security Requirements

According to the design document (Requirement 10), fuzzing should verify:

1. No panics or crashes on any generated input
2. Parser handles malicious input gracefully
3. Security limits are enforced (input size, recursion depth, table rows)
4. UTF-8 validation works correctly

When fuzzing runs for 1 hour without crashes, the parser meets the security requirements.
