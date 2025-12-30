//! JIT Runtime Helpers
//!
//! This module provides runtime helper functions that are called from JIT-compiled code
//! for complex operations like string manipulation, power operations, and membership tests.
//!
//! These helpers bridge the gap between the JIT-compiled native code and the Python runtime,
//! ensuring correct semantics for operations that cannot be easily inlined.

use std::cmp::Ordering;
use std::ffi::c_void;

/// Opaque pointer to a Python object
/// In the actual runtime, this would be *mut PyObject
pub type PyObjectPtr = *mut c_void;

/// Runtime helper function signature for binary operations
/// Takes two PyObject pointers and returns a PyObject pointer
pub type RuntimeHelper = extern "C" fn(PyObjectPtr, PyObjectPtr) -> PyObjectPtr;

/// Runtime helper function signature for comparison operations
/// Takes two PyObject pointers and returns an i64 (-1, 0, or 1)
pub type CompareHelper = extern "C" fn(PyObjectPtr, PyObjectPtr) -> i64;

/// Runtime helper function signature for membership tests
/// Takes container and item pointers, returns 1 for true, 0 for false
pub type ContainsHelper = extern "C" fn(PyObjectPtr, PyObjectPtr) -> i64;

/// Collection of runtime helper functions for JIT code generation
///
/// The JIT compiler uses these helpers to implement complex operations
/// that cannot be easily expressed as inline machine code.
#[derive(Clone, Copy)]
pub struct RuntimeHelpers {
    /// String concatenation: a + b for strings
    pub string_concat: RuntimeHelper,
    /// String repetition: s * n for string * int
    pub string_repeat: RuntimeHelper,
    /// String comparison: returns -1, 0, or 1
    pub string_compare: CompareHelper,
    /// Power operation: base ** exp
    pub power: RuntimeHelper,
    /// List membership test: item in list
    pub contains_list: ContainsHelper,
    /// Dict/Set membership test: key in dict
    pub contains_dict: ContainsHelper,
    /// String membership test: substring in string
    pub contains_string: ContainsHelper,
    /// Generic membership test: dispatches by type
    pub contains: ContainsHelper,
}

impl RuntimeHelpers {
    /// Create a new RuntimeHelpers instance with all helper functions
    pub fn new() -> Self {
        Self {
            string_concat: rt_string_concat,
            string_repeat: rt_string_repeat,
            string_compare: rt_string_compare,
            power: rt_power,
            contains_list: rt_contains_list,
            contains_dict: rt_contains_dict,
            contains_string: rt_contains_string,
            contains: rt_contains,
        }
    }

    /// Get the address of a helper function for use in JIT code generation
    pub fn get_string_concat_addr(&self) -> usize {
        self.string_concat as usize
    }

    /// Get the address of string repeat helper
    pub fn get_string_repeat_addr(&self) -> usize {
        self.string_repeat as usize
    }

    /// Get the address of string compare helper
    pub fn get_string_compare_addr(&self) -> usize {
        self.string_compare as usize
    }

    /// Get the address of power helper
    pub fn get_power_addr(&self) -> usize {
        self.power as usize
    }

    /// Get the address of generic contains helper
    pub fn get_contains_addr(&self) -> usize {
        self.contains as usize
    }
}

impl Default for RuntimeHelpers {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// String Operation Helpers
// =============================================================================

/// String concatenation helper
///
/// Called from JIT for string + string operations.
/// Returns a new string that is the concatenation of a and b.
///
/// # Safety
/// The caller must ensure that both pointers are valid PyObject pointers
/// pointing to string objects.
#[no_mangle]
pub extern "C" fn rt_string_concat(a: PyObjectPtr, b: PyObjectPtr) -> PyObjectPtr {
    // In production, this would:
    // 1. Extract the string data from both PyObject pointers
    // 2. Concatenate the strings
    // 3. Create a new PyStr object
    // 4. Return the pointer to the new object
    //
    // For now, we implement a simplified version that works with raw string data
    // encoded in the pointer value for testing purposes.

    if a.is_null() || b.is_null() {
        return std::ptr::null_mut();
    }

    // Placeholder implementation - in production this would use PyStr
    // For now, return null to indicate the operation needs runtime support
    std::ptr::null_mut()
}

/// String repetition helper
///
/// Called from JIT for string * int operations.
/// Returns a new string that is s repeated n times.
///
/// # Safety
/// The caller must ensure that s is a valid string PyObject pointer
/// and n is a valid integer PyObject pointer.
#[no_mangle]
pub extern "C" fn rt_string_repeat(s: PyObjectPtr, n: PyObjectPtr) -> PyObjectPtr {
    if s.is_null() || n.is_null() {
        return std::ptr::null_mut();
    }

    // Placeholder implementation
    std::ptr::null_mut()
}

/// String comparison helper
///
/// Called from JIT for string comparison operations.
/// Returns -1 if a < b, 0 if a == b, 1 if a > b.
///
/// # Safety
/// The caller must ensure that both pointers are valid string PyObject pointers.
#[no_mangle]
pub extern "C" fn rt_string_compare(a: PyObjectPtr, b: PyObjectPtr) -> i64 {
    if a.is_null() && b.is_null() {
        return 0;
    }
    if a.is_null() {
        return -1;
    }
    if b.is_null() {
        return 1;
    }

    // Placeholder implementation
    0
}

// =============================================================================
// Power Operation Helper
// =============================================================================

/// Power operation helper
///
/// Called from JIT for base ** exp operations.
/// Handles both integer and float exponentiation.
///
/// # Behavior
/// - For integer base and non-negative integer exp: returns integer
/// - For integer base and negative integer exp: returns float
/// - For float base or float exp: returns float
/// - Special cases: 0**0 = 1, x**0 = 1, x**1 = x
///
/// # Safety
/// The caller must ensure that both pointers are valid numeric PyObject pointers.
#[no_mangle]
pub extern "C" fn rt_power(base: PyObjectPtr, exp: PyObjectPtr) -> PyObjectPtr {
    if base.is_null() || exp.is_null() {
        return std::ptr::null_mut();
    }

    // Placeholder implementation
    std::ptr::null_mut()
}

// =============================================================================
// Membership Test Helpers
// =============================================================================

/// List membership test helper
///
/// Called from JIT for `item in list` operations.
/// Performs linear search through the list.
///
/// # Returns
/// 1 if item is found in the list, 0 otherwise.
///
/// # Safety
/// The caller must ensure that container is a valid list PyObject pointer
/// and item is a valid PyObject pointer.
#[no_mangle]
pub extern "C" fn rt_contains_list(container: PyObjectPtr, _item: PyObjectPtr) -> i64 {
    if container.is_null() {
        return 0;
    }

    // Placeholder implementation
    0
}

/// Dict/Set membership test helper
///
/// Called from JIT for `key in dict` or `item in set` operations.
/// Performs O(1) hash lookup.
///
/// # Returns
/// 1 if key is found in the dict/set, 0 otherwise.
///
/// # Safety
/// The caller must ensure that container is a valid dict/set PyObject pointer
/// and key is a valid hashable PyObject pointer.
#[no_mangle]
pub extern "C" fn rt_contains_dict(container: PyObjectPtr, _key: PyObjectPtr) -> i64 {
    if container.is_null() {
        return 0;
    }

    // Placeholder implementation
    0
}

/// String membership test helper
///
/// Called from JIT for `substring in string` operations.
/// Performs substring search.
///
/// # Returns
/// 1 if substring is found in the string, 0 otherwise.
///
/// # Safety
/// The caller must ensure that both pointers are valid string PyObject pointers.
#[no_mangle]
pub extern "C" fn rt_contains_string(haystack: PyObjectPtr, needle: PyObjectPtr) -> i64 {
    if haystack.is_null() || needle.is_null() {
        return 0;
    }

    // Placeholder implementation
    0
}

/// Generic membership test helper
///
/// Called from JIT for `item in container` operations.
/// Dispatches to the appropriate specialized helper based on container type.
///
/// # Returns
/// 1 if item is found in the container, 0 otherwise.
///
/// # Safety
/// The caller must ensure that both pointers are valid PyObject pointers.
#[no_mangle]
pub extern "C" fn rt_contains(container: PyObjectPtr, _item: PyObjectPtr) -> i64 {
    if container.is_null() {
        return 0;
    }

    // In production, this would:
    // 1. Check the type tag of the container
    // 2. Dispatch to the appropriate specialized helper
    // 3. Or call __contains__ if it's a custom type

    // Placeholder implementation
    0
}

// =============================================================================
// Internal Helper Functions (for actual implementations)
// =============================================================================

/// Internal: Compute integer power with overflow handling
///
/// Returns (result, overflowed) tuple
pub fn int_power(base: i64, exp: u64) -> (i64, bool) {
    if exp == 0 {
        return (1, false);
    }
    if base == 0 {
        return (0, false);
    }
    if base == 1 {
        return (1, false);
    }
    if base == -1 {
        return (if exp % 2 == 0 { 1 } else { -1 }, false);
    }

    let mut result: i64 = 1;
    let mut b = base;
    let mut e = exp;

    while e > 0 {
        if e & 1 == 1 {
            match result.checked_mul(b) {
                Some(r) => result = r,
                None => return (0, true), // Overflow
            }
        }
        e >>= 1;
        if e > 0 {
            match b.checked_mul(b) {
                Some(r) => b = r,
                None => return (0, true), // Overflow
            }
        }
    }

    (result, false)
}

/// Internal: Compute float power
pub fn float_power(base: f64, exp: f64) -> f64 {
    base.powf(exp)
}

/// Internal: Compare two strings lexicographically
pub fn string_compare_internal(a: &str, b: &str) -> Ordering {
    a.cmp(b)
}

/// Internal: Concatenate two strings
pub fn string_concat_internal(a: &str, b: &str) -> String {
    let mut result = String::with_capacity(a.len() + b.len());
    result.push_str(a);
    result.push_str(b);
    result
}

/// Internal: Repeat a string n times
pub fn string_repeat_internal(s: &str, n: usize) -> String {
    s.repeat(n)
}

/// Internal: Check if a string contains a substring
pub fn string_contains_internal(haystack: &str, needle: &str) -> bool {
    haystack.contains(needle)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_int_power_basic() {
        assert_eq!(int_power(2, 0), (1, false));
        assert_eq!(int_power(2, 1), (2, false));
        assert_eq!(int_power(2, 10), (1024, false));
        assert_eq!(int_power(0, 0), (1, false)); // 0**0 = 1 by convention
        assert_eq!(int_power(0, 5), (0, false));
        assert_eq!(int_power(1, 1000), (1, false));
        assert_eq!(int_power(-1, 2), (1, false));
        assert_eq!(int_power(-1, 3), (-1, false));
    }

    #[test]
    fn test_int_power_overflow() {
        // This should overflow
        let (_, overflowed) = int_power(2, 63);
        assert!(overflowed);
    }

    #[test]
    fn test_float_power() {
        assert!((float_power(2.0, 3.0) - 8.0).abs() < 1e-10);
        assert!((float_power(4.0, 0.5) - 2.0).abs() < 1e-10);
        assert!((float_power(2.0, -1.0) - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_string_compare() {
        assert_eq!(string_compare_internal("abc", "abc"), Ordering::Equal);
        assert_eq!(string_compare_internal("abc", "abd"), Ordering::Less);
        assert_eq!(string_compare_internal("abd", "abc"), Ordering::Greater);
        assert_eq!(string_compare_internal("", "a"), Ordering::Less);
        assert_eq!(string_compare_internal("a", ""), Ordering::Greater);
    }

    #[test]
    fn test_string_concat() {
        assert_eq!(string_concat_internal("hello", " world"), "hello world");
        assert_eq!(string_concat_internal("", "test"), "test");
        assert_eq!(string_concat_internal("test", ""), "test");
        assert_eq!(string_concat_internal("", ""), "");
    }

    #[test]
    fn test_string_repeat() {
        assert_eq!(string_repeat_internal("ab", 3), "ababab");
        assert_eq!(string_repeat_internal("x", 5), "xxxxx");
        assert_eq!(string_repeat_internal("test", 0), "");
        assert_eq!(string_repeat_internal("", 10), "");
    }

    #[test]
    fn test_runtime_helpers_creation() {
        let helpers = RuntimeHelpers::new();
        assert!(helpers.get_string_concat_addr() != 0);
        assert!(helpers.get_string_repeat_addr() != 0);
        assert!(helpers.get_string_compare_addr() != 0);
        assert!(helpers.get_power_addr() != 0);
        assert!(helpers.get_contains_addr() != 0);
    }
}
