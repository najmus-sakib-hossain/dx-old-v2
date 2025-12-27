//! SIMD-accelerated parsing utilities for DXM.
//!
//! This module provides SIMD-accelerated implementations of common parsing
//! operations. On x86_64 platforms with AVX2 support, these functions can
//! achieve significant speedups (2x or more) compared to scalar implementations.
//!
//! On platforms without SIMD support, fallback scalar implementations are used.

/// Find the first occurrence of a byte in a slice using SIMD when available.
///
/// This is useful for quickly scanning through large documents to find
/// delimiters like `|`, `\n`, `@`, etc.
#[inline]
pub fn find_byte(haystack: &[u8], needle: u8) -> Option<usize> {
    // Use memchr for optimized byte searching (it uses SIMD internally)
    memchr::memchr(needle, haystack)
}

/// Find the first occurrence of any byte in a set using SIMD when available.
///
/// This is useful for finding any of several delimiters at once.
#[inline]
pub fn find_any_byte(haystack: &[u8], needles: &[u8]) -> Option<usize> {
    match needles.len() {
        0 => None,
        1 => memchr::memchr(needles[0], haystack),
        2 => memchr::memchr2(needles[0], needles[1], haystack),
        3 => memchr::memchr3(needles[0], needles[1], needles[2], haystack),
        _ => haystack.iter().position(|b| needles.contains(b)),
    }
}

/// Count occurrences of a byte in a slice using SIMD when available.
#[inline]
pub fn count_byte(haystack: &[u8], needle: u8) -> usize {
    memchr::memchr_iter(needle, haystack).count()
}

/// Find the first newline character in a slice.
#[inline]
pub fn find_newline(haystack: &[u8]) -> Option<usize> {
    find_byte(haystack, b'\n')
}

/// Find the first pipe character in a slice.
#[inline]
pub fn find_pipe(haystack: &[u8]) -> Option<usize> {
    find_byte(haystack, b'|')
}

/// Find the first occurrence of a delimiter (newline or pipe).
#[inline]
pub fn find_delimiter(haystack: &[u8]) -> Option<usize> {
    memchr::memchr2(b'\n', b'|', haystack)
}

/// Check if SIMD acceleration is available on this platform.
///
/// Returns true if the platform supports SIMD-accelerated operations.
/// The memchr crate automatically uses SIMD when available.
#[inline]
pub fn is_simd_available() -> bool {
    // memchr uses SIMD automatically on supported platforms
    cfg!(any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "aarch64"
    ))
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_byte_empty() {
        assert_eq!(find_byte(b"", b'x'), None);
    }

    #[test]
    fn test_find_byte_not_found() {
        assert_eq!(find_byte(b"hello world", b'x'), None);
    }

    #[test]
    fn test_find_byte_found_start() {
        assert_eq!(find_byte(b"hello", b'h'), Some(0));
    }

    #[test]
    fn test_find_byte_found_middle() {
        assert_eq!(find_byte(b"hello", b'l'), Some(2));
    }

    #[test]
    fn test_find_byte_found_end() {
        assert_eq!(find_byte(b"hello", b'o'), Some(4));
    }

    #[test]
    fn test_find_byte_large_input() {
        let input = vec![b'a'; 1000];
        assert_eq!(find_byte(&input, b'a'), Some(0));
        assert_eq!(find_byte(&input, b'b'), None);

        let mut input_with_needle = vec![b'a'; 500];
        input_with_needle.push(b'x');
        input_with_needle.extend(vec![b'a'; 499]);
        assert_eq!(find_byte(&input_with_needle, b'x'), Some(500));
    }

    #[test]
    fn test_find_any_byte_empty() {
        assert_eq!(find_any_byte(b"", &[b'x', b'y']), None);
        assert_eq!(find_any_byte(b"hello", &[]), None);
    }

    #[test]
    fn test_find_any_byte_found() {
        assert_eq!(find_any_byte(b"hello|world", &[b'|', b'\n']), Some(5));
        assert_eq!(find_any_byte(b"hello\nworld", &[b'|', b'\n']), Some(5));
    }

    #[test]
    fn test_count_byte_empty() {
        assert_eq!(count_byte(b"", b'x'), 0);
    }

    #[test]
    fn test_count_byte_none() {
        assert_eq!(count_byte(b"hello", b'x'), 0);
    }

    #[test]
    fn test_count_byte_some() {
        assert_eq!(count_byte(b"hello", b'l'), 2);
        assert_eq!(count_byte(b"hello", b'h'), 1);
    }

    #[test]
    fn test_count_byte_large_input() {
        let input = vec![b'a'; 1000];
        assert_eq!(count_byte(&input, b'a'), 1000);
        assert_eq!(count_byte(&input, b'b'), 0);
    }

    #[test]
    fn test_find_newline() {
        assert_eq!(find_newline(b"hello\nworld"), Some(5));
        assert_eq!(find_newline(b"hello"), None);
    }

    #[test]
    fn test_find_pipe() {
        assert_eq!(find_pipe(b"col1|col2"), Some(4));
        assert_eq!(find_pipe(b"no pipe here"), None);
    }

    #[test]
    fn test_find_delimiter() {
        assert_eq!(find_delimiter(b"hello|world"), Some(5));
        assert_eq!(find_delimiter(b"hello\nworld"), Some(5));
        assert_eq!(find_delimiter(b"hello"), None);
    }

    #[test]
    fn test_is_simd_available() {
        // This should return true on x86_64, x86, or aarch64
        let available = is_simd_available();
        // Just verify it doesn't panic
        println!("SIMD available: {}", available);
    }
}
