# Design Document: DX Media 10/10 Quality

## Overview

This design document outlines the approach for transforming dx-media from a 7/10 to a 10/10 production-ready codebase. The primary focus is on eliminating technical debt through systematic refactoring of lint suppressions, dead code removal, and establishing idiomatic Rust patterns throughout the codebase.

## Architecture

The refactoring follows a bottom-up approach:

1. **Phase 1: Audit** - Identify all issues requiring fixes
2. **Phase 2: Provider Cleanup** - Fix provider response structs (largest source of dead code)
3. **Phase 3: Core Fixes** - Fix numeric casts, string patterns, control flow
4. **Phase 4: API Polish** - Fix function signatures, add `#[must_use]`
5. **Phase 5: Final Cleanup** - Remove blanket suppressions, verify compliance

```
┌─────────────────────────────────────────────────────────────────┐
│                        lib.rs                                    │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │ Crate-Level Suppressions (Target: 6 max)                │   │
│  │ - module_name_repetitions                               │   │
│  │ - similar_names                                         │   │
│  │ - doc_markdown                                          │   │
│  │ - missing_errors_doc                                    │   │
│  │ - missing_panics_doc                                    │   │
│  │ - unused_async                                          │   │
│  └─────────────────────────────────────────────────────────┘   │
│                              │                                   │
│  ┌───────────────────────────┼───────────────────────────────┐ │
│  │                           ▼                               │ │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐       │ │
│  │  │  providers/ │  │   tools/    │  │   engine/   │       │ │
│  │  │             │  │             │  │             │       │ │
│  │  │ Item-level  │  │ Item-level  │  │ Item-level  │       │ │
│  │  │ suppressions│  │ suppressions│  │ suppressions│       │ │
│  │  │ with LINT:  │  │ with LINT:  │  │ with LINT:  │       │ │
│  │  │ comments    │  │ comments    │  │ comments    │       │ │
│  │  └─────────────┘  └─────────────┘  └─────────────┘       │ │
│  └───────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Suppression Audit Tool

A script/command to count and categorize suppressions:

```rust
// Audit output format
struct SuppressionAudit {
    crate_level: Vec<SuppressionInfo>,
    item_level: Vec<SuppressionInfo>,
    dead_code_attrs: Vec<Location>,
}

struct SuppressionInfo {
    lint_name: String,
    location: Location,
    has_justification: bool,
}
```

### Provider Response Pattern

Before (problematic):
```rust
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct ProviderResponse {
    total: usize,
    results: Vec<Item>,
    unused_field: String,  // Never read
}
```

After (correct):
```rust
#[derive(Debug, Deserialize)]
struct ProviderResponse {
    total: usize,
    results: Vec<Item>,
    // unused_field removed - not needed for our use case
}
```

### Numeric Cast Pattern

Before (problematic):
```rust
let index = some_i64 as usize;  // Could truncate or wrap
```

After (correct):
```rust
let index = usize::try_from(some_i64)
    .expect("index should fit in usize");

// Or with error handling:
let index = usize::try_from(some_i64)?;

// Or when truncation is intentional and safe:
#[allow(clippy::cast_possible_truncation)]
// LINT: Width is bounded to u16::MAX by API contract
let width = dimensions.width as u16;
```

### String Building Pattern

Before (problematic):
```rust
let mut result = String::new();
for item in items {
    result.push_str(&format!("{},", item));
}
```

After (correct):
```rust
use std::fmt::Write;
let mut result = String::new();
for item in items {
    write!(result, "{},", item).expect("string write cannot fail");
}

// Or more idiomatically:
let result = items.iter()
    .map(|item| item.to_string())
    .collect::<Vec<_>>()
    .join(",");
```

### Function Signature Pattern

Before (problematic):
```rust
fn process(data: String) -> String {  // Takes ownership unnecessarily
    data.to_uppercase()
}
```

After (correct):
```rust
#[must_use]
fn process(data: &str) -> String {
    data.to_uppercase()
}
```

## Data Models

### Suppression Categories

| Category | Crate-Level Allowed | Item-Level Policy |
|----------|---------------------|-------------------|
| Naming | Yes (2) | Not needed |
| Documentation | Yes (3) | Not needed |
| Async | Yes (1) | Not needed |
| Numeric Casts | No | With LINT comment |
| String Patterns | No | Fix at source |
| Control Flow | No | Fix at source |
| Dead Code | No | Test fixtures only |
| Function Signatures | No | Fix at source |

### Provider Response Struct Guidelines

| Scenario | Solution |
|----------|----------|
| Field used in code | Keep as-is |
| Field needed for serde only | Use `#[serde(skip_serializing)]` or derive only `Deserialize` |
| Field never used | Remove from struct |
| Entire struct unused | Remove struct |



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Crate-Level Suppression Compliance

*For any* version of lib.rs, the file SHALL contain only the 6 allowed crate-level clippy suppressions: `module_name_repetitions`, `similar_names`, `doc_markdown`, `missing_errors_doc`, `missing_panics_doc`, and `unused_async`. No other `#![allow(clippy::...)]` patterns shall exist.

**Validates: Requirements 1.1, 1.4, 3.3, 4.4, 6.4**

### Property 2: No Dead Code Attributes on Production Code

*For any* Rust source file in `src/` (excluding test modules), the file SHALL contain zero `#[allow(dead_code)]` attributes. Provider response structs in `src/providers/` SHALL not use dead_code suppressions.

**Validates: Requirements 2.1, 8.3**

### Property 3: Item-Level Suppressions Have Justification Comments

*For any* item-level `#[allow(clippy::...)]` attribute in the codebase, there SHALL be an adjacent comment (within 2 lines above) starting with `// LINT:` explaining the justification. For `#[allow(clippy::cast_possible_truncation)]` specifically, the comment SHALL explain why truncation is safe.

**Validates: Requirements 1.3, 3.2, 7.1, 7.2**

### Property 4: Item-Level Suppression Count Limit

*For any* version of the codebase, the total count of `#[allow(clippy::` occurrences in `src/` SHALL be no more than 50.

**Validates: Requirements 7.4**

### Property 5: Provider Structs Derive Only Deserialize

*For any* provider response struct (structs in `src/providers/` with `Response` in the name or used for API parsing), the struct SHALL derive `Deserialize` but not `Serialize` unless serialization is actually needed.

**Validates: Requirements 8.1**

### Property 6: Deprecated APIs Have Migration Info

*For any* `#[deprecated]` attribute in the codebase, the attribute SHALL include both a `since` field and a `note` field. The `note` field SHALL contain the replacement API or migration path.

**Validates: Requirements 10.1, 10.4**

## Error Handling

### Compilation Errors During Refactoring

When removing suppressions causes compilation errors:
1. Fix the underlying code issue
2. If truly unfixable, add item-level suppression with LINT comment
3. Document in the PR why the suppression is necessary

### Dead Code Removal Risks

When removing dead code:
1. Verify the code is truly unused (not just unused in current configuration)
2. Check for feature-gated usage
3. Check for serde deserialization usage
4. If uncertain, mark with `#[cfg(feature = "unused")]` temporarily

## Testing Strategy

### Dual Testing Approach

- **Unit tests**: Verify specific refactoring examples work correctly
- **Property tests**: Verify universal properties hold across the codebase

### Property-Based Testing Configuration

- Library: `proptest` (already in dev-dependencies)
- Minimum 100 iterations per property test
- Each property test references its design document property

### Test Categories

1. **Static Analysis Tests**: Parse source files and verify suppression patterns
2. **Compilation Tests**: Verify code compiles with strict lint settings
3. **Clippy Compliance Tests**: Run clippy and verify zero warnings

### Verification Commands

```bash
# Verify crate-level suppressions
grep -c '#!\[allow(clippy::' src/lib.rs  # Should be <= 6

# Verify no dead_code in production
grep -r '#\[allow(dead_code)\]' src/ --include='*.rs' | grep -v test | wc -l  # Should be 0

# Verify item-level suppression count
grep -r '#\[allow(clippy::' src/ --include='*.rs' | wc -l  # Should be <= 50

# Verify clippy passes
cargo clippy -- -D warnings

# Verify compilation with strict dead_code
RUSTFLAGS="-D dead_code" cargo build --lib
```
