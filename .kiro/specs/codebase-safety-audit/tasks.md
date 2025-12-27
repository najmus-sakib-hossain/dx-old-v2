# Implementation Plan: Codebase Safety Audit

## Overview

This implementation plan addresses critical memory safety and stability issues in the DX monorepo. The approach is incremental: first create the safety utilities foundation, then apply them to fix unsafe code patterns, and finally audit and document remaining unsafe blocks.

## Tasks

- [ ] 1. Create dx-safety utilities crate
  - [ ] 1.1 Create crate structure and Cargo.toml
    - Create `crates/dx-safety/Cargo.toml` with no_std support
    - Create `crates/dx-safety/src/lib.rs` with module structure
    - Add crate to workspace Cargo.toml
    - _Requirements: 7.1, 7.2, 7.5_

  - [ ] 1.2 Implement SafetyError enum
    - Define error variants: BufferTooSmall, Misaligned, OffsetOutOfBounds, Overflow
    - Implement Display trait with descriptive messages
    - Implement Debug trait
    - _Requirements: 7.3_

  - [ ] 1.3 Implement bounds checking utilities
    - Implement `check_size<T>(slice)` function
    - Implement `check_bounds(offset, size, length)` function
    - Ensure zero-cost when checks pass
    - _Requirements: 7.1, 7.3_

  - [ ] 1.4 Write property test for bounds checking
    - **Property 4: Bounds Check Utility Correctness**
    - **Validates: Requirements 7.1, 7.3**

  - [ ] 1.5 Implement alignment checking utilities
    - Implement `check_alignment<T>(ptr)` function
    - Implement `check_cast<T>(slice)` combined check
    - _Requirements: 7.2, 7.3_

  - [ ] 1.6 Write property test for alignment checking
    - **Property 5: Alignment Check Utility Correctness**
    - **Validates: Requirements 7.2, 7.3**

- [ ] 2. Checkpoint - Verify dx-safety crate
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 3. Fix serializer unsafe deserialization
  - [ ] 3.1 Create SafeDeserializer wrapper in serializer crate
    - Add dx-safety dependency to crates/serializer
    - Implement SafeDeserializer struct with position tracking
    - Implement `read<T>()` method with validation
    - Implement `read_slice<T>(count)` method with validation
    - _Requirements: 1.1, 1.2, 1.3_

  - [ ] 3.2 Write property test for safe deserialization
    - **Property 1: Deserialization Safety Invariant**
    - **Validates: Requirements 1.1, 1.2, 1.3, 1.5**

  - [ ] 3.3 Update zero-copy examples to use safe wrappers
    - Update `crates/serializer/examples/dx_zero_demo.rs`
    - Replace direct unsafe casts with SafeDeserializer
    - Add SAFETY comments to remaining unsafe blocks
    - _Requirements: 1.4, 6.1_

  - [ ] 3.4 Write property test for round-trip safety
    - **Property 6: Safe Deserializer Round-Trip**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 4. Fix morph atomic casting issue
  - [ ] 4.1 Implement AtomicDirtyMask type
    - Create safe atomic wrapper using UnsafeCell
    - Implement mark_dirty, take_dirty, is_dirty methods
    - Add compile-time size/alignment assertions
    - _Requirements: 2.1, 2.5_

  - [ ] 4.2 Update CounterState to use AtomicDirtyMask
    - Replace `dirty_mask: u64` with `dirty_mask: AtomicDirtyMask`
    - Update increment() and set_step() methods
    - Remove unsafe u64-to-AtomicU64 casts
    - _Requirements: 2.1, 2.3, 2.5_

  - [ ] 4.3 Write property test for atomic alignment
    - **Property 2: Atomic Alignment Safety**
    - **Validates: Requirements 2.1, 2.3, 2.5**

- [ ] 5. Checkpoint - Verify serializer and morph fixes
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 6. Fix reactor platform code
  - [ ] 6.1 Add safe wrappers for epoll operations
    - Create `crates/www/reactor/src/io/safe_epoll.rs`
    - Implement `epoll_create()` with error handling
    - Implement `epoll_ctl_add()` with error handling
    - Implement `epoll_wait()` with error handling
    - _Requirements: 4.1, 4.2, 4.3_

  - [ ] 6.2 Update EpollReactor to use safe wrappers
    - Replace direct libc calls with safe wrapper functions
    - Add SAFETY comments to remaining unsafe blocks
    - _Requirements: 4.1, 4.2_

  - [ ] 6.3 Add safe wrappers for kqueue operations (macOS)
    - Create `crates/www/reactor/src/io/safe_kqueue.rs`
    - Implement safe wrappers with error handling
    - _Requirements: 4.1, 4.2, 4.3_

  - [ ] 6.4 Update teleport reader with bounds checking
    - Add dx-safety dependency
    - Update `read<T>()` to use check_cast
    - Update `read_slice<T>()` to use check_bounds
    - Add SAFETY comments
    - _Requirements: 3.1, 3.2, 3.3_

  - [ ] 6.5 Write property test for pointer bounds safety
    - **Property 3: Pointer Bounds Safety**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.5**

- [ ] 7. Checkpoint - Verify reactor fixes
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 8. Fix unwrap usage in production code
  - [ ] 8.1 Fix regex unwrap in validate-crates
    - Update `scripts/validate-crates/src/readme.rs`
    - Replace `Regex::new(...).unwrap()` with `once_cell::sync::Lazy`
    - Update `scripts/validate-crates/src/naming.rs` similarly
    - _Requirements: 5.4_

  - [ ] 8.2 Fix unwrap usage in www/server
    - Update `crates/www/server/src/handlers.rs`
    - Replace `.unwrap()` on Response builders with `?` or `.expect()`
    - Replace mutex `.unwrap()` with proper error handling
    - _Requirements: 5.1, 5.5_

  - [ ] 8.3 Fix unwrap usage in www/reactor kqueue
    - Update `crates/www/reactor/src/io/kqueue.rs`
    - Replace mutex `.unwrap()` with `.expect()` or error propagation
    - _Requirements: 5.1, 5.3_

  - [ ] 8.4 Fix unwrap usage in i18n translators
    - Update `crates/i18n/src/locale/google.rs`
    - Update `crates/i18n/src/locale/microsoft.rs`
    - Replace header `.parse().unwrap()` with proper error handling
    - _Requirements: 5.1, 5.5_

- [ ] 9. Add SAFETY documentation to unsafe blocks
  - [ ] 9.1 Document serializer unsafe blocks
    - Add SAFETY comments to `crates/serializer/src/zero/*.rs`
    - Explain invariants for each unsafe block
    - Reference where invariants are established
    - _Requirements: 6.1, 6.2, 6.3_

  - [ ] 9.2 Document reactor unsafe blocks
    - Add SAFETY comments to `crates/www/reactor/src/io/*.rs`
    - Add SAFETY comments to `crates/www/reactor/src/memory/*.rs`
    - _Requirements: 6.1, 6.2, 6.3_

  - [ ] 9.3 Document framework-core unsafe blocks
    - Add SAFETY comments to `crates/www/framework-core/src/lib.rs`
    - Mark functions with caller requirements as `unsafe fn`
    - _Requirements: 6.1, 6.4_

  - [ ] 9.4 Document check crate SIMD unsafe blocks
    - Add SAFETY comments to `crates/check/src/scanner.rs`
    - Explain SIMD intrinsic safety requirements
    - _Requirements: 6.1, 6.2_

- [ ] 10. Enable clippy safety lints
  - [ ] 10.1 Update .clippy.toml with safety lints
    - Add `undocumented_unsafe_blocks` warning
    - Configure lint levels appropriately
    - _Requirements: 6.5_

  - [ ] 10.2 Add deny attributes to production crates
    - Add `#![deny(clippy::unwrap_used)]` to key crates
    - Add exceptions for test modules
    - _Requirements: 5.1, 5.2_

- [ ] 11. Final checkpoint - Full test suite
  - Ensure all tests pass, ask the user if questions arise.
  - Run clippy with new lints enabled
  - Verify no new warnings introduced

## Notes

- All tasks including property-based tests are required
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation
- Property tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
