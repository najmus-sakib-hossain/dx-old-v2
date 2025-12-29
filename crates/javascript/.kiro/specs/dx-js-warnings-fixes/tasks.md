# Implementation Plan: dx-js Warnings and JSON Parse Fixes

## Overview

This plan addresses 3 clippy errors, 57 clippy warnings, and the JSON.parse error handling issue in the dx-js runtime. Tasks are ordered to fix critical errors first, then warnings by module, then JSON.parse.

## Tasks

- [x] 1. Fix critical bit mask errors in tagged.rs
  - [x] 1.1 Add SUBTYPE_MASK constant and fix is_object(), is_array(), is_function() methods
    - Add `const SUBTYPE_MASK: u64 = 0xFFFF_FFFF_0000_0000` for heap object subtype checking
    - Update is_object() to use `(self.0 & SUBTYPE_MASK) == TAG_OBJECT`
    - Update is_array() to use `(self.0 & SUBTYPE_MASK) == TAG_ARRAY`
    - Update is_function() to use `(self.0 & SUBTYPE_MASK) == TAG_FUNCTION`
    - Update is_heap_object() to check tag range correctly
    - Fix manual_range_contains warning on line 238
    - Fix unnecessary_map_or warning on line 332
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

- [x] 2. Fix warnings in compiler modules
  - [x] 2.1 Fix builtins_registry.rs warnings
    - Add Default impl for BuiltinRegistry
    - Remove `.to_string()` from print!/eprint! format args (lines 116, 128, 140)
    - _Requirements: 2.1, 2.2_
  - [x] 2.2 Fix codegen.rs warnings
    - Replace `.get(0)` with `.first()` (lines 1680, 2470)
    - _Requirements: 2.3_
  - [x] 2.3 Fix expressions.rs warnings
    - Collapse match into if let (lines 1449, 1589)
    - Prefix unused recursion parameter with underscore (line 1535)
    - _Requirements: 3.1, 3.2, 3.3_
  - [x] 2.4 Fix functions.rs warnings
    - Add Default impl for FunctionCompiler
    - _Requirements: 8.1_
  - [x] 2.5 Fix json_import.rs warnings
    - Consolidate identical if blocks (lines 77-81, 110-114)
    - _Requirements: 5.1_
  - [x] 2.6 Fix modules.rs warnings
    - Add Default impl for ModuleResolver
    - Use strip_prefix instead of manual slicing (lines 164, 279)
    - Consolidate identical if blocks (line 460)
    - Use char array instead of closure (line 770)
    - Fix only_used_in_recursion warning (line 186)
    - _Requirements: 4.1, 4.2, 4.3, 4.4_
  - [x] 2.7 Fix optimizations.rs warnings
    - Remove empty match block (line 708)
    - _Requirements: 3.1_
  - [x] 2.8 Fix typescript.rs warnings
    - Fix only_used_in_recursion warning (line 416)
    - _Requirements: 3.3_

- [x] 3. Fix warnings in runtime modules
  - [x] 3.1 Fix async_runtime.rs warnings
    - Add Default impl for Promise
    - Add Default impl for EventLoop
    - Replace match with if let (lines 385, 416)
    - _Requirements: 6.1, 6.2, 6.3_
  - [x] 3.2 Fix builtins.rs warnings
    - Consolidate identical if blocks (lines 267-271)
    - Replace useless format! with .to_string() (line 234)
    - _Requirements: 7.1, 7.2_
  - [x] 3.3 Fix builtins_instance.rs warnings
    - Add type alias for complex callback types
    - _Requirements: 8.5_
  - [x] 3.4 Fix child_process.rs warnings
    - Remove needless borrows (lines 12, 14)
    - _Requirements: 8.5_
  - [x] 3.5 Fix crypto.rs warnings
    - Remove unnecessary cast (line 61)
    - _Requirements: 8.9_
  - [x] 3.6 Fix datetime.rs warnings
    - Implement Display trait instead of inherent to_string
    - _Requirements: 8.5_
  - [x] 3.7 Fix events.rs warnings
    - Replace or_insert_with(Vec::new) with or_default() (lines 26, 36)
    - _Requirements: 8.5_
  - [x] 3.8 Fix nodejs.rs warnings
    - Use .flatten() instead of manual if let (line 95)
    - _Requirements: 8.7_
  - [x] 3.9 Fix regexp.rs warnings
    - Use Option::map instead of manual if let (line 54)
    - _Requirements: 8.5_
  - [x] 3.10 Fix streams.rs warnings
    - Add Default impl for ReadableStream
    - Add Default impl for WritableStream
    - _Requirements: 8.2, 8.3_

- [x] 4. Fix warnings in other modules
  - [x] 4.1 Fix crystallized/cache.rs warnings
    - Use std::io::Error::other() (line 56)
    - _Requirements: 8.5_
  - [x] 4.2 Fix debugger/mod.rs warnings
    - Replace or_insert_with(Vec::new) with or_default() (line 42)
    - Replace map_or(false, ...) with is_some_and() (line 57)
    - _Requirements: 8.5, 8.6_
  - [x] 4.3 Fix gc/gc_ref.rs warnings
    - Fix non-canonical clone impl (line 138)
    - Remove unnecessary cast (line 345)
    - _Requirements: 8.8, 8.9_
  - [x] 4.4 Fix simd/console.rs warnings
    - Add Default impl for BatchConsole
    - _Requirements: 8.4_
  - [x] 4.5 Fix simd/mod.rs warnings
    - Use iterator instead of range loop (lines 421, 434)
    - _Requirements: 8.10_
  - [x] 4.6 Fix snapshot/immortal.rs warnings
    - Remove needless borrow (line 28)
    - _Requirements: 8.5_

- [x] 5. Checkpoint - Verify all warnings are fixed
  - Run `cargo clippy` and ensure no warnings or errors
  - Ensure all tests pass, ask the user if questions arise.

- [x] 6. Fix JSON.parse error handling in codegen.rs
  - [x] 6.1 Update builtin_json_parse to set error state on parse failure
    - Extract line/column from serde_json error
    - Set runtime error with SyntaxError message including position
    - _Requirements: 9.1, 9.2_

- [x] 7. Write property tests for correctness properties
  - [x] 7.1 Write property test for heap object type identification
    - **Property 1: Heap Object Type Identification**
    - **Validates: Requirements 1.1, 1.2, 1.3**
  - [x] 7.2 Write property test for JSON parse error handling
    - **Property 2: JSON Parse Error Handling**
    - **Validates: Requirements 9.1, 9.2**
  - [x] 7.3 Write property test for JSON round-trip
    - **Property 3: JSON Round-Trip**
    - **Validates: Requirements 9.3**

- [x] 8. Final checkpoint - Ensure all tests pass
  - Run `cargo test` and `cargo clippy`
  - Ensure all tests pass, ask the user if questions arise.

## Notes

- All tasks are required for comprehensive validation
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
