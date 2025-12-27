//! Property-based tests for dx-safety utilities.
//!
//! These tests verify the correctness properties defined in the design document:
//! - Property 4: Bounds Check Utility Correctness
//! - Property 5: Alignment Check Utility Correctness

#[cfg(test)]
mod property_tests {
    use crate::{check_alignment, check_bounds, check_cast, SafetyError};
    use proptest::prelude::*;

    // ========================================================================
    // Property 4: Bounds Check Utility Correctness
    // Feature: codebase-safety-audit, Property 4: Bounds Check Utility Correctness
    // Validates: Requirements 7.1, 7.3
    // ========================================================================

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(1000))]

        /// Property 4: For any offset, size, and buffer length, check_bounds returns:
        /// - Ok(()) when offset + size <= length (without overflow)
        /// - Err(OffsetOutOfBounds) when offset + size > length
        /// - Err(Overflow) when offset + size would overflow
        #[test]
        fn prop_bounds_check_correctness(
            offset in 0usize..10000,
            size in 0usize..10000,
            length in 0usize..10000,
        ) {
            let result = check_bounds(offset, size, length);

            match offset.checked_add(size) {
                Some(end) if end <= length => {
                    // Should succeed
                    prop_assert!(
                        result.is_ok(),
                        "Expected Ok for offset={}, size={}, length={}, got {:?}",
                        offset, size, length, result
                    );
                }
                Some(_) => {
                    // Should fail with OffsetOutOfBounds
                    let is_oob = matches!(result, Err(SafetyError::OffsetOutOfBounds { .. }));
                    prop_assert!(
                        is_oob,
                        "Expected OffsetOutOfBounds for offset={}, size={}, length={}, got {:?}",
                        offset, size, length, result
                    );
                    // Verify error contains correct values
                    if let Err(SafetyError::OffsetOutOfBounds { offset: o, length: l }) = result {
                        prop_assert_eq!(o, offset);
                        prop_assert_eq!(l, length);
                    }
                }
                None => {
                    // Should fail with Overflow
                    let is_overflow = matches!(result, Err(SafetyError::Overflow));
                    prop_assert!(
                        is_overflow,
                        "Expected Overflow for offset={}, size={}, got {:?}",
                        offset, size, result
                    );
                }
            }
        }

        /// Property 4 (edge case): Test with values near usize::MAX to verify overflow detection
        #[test]
        fn prop_bounds_check_overflow_detection(
            base in (usize::MAX - 1000)..=usize::MAX,
            add in 1usize..1000,
        ) {
            let result = check_bounds(base, add, 100);

            // These should always overflow or be out of bounds
            prop_assert!(
                result.is_err(),
                "Expected error for base={}, add={}, got Ok",
                base, add
            );

            // If it overflows, should be Overflow error
            if base.checked_add(add).is_none() {
                let is_overflow = matches!(result, Err(SafetyError::Overflow));
                prop_assert!(
                    is_overflow,
                    "Expected Overflow for base={}, add={}, got {:?}",
                    base, add, result
                );
            }
        }

        /// Property 4: check_bounds validates buffer has enough bytes
        #[test]
        fn prop_check_bounds_size_validation(
            buffer_len in 0usize..100,
        ) {
            // Test against various type sizes
            for type_size in [1usize, 2, 4, 8, 16, 32, 64] {
                let result = check_bounds(0, type_size, buffer_len);

                if buffer_len >= type_size {
                    prop_assert!(result.is_ok());
                } else {
                    prop_assert!(result.is_err());
                }
            }
        }
    }

    // ========================================================================
    // Property 5: Alignment Check Utility Correctness
    // Feature: codebase-safety-audit, Property 5: Alignment Check Utility Correctness
    // Validates: Requirements 7.2, 7.3
    // ========================================================================

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(1000))]

        /// Property 5: For any pointer address and alignment requirement,
        /// check_alignment returns Ok iff ptr % align == 0
        #[test]
        fn prop_alignment_check_correctness(
            // Use address values that simulate real pointer addresses
            address in 0usize..100000,
        ) {
            let ptr = address as *const u8;

            // Test u8 alignment (1 byte - always aligned)
            let result_u8 = check_alignment::<u8>(ptr);
            prop_assert!(result_u8.is_ok(), "u8 should always be aligned");

            // Test u16 alignment (2 bytes)
            let result_u16 = check_alignment::<u16>(ptr);
            if address % 2 == 0 {
                prop_assert!(result_u16.is_ok());
            } else {
                let is_misaligned = matches!(
                    result_u16,
                    Err(SafetyError::Misaligned { needed: 2, actual }) if actual == address % 2
                );
                prop_assert!(is_misaligned, "Expected Misaligned for u16 at address {}", address);
            }

            // Test u32 alignment (4 bytes)
            let result_u32 = check_alignment::<u32>(ptr);
            if address % 4 == 0 {
                prop_assert!(result_u32.is_ok());
            } else {
                let is_misaligned = matches!(
                    result_u32,
                    Err(SafetyError::Misaligned { needed: 4, actual }) if actual == address % 4
                );
                prop_assert!(is_misaligned, "Expected Misaligned for u32 at address {}", address);
            }

            // Test u64 alignment (8 bytes)
            let result_u64 = check_alignment::<u64>(ptr);
            if address % 8 == 0 {
                prop_assert!(result_u64.is_ok());
            } else {
                let is_misaligned = matches!(
                    result_u64,
                    Err(SafetyError::Misaligned { needed: 8, actual }) if actual == address % 8
                );
                prop_assert!(is_misaligned, "Expected Misaligned for u64 at address {}", address);
            }
        }

        /// Property 5: Verify error contains correct alignment information
        #[test]
        fn prop_alignment_error_contains_correct_values(
            // Generate addresses that are definitely misaligned for u64
            base in 0usize..10000,
            misalign in 1usize..8,
        ) {
            let address = base * 8 + misalign; // Guaranteed misaligned for u64
            let ptr = address as *const u8;

            let result = check_alignment::<u64>(ptr);

            let is_correct = matches!(
                result,
                Err(SafetyError::Misaligned { needed: 8, actual }) if actual == misalign
            );
            prop_assert!(
                is_correct,
                "Expected Misaligned with needed=8, actual={}, got {:?}",
                misalign, result
            );
        }
    }

    // ========================================================================
    // Combined Property Tests (check_cast)
    // ========================================================================

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(500))]

        /// Combined test: check_cast validates both size and alignment
        #[test]
        fn prop_check_cast_validates_both(
            buffer_len in 0usize..100,
            // Offset to create potential misalignment
            offset in 0usize..16,
        ) {
            // Create an aligned buffer
            let aligned_buffer: Vec<u64> = vec![0; (buffer_len / 8) + 2];
            let base_ptr = aligned_buffer.as_ptr() as *const u8;

            // Create a slice with potential misalignment
            let slice = if buffer_len > 0 && offset < buffer_len {
                // SAFETY: We're creating a test slice within bounds
                unsafe {
                    let ptr = base_ptr.add(offset % 8);
                    let len = buffer_len.saturating_sub(offset % 8);
                    core::slice::from_raw_parts(ptr, len.min(aligned_buffer.len() * 8 - (offset % 8)))
                }
            } else {
                &[][..]
            };

            // Test check_cast for u64
            let result = check_cast::<u64>(slice);

            let has_enough_size = slice.len() >= 8;
            let is_aligned = (slice.as_ptr() as usize) % 8 == 0;

            if has_enough_size && is_aligned {
                prop_assert!(result.is_ok());
            } else {
                prop_assert!(result.is_err());
            }
        }
    }
}
