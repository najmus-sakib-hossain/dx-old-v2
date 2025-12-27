# Design Document: Codebase Safety Audit

## Overview

This design addresses critical memory safety and stability issues in the DX monorepo. The approach introduces a layered safety system: reusable validation utilities at the foundation, safe wrapper APIs in the middle, and documented safety contracts at the top. The goal is to eliminate undefined behavior from unsafe code and remove panic-inducing patterns from production paths while maintaining the zero-copy performance characteristics that are central to the project's design.

## Architecture

The safety improvements follow a defense-in-depth strategy:

```
┌─────────────────────────────────────────────────────────────┐
│                    Application Code                          │
│              (Uses safe APIs, no direct unsafe)              │
├─────────────────────────────────────────────────────────────┤
│                    Safe Wrapper Layer                        │
│     (TeleportReader, SafeDeserializer, ReactorHandle)       │
├─────────────────────────────────────────────────────────────┤
│                  Validation Utilities                        │
│        (bounds_check, alignment_check, SafePtr)             │
├─────────────────────────────────────────────────────────────┤
│                    Unsafe Primitives                         │
│     (Raw pointer ops with SAFETY docs, internal only)       │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Safety Utilities Module (`dx-safety`)

A new shared crate providing reusable safety validation functions.

```rust
//! dx-safety: Core safety validation utilities
//! 
//! This crate provides zero-cost abstractions for common safety checks
//! required when working with unsafe code.

#![no_std]

use core::mem::{align_of, size_of};

/// Error type for safety validation failures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafetyError {
    /// Buffer too small: needed `needed` bytes, got `actual`
    BufferTooSmall { needed: usize, actual: usize },
    /// Pointer misaligned: needed alignment `needed`, got `actual`
    Misaligned { needed: usize, actual: usize },
    /// Offset out of bounds: offset `offset` exceeds length `length`
    OffsetOutOfBounds { offset: usize, length: usize },
    /// Integer overflow in size calculation
    Overflow,
}

/// Check that a slice has sufficient length for type T
#[inline(always)]
pub fn check_size<T>(slice: &[u8]) -> Result<(), SafetyError> {
    let needed = size_of::<T>();
    if slice.len() < needed {
        Err(SafetyError::BufferTooSmall {
            needed,
            actual: slice.len(),
        })
    } else {
        Ok(())
    }
}

/// Check that a pointer is properly aligned for type T
#[inline(always)]
pub fn check_alignment<T>(ptr: *const u8) -> Result<(), SafetyError> {
    let needed = align_of::<T>();
    let actual = ptr as usize % needed;
    if actual != 0 {
        Err(SafetyError::Misaligned {
            needed,
            actual: ptr as usize % needed,
        })
    } else {
        Ok(())
    }
}

/// Check that offset + size doesn't exceed buffer length
#[inline(always)]
pub fn check_bounds(offset: usize, size: usize, length: usize) -> Result<(), SafetyError> {
    match offset.checked_add(size) {
        Some(end) if end <= length => Ok(()),
        Some(_) => Err(SafetyError::OffsetOutOfBounds { offset, length }),
        None => Err(SafetyError::Overflow),
    }
}

/// Combined check for size and alignment before casting
#[inline(always)]
pub fn check_cast<T>(slice: &[u8]) -> Result<(), SafetyError> {
    check_size::<T>(slice)?;
    check_alignment::<T>(slice.as_ptr())?;
    Ok(())
}
```

### 2. Safe Deserializer Wrapper

Wraps the zero-copy deserialization with proper validation:

```rust
//! Safe zero-copy deserialization with bounds and alignment checking

use dx_safety::{check_cast, check_bounds, SafetyError};
use core::mem::size_of;

/// Safe zero-copy deserializer that validates before casting
pub struct SafeDeserializer<'a> {
    buffer: &'a [u8],
    position: usize,
}

impl<'a> SafeDeserializer<'a> {
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer, position: 0 }
    }

    /// Read a value of type T with full safety validation
    /// 
    /// # Errors
    /// Returns error if buffer is too small or misaligned
    pub fn read<T: Copy>(&mut self) -> Result<&'a T, SafetyError> {
        let slice = &self.buffer[self.position..];
        
        // Validate before any unsafe operation
        check_cast::<T>(slice)?;
        
        // SAFETY: We verified size >= size_of::<T>() and alignment matches
        let value = unsafe { &*(slice.as_ptr() as *const T) };
        self.position += size_of::<T>();
        Ok(value)
    }

    /// Read a slice of values with bounds checking
    pub fn read_slice<T: Copy>(&mut self, count: usize) -> Result<&'a [T], SafetyError> {
        let size = size_of::<T>()
            .checked_mul(count)
            .ok_or(SafetyError::Overflow)?;
        
        let slice = &self.buffer[self.position..];
        check_bounds(0, size, slice.len())?;
        check_alignment::<T>(slice.as_ptr())?;
        
        // SAFETY: We verified bounds and alignment
        let values = unsafe {
            core::slice::from_raw_parts(slice.as_ptr() as *const T, count)
        };
        self.position += size;
        Ok(values)
    }
}
```

### 3. Safe Atomic Wrapper for Morph State

Fixes the u64-to-AtomicU64 casting issue:

```rust
//! Safe atomic dirty mask implementation

use core::sync::atomic::{AtomicU64, Ordering};
use core::cell::UnsafeCell;

/// A dirty mask that can be safely accessed atomically
/// 
/// Unlike casting u64 to AtomicU64, this type is designed from the start
/// to support atomic operations while being embeddable in repr(C) structs.
#[repr(C)]
pub struct AtomicDirtyMask {
    // UnsafeCell allows interior mutability
    // The inner value is always accessed atomically
    inner: UnsafeCell<u64>,
}

// SAFETY: AtomicDirtyMask uses atomic operations for all access
unsafe impl Sync for AtomicDirtyMask {}

impl AtomicDirtyMask {
    pub const fn new() -> Self {
        Self {
            inner: UnsafeCell::new(0),
        }
    }

    /// Mark a bit as dirty (thread-safe)
    #[inline]
    pub fn mark_dirty(&self, bit: u8) {
        debug_assert!(bit < 64, "Dirty bit out of range");
        // SAFETY: We only access through atomic operations
        let atomic = unsafe { &*(self.inner.get() as *const AtomicU64) };
        atomic.fetch_or(1u64 << bit, Ordering::Release);
    }

    /// Take and clear the dirty mask atomically
    #[inline]
    pub fn take_dirty(&self) -> u64 {
        // SAFETY: We only access through atomic operations
        let atomic = unsafe { &*(self.inner.get() as *const AtomicU64) };
        atomic.swap(0, Ordering::AcqRel)
    }

    /// Check if any bits are dirty
    #[inline]
    pub fn is_dirty(&self) -> bool {
        // SAFETY: We only access through atomic operations
        let atomic = unsafe { &*(self.inner.get() as *const AtomicU64) };
        atomic.load(Ordering::Acquire) != 0
    }
}

// Ensure AtomicDirtyMask has same size/alignment as u64
const _: () = {
    assert!(core::mem::size_of::<AtomicDirtyMask>() == 8);
    assert!(core::mem::align_of::<AtomicDirtyMask>() == 8);
};
```

### 4. Platform Error Handling Wrapper

Safe wrapper for platform-specific system calls:

```rust
//! Safe wrappers for platform-specific I/O operations

use std::io;

#[cfg(target_os = "linux")]
pub mod linux {
    use super::*;
    
    /// Create an epoll instance with proper error handling
    pub fn epoll_create() -> io::Result<i32> {
        // SAFETY: epoll_create1 is safe to call with valid flags
        let fd = unsafe { libc::epoll_create1(libc::EPOLL_CLOEXEC) };
        
        if fd < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(fd)
        }
    }
    
    /// Register a file descriptor with epoll
    pub fn epoll_ctl_add(
        epoll_fd: i32,
        fd: i32,
        events: u32,
        user_data: u64,
    ) -> io::Result<()> {
        let mut event = libc::epoll_event {
            events,
            u64: user_data,
        };
        
        // SAFETY: All parameters are valid, event is properly initialized
        let result = unsafe {
            libc::epoll_ctl(epoll_fd, libc::EPOLL_CTL_ADD, fd, &mut event)
        };
        
        if result < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    
    /// Wait for epoll events with timeout
    pub fn epoll_wait(
        epoll_fd: i32,
        events: &mut [libc::epoll_event],
        timeout_ms: i32,
    ) -> io::Result<usize> {
        // SAFETY: events slice is valid and properly sized
        let count = unsafe {
            libc::epoll_wait(
                epoll_fd,
                events.as_mut_ptr(),
                events.len() as i32,
                timeout_ms,
            )
        };
        
        if count < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                Ok(0)
            } else {
                Err(err)
            }
        } else {
            Ok(count as usize)
        }
    }
}
```

### 5. Unwrap Replacement Patterns

Patterns for replacing panic-inducing code:

```rust
//! Patterns for replacing unwrap() with proper error handling

use once_cell::sync::Lazy;
use regex::Regex;

// BEFORE: Regex::new(...).unwrap() called on every invocation
// fn is_valid_name(name: &str) -> bool {
//     let pattern = Regex::new(r"^[a-z][a-z0-9-]*$").unwrap();
//     pattern.is_match(name)
// }

// AFTER: Compile regex once at startup
static KEBAB_CASE_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^[a-z][a-z0-9-]*$")
        .expect("KEBAB_CASE_PATTERN regex is invalid - this is a bug")
});

pub fn is_valid_kebab_case(name: &str) -> bool {
    KEBAB_CASE_PATTERN.is_match(name)
}

// For fallible operations, use Result propagation
pub fn process_data(data: &[u8]) -> Result<ProcessedData, ProcessError> {
    let header = parse_header(data)?;  // Propagate error instead of unwrap
    let body = parse_body(&data[header.body_offset..])?;
    Ok(ProcessedData { header, body })
}

// For Option types where None indicates a bug, use expect with context
pub fn get_required_config(key: &str) -> &'static str {
    CONFIG.get(key)
        .expect(&format!("Required config key '{}' not found - check initialization", key))
}
```

## Data Models

### SafetyError Enum

```rust
/// Comprehensive error type for safety validation failures
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SafetyError {
    BufferTooSmall { needed: usize, actual: usize },
    Misaligned { needed: usize, actual: usize },
    OffsetOutOfBounds { offset: usize, length: usize },
    Overflow,
    InvalidMagic { expected: u32, actual: u32 },
    VersionMismatch { expected: u32, actual: u32 },
}

impl core::fmt::Display for SafetyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BufferTooSmall { needed, actual } => {
                write!(f, "buffer too small: needed {} bytes, got {}", needed, actual)
            }
            Self::Misaligned { needed, actual } => {
                write!(f, "pointer misaligned: needed {} byte alignment, offset is {}", needed, actual)
            }
            Self::OffsetOutOfBounds { offset, length } => {
                write!(f, "offset {} out of bounds for length {}", offset, length)
            }
            Self::Overflow => write!(f, "integer overflow in size calculation"),
            Self::InvalidMagic { expected, actual } => {
                write!(f, "invalid magic: expected 0x{:08X}, got 0x{:08X}", expected, actual)
            }
            Self::VersionMismatch { expected, actual } => {
                write!(f, "version mismatch: expected {}, got {}", expected, actual)
            }
        }
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Deserialization Safety Invariant

*For any* type T with known size and alignment, and *for any* byte slice, the safe deserializer succeeds if and only if:
- `slice.len() >= size_of::<T>()` AND
- `slice.as_ptr() as usize % align_of::<T>() == 0`

When these conditions are not met, the deserializer returns an appropriate error without performing any unsafe operations.

**Validates: Requirements 1.1, 1.2, 1.3, 1.5**

### Property 2: Atomic Alignment Safety

*For any* atomic type (AtomicU64, AtomicU32, etc.) and *for any* memory region, atomic access operations succeed if and only if the memory address is aligned to the type's alignment requirement (8 bytes for AtomicU64, 4 bytes for AtomicU32).

When alignment requirements are not met, the operation returns an error or uses a safe fallback.

**Validates: Requirements 2.1, 2.3, 2.5**

### Property 3: Pointer Bounds Safety

*For any* buffer of length N and *for any* read operation at offset O with size S, the read succeeds if and only if `O + S <= N`.

When bounds would be exceeded, the operation returns an error without performing any memory access.

**Validates: Requirements 3.1, 3.2, 3.3, 3.5**

### Property 4: Bounds Check Utility Correctness

*For any* offset, size, and buffer length, `check_bounds(offset, size, length)`:
- Returns `Ok(())` when `offset + size <= length` (without overflow)
- Returns `Err(SafetyError::OffsetOutOfBounds { offset, length })` when `offset + size > length`
- Returns `Err(SafetyError::Overflow)` when `offset + size` would overflow

The error contains the actual offset and length values for debugging.

**Validates: Requirements 7.1, 7.3**

### Property 5: Alignment Check Utility Correctness

*For any* pointer address and *for any* type T with alignment requirement A, `check_alignment::<T>(ptr)`:
- Returns `Ok(())` when `ptr as usize % A == 0`
- Returns `Err(SafetyError::Misaligned { needed: A, actual: ptr % A })` otherwise

The error contains the required alignment and actual misalignment for debugging.

**Validates: Requirements 7.2, 7.3**

### Property 6: Safe Deserializer Round-Trip

*For any* valid serialized value of type T, deserializing and then re-serializing produces an equivalent byte sequence. This ensures the safe wrappers don't corrupt data while adding safety checks.

**Validates: Requirements 1.1, 1.2**



## Error Handling

### Error Propagation Strategy

All safety validation functions return `Result<T, SafetyError>` to enable proper error propagation:

```rust
// Example: Chained validation with early return
pub fn parse_message(buffer: &[u8]) -> Result<Message, SafetyError> {
    // Validate header
    check_bounds(0, HEADER_SIZE, buffer.len())?;
    check_alignment::<MessageHeader>(buffer.as_ptr())?;
    
    // SAFETY: We verified bounds and alignment above
    let header = unsafe { &*(buffer.as_ptr() as *const MessageHeader) };
    
    // Validate body based on header length
    let body_len = header.body_length as usize;
    check_bounds(HEADER_SIZE, body_len, buffer.len())?;
    
    Ok(Message { header, body: &buffer[HEADER_SIZE..HEADER_SIZE + body_len] })
}
```

### Error Context

Errors include sufficient context for debugging:
- `BufferTooSmall`: includes needed and actual sizes
- `Misaligned`: includes required alignment and actual offset
- `OffsetOutOfBounds`: includes offset and buffer length
- `Overflow`: indicates arithmetic overflow in size calculation

### Panic Replacement Strategy

| Pattern | Replacement |
|---------|-------------|
| `slice.get(i).unwrap()` | `slice.get(i).ok_or(IndexError)?` |
| `Regex::new(r"...").unwrap()` | `static REGEX: Lazy<Regex> = ...` |
| `mutex.lock().unwrap()` | `mutex.lock().map_err(PoisonError)?` |
| `option.unwrap()` | `option.ok_or(MissingValueError)?` |

## Testing Strategy

### Dual Testing Approach

This feature requires both unit tests and property-based tests:

1. **Unit Tests**: Verify specific examples, edge cases, and error conditions
2. **Property Tests**: Verify universal properties across all valid inputs

### Property-Based Testing Framework

Use `proptest` crate for Rust property-based testing:

```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]
    
    // Property 1: Deserialization safety
    #[test]
    fn prop_deserialize_validates_size(
        buffer_len in 0usize..1000,
        type_size in 1usize..100,
    ) {
        let buffer = vec![0u8; buffer_len];
        let result = check_size_for_type(type_size, &buffer);
        
        if buffer_len >= type_size {
            prop_assert!(result.is_ok());
        } else {
            prop_assert!(matches!(result, Err(SafetyError::BufferTooSmall { .. })));
        }
    }
}
```

### Test Configuration

- Minimum 100 iterations per property test (proptest default is 256)
- Each property test references its design document property
- Tag format: `Feature: codebase-safety-audit, Property N: description`

### Unit Test Coverage

Unit tests focus on:
- Specific boundary conditions (size = 0, size = MAX)
- Alignment edge cases (1-byte, 2-byte, 4-byte, 8-byte, 16-byte)
- Error message content verification
- Integration with existing crate APIs

### Static Analysis

In addition to runtime tests, enable these clippy lints:
- `clippy::undocumented_unsafe_blocks` - Require SAFETY comments
- `clippy::unwrap_used` - Flag unwrap() in non-test code
- `clippy::expect_used` - Flag expect() in non-test code (with exceptions)

```toml
# .clippy.toml additions
warn = [
    "clippy::undocumented_unsafe_blocks",
]

# In lib.rs for production crates
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
```

## Implementation Notes

### Migration Strategy

1. **Phase 1**: Add `dx-safety` crate with validation utilities
2. **Phase 2**: Update `crates/serializer` to use safe wrappers
3. **Phase 3**: Fix `crates/www/morph` atomic casting
4. **Phase 4**: Update `crates/www/reactor` platform code
5. **Phase 5**: Audit and fix unwrap() usage across codebase
6. **Phase 6**: Add SAFETY documentation to remaining unsafe blocks

### Backward Compatibility

- Safe wrappers provide the same API as unsafe originals
- Performance impact is minimal (single branch per operation)
- Existing tests continue to pass with safe implementations

### Performance Considerations

- Bounds checks are single comparisons (predictable branch)
- Alignment checks are bitwise AND operations
- No heap allocation in validation paths
- Checks can be elided by optimizer when provably safe
