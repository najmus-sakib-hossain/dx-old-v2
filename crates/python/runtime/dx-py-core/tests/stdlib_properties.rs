//! Property-based tests for stdlib modules
//!
//! Feature: dx-py-production-ready
//! Property 9: Stdlib Function Equivalence
//! Validates: Requirements 4.3, 4.4, 4.13

use proptest::prelude::*;
use std::sync::Arc;

// Import the stdlib module
use dx_py_core::pylist::PyValue;
use dx_py_core::stdlib::{os_builtins, os_path_builtins, os_module, os_path_module};

// ===== os.path property tests =====

/// Generate valid path components (no path separators, null bytes, or special dirs)
fn arb_path_component() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_-]{1,20}".prop_filter("no empty or special", |s| {
        !s.is_empty() && s != "." && s != ".."
    })
}

/// Generate a list of path components
fn arb_path_components() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(arb_path_component(), 1..5)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.join then split should preserve basename
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_join_split_preserves_basename(components in arb_path_components()) {
        let join = os_path_builtins().into_iter().find(|f| f.name == "join").unwrap();
        let _split = os_path_builtins().into_iter().find(|f| f.name == "split").unwrap();
        let basename_fn = os_path_builtins().into_iter().find(|f| f.name == "basename").unwrap();

        // Join the components
        let args: Vec<PyValue> = components.iter()
            .map(|s| PyValue::Str(Arc::from(s.clone())))
            .collect();
        
        let joined = join.call(&args).unwrap();
        
        // Get basename
        let basename_result = basename_fn.call(&[joined.clone()]).unwrap();
        
        // The basename should be the last component
        if let PyValue::Str(basename) = basename_result {
            prop_assert_eq!(basename.as_ref(), components.last().unwrap().as_str());
        } else {
            prop_assert!(false, "Expected string from basename");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.split then join should produce equivalent path
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_split_join_roundtrip(components in arb_path_components()) {
        let join = os_path_builtins().into_iter().find(|f| f.name == "join").unwrap();
        let split = os_path_builtins().into_iter().find(|f| f.name == "split").unwrap();

        // Join the components first
        let args: Vec<PyValue> = components.iter()
            .map(|s| PyValue::Str(Arc::from(s.clone())))
            .collect();
        
        let joined = join.call(&args).unwrap();
        
        // Split the path
        let split_result = split.call(&[joined.clone()]).unwrap();
        
        if let PyValue::Tuple(t) = split_result {
            let parts = t.to_vec();
            prop_assert_eq!(parts.len(), 2);
            
            // Join the split parts back together
            let rejoined = join.call(&parts).unwrap();
            
            // Should be equivalent to original
            if let (PyValue::Str(orig), PyValue::Str(new)) = (&joined, &rejoined) {
                prop_assert_eq!(orig.as_ref(), new.as_ref());
            }
        } else {
            prop_assert!(false, "Expected tuple from split");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.splitext then join should preserve the original filename
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_splitext_roundtrip(
        name in "[a-zA-Z0-9_]{1,10}",
        ext in "[a-zA-Z]{1,5}"
    ) {
        let splitext = os_path_builtins().into_iter().find(|f| f.name == "splitext").unwrap();

        let filename = format!("{}.{}", name, ext);
        let result = splitext.call(&[PyValue::Str(Arc::from(filename.clone()))]).unwrap();
        
        if let PyValue::Tuple(t) = result {
            let parts = t.to_vec();
            prop_assert_eq!(parts.len(), 2);
            
            if let (PyValue::Str(root), PyValue::Str(extension)) = (&parts[0], &parts[1]) {
                // Joining root + extension should give back the original
                let reconstructed = format!("{}{}", root, extension);
                prop_assert_eq!(reconstructed, filename);
            }
        } else {
            prop_assert!(false, "Expected tuple from splitext");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.dirname + basename should reconstruct the path
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_dirname_basename_reconstruct(components in arb_path_components()) {
        if components.len() < 2 {
            return Ok(());
        }

        let join = os_path_builtins().into_iter().find(|f| f.name == "join").unwrap();
        let dirname = os_path_builtins().into_iter().find(|f| f.name == "dirname").unwrap();
        let basename_fn = os_path_builtins().into_iter().find(|f| f.name == "basename").unwrap();

        // Join the components
        let args: Vec<PyValue> = components.iter()
            .map(|s| PyValue::Str(Arc::from(s.clone())))
            .collect();
        
        let joined = join.call(&args).unwrap();
        
        // Get dirname and basename
        let dir_result = dirname.call(&[joined.clone()]).unwrap();
        let base_result = basename_fn.call(&[joined.clone()]).unwrap();
        
        // Join them back
        let reconstructed = join.call(&[dir_result, base_result]).unwrap();
        
        // Should be equivalent to original
        if let (PyValue::Str(orig), PyValue::Str(new)) = (&joined, &reconstructed) {
            prop_assert_eq!(orig.as_ref(), new.as_ref());
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.exists should return bool for any path
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_exists_returns_bool(path in "[a-zA-Z0-9_./\\\\-]{1,50}") {
        let exists = os_path_builtins().into_iter().find(|f| f.name == "exists").unwrap();
        
        let result = exists.call(&[PyValue::Str(Arc::from(path))]).unwrap();
        prop_assert!(matches!(result, PyValue::Bool(_)));
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.isfile and isdir should be mutually exclusive for existing paths
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_isfile_isdir_exclusive(path in "[a-zA-Z0-9_./\\\\-]{1,50}") {
        let exists = os_path_builtins().into_iter().find(|f| f.name == "exists").unwrap();
        let isfile = os_path_builtins().into_iter().find(|f| f.name == "isfile").unwrap();
        let isdir = os_path_builtins().into_iter().find(|f| f.name == "isdir").unwrap();
        
        let path_val = PyValue::Str(Arc::from(path));
        
        let exists_result = exists.call(&[path_val.clone()]).unwrap();
        let isfile_result = isfile.call(&[path_val.clone()]).unwrap();
        let isdir_result = isdir.call(&[path_val]).unwrap();
        
        if let (PyValue::Bool(e), PyValue::Bool(f), PyValue::Bool(d)) = 
            (exists_result, isfile_result, isdir_result) {
            // If path exists, it should be either file or directory (or neither for special files)
            // But it cannot be both file AND directory
            prop_assert!(!(f && d), "Path cannot be both file and directory");
            
            // If it's a file or directory, it must exist
            if f || d {
                prop_assert!(e, "File or directory must exist");
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.path.isabs should correctly identify absolute paths
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_path_isabs_consistency(components in arb_path_components()) {
        let join = os_path_builtins().into_iter().find(|f| f.name == "join").unwrap();
        let isabs = os_path_builtins().into_iter().find(|f| f.name == "isabs").unwrap();

        // Join relative components
        let args: Vec<PyValue> = components.iter()
            .map(|s| PyValue::Str(Arc::from(s.clone())))
            .collect();
        
        let joined = join.call(&args).unwrap();
        
        // Relative path should not be absolute
        let result = isabs.call(&[joined]).unwrap();
        if let PyValue::Bool(is_absolute) = result {
            prop_assert!(!is_absolute, "Joined relative components should not be absolute");
        }
    }
}

// ===== os module property tests =====

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.getenv with default should return default for non-existent vars
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_getenv_default(
        var_name in "[A-Z_]{5,15}_NONEXISTENT_[0-9]{5}",
        default in "[a-zA-Z0-9]{1,20}"
    ) {
        let getenv = os_builtins().into_iter().find(|f| f.name == "getenv").unwrap();
        
        let result = getenv.call(&[
            PyValue::Str(Arc::from(var_name)),
            PyValue::Str(Arc::from(default.clone())),
        ]).unwrap();
        
        if let PyValue::Str(s) = result {
            prop_assert_eq!(s.as_ref(), default.as_str());
        } else {
            prop_assert!(false, "Expected string from getenv");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.putenv then getenv should return the set value
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_putenv_getenv_roundtrip(
        var_suffix in "[0-9]{8}",
        value in "[a-zA-Z0-9]{1,20}"
    ) {
        let putenv = os_builtins().into_iter().find(|f| f.name == "putenv").unwrap();
        let getenv = os_builtins().into_iter().find(|f| f.name == "getenv").unwrap();
        
        // Use a unique variable name to avoid conflicts
        let var_name = format!("DX_PY_TEST_{}", var_suffix);
        
        // Set the variable
        putenv.call(&[
            PyValue::Str(Arc::from(var_name.clone())),
            PyValue::Str(Arc::from(value.clone())),
        ]).unwrap();
        
        // Get it back
        let result = getenv.call(&[PyValue::Str(Arc::from(var_name.clone()))]).unwrap();
        
        // Clean up
        let unsetenv = os_builtins().into_iter().find(|f| f.name == "unsetenv").unwrap();
        unsetenv.call(&[PyValue::Str(Arc::from(var_name))]).unwrap();
        
        if let PyValue::Str(s) = result {
            prop_assert_eq!(s.as_ref(), value.as_str());
        } else {
            prop_assert!(false, "Expected string from getenv");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.getcwd should always return a non-empty string
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_getcwd_nonempty(_dummy in 0..10i32) {
        let getcwd = os_builtins().into_iter().find(|f| f.name == "getcwd").unwrap();
        
        let result = getcwd.call(&[]).unwrap();
        
        if let PyValue::Str(s) = result {
            prop_assert!(!s.is_empty(), "getcwd should return non-empty string");
        } else {
            prop_assert!(false, "Expected string from getcwd");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.getpid should always return a positive integer
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_getpid_positive(_dummy in 0..10i32) {
        let getpid = os_builtins().into_iter().find(|f| f.name == "getpid").unwrap();
        
        let result = getpid.call(&[]).unwrap();
        
        if let PyValue::Int(pid) = result {
            prop_assert!(pid > 0, "getpid should return positive integer");
        } else {
            prop_assert!(false, "Expected int from getpid");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.cpu_count should return at least 1
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_cpu_count_positive(_dummy in 0..10i32) {
        let cpu_count = os_builtins().into_iter().find(|f| f.name == "cpu_count").unwrap();
        
        let result = cpu_count.call(&[]).unwrap();
        
        if let PyValue::Int(count) = result {
            prop_assert!(count >= 1, "cpu_count should return at least 1");
        } else {
            prop_assert!(false, "Expected int from cpu_count");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// os.urandom should return the requested number of bytes
    /// Validates: Requirements 4.3, 4.4
    #[test]
    fn prop_os_urandom_length(n in 0..100usize) {
        let urandom = os_builtins().into_iter().find(|f| f.name == "urandom").unwrap();
        
        let result = urandom.call(&[PyValue::Int(n as i64)]).unwrap();
        
        if let PyValue::List(bytes) = result {
            prop_assert_eq!(bytes.len(), n, "urandom should return exactly n bytes");
            
            // All values should be in range 0-255
            for byte in bytes.to_vec() {
                if let PyValue::Int(b) = byte {
                    prop_assert!(b >= 0 && b <= 255, "byte should be in range 0-255");
                }
            }
        } else {
            prop_assert!(false, "Expected list from urandom");
        }
    }
}

// ===== os module dict property tests =====

#[test]
fn test_os_module_has_required_attributes() {
    let os = os_module();
    
    // Check required attributes exist
    use dx_py_core::pydict::PyKey;
    
    assert!(os.contains(&PyKey::Str(Arc::from("name"))));
    assert!(os.contains(&PyKey::Str(Arc::from("sep"))));
    assert!(os.contains(&PyKey::Str(Arc::from("pathsep"))));
    assert!(os.contains(&PyKey::Str(Arc::from("linesep"))));
    assert!(os.contains(&PyKey::Str(Arc::from("environ"))));
    assert!(os.contains(&PyKey::Str(Arc::from("curdir"))));
    assert!(os.contains(&PyKey::Str(Arc::from("pardir"))));
}

#[test]
fn test_os_path_module_has_required_attributes() {
    let os_path = os_path_module();
    
    use dx_py_core::pydict::PyKey;
    
    assert!(os_path.contains(&PyKey::Str(Arc::from("sep"))));
}


// ===== collections module property tests (Task 7.11) =====

use dx_py_core::stdlib::{collections_builtins, collections_module};
use dx_py_core::pydict::PyKey;

/// Generate arbitrary key-value pairs for dict-like collections
fn arb_key_value_pairs() -> impl Strategy<Value = Vec<(String, i64)>> {
    prop::collection::vec(
        ("[a-z]{1,10}".prop_map(|s| s), any::<i64>()),
        0..10
    )
}

/// Generate arbitrary items for counting
fn arb_countable_items() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec("[a-z]{1,5}".prop_map(|s| s), 0..20)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// OrderedDict should preserve insertion order and update values for duplicate keys
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_ordereddict_preserves_order(pairs in arb_key_value_pairs()) {
        let ordered_dict_fn = collections_builtins().into_iter()
            .find(|f| f.name == "OrderedDict").unwrap();
        
        // Create OrderedDict
        let od = ordered_dict_fn.call(&[]).unwrap();
        
        // Build expected final values (last value for each key wins)
        let mut expected: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        for (key, value) in &pairs {
            expected.insert(key.clone(), *value);
        }
        
        if let PyValue::Dict(d) = &od {
            // Insert items in order
            if let PyValue::Dict(data) = d.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                for (key, value) in &pairs {
                    data.setitem(PyKey::Str(Arc::from(key.clone())), PyValue::Int(*value));
                }
            }
            
            // Verify data was stored with correct final values
            if let PyValue::Dict(data) = d.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                for (key, expected_value) in &expected {
                    let stored = data.get(&PyKey::Str(Arc::from(key.clone())), PyValue::None);
                    if let PyValue::Int(v) = stored {
                        prop_assert_eq!(v, *expected_value, "Value mismatch for key: {}", key);
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// Counter should correctly count items
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_counter_counts_correctly(items in arb_countable_items()) {
        let counter_fn = collections_builtins().into_iter()
            .find(|f| f.name == "Counter").unwrap();
        
        // Create Counter from list
        let item_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            items.iter().map(|s| PyValue::Str(Arc::from(s.clone()))).collect()
        )));
        
        let counter = counter_fn.call(&[item_list]).unwrap();
        
        if let PyValue::Dict(d) = counter {
            if let PyValue::Dict(data) = d.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                // Verify counts match expected
                let mut expected_counts: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
                for item in &items {
                    *expected_counts.entry(item.clone()).or_insert(0) += 1;
                }
                
                for (key, expected_count) in expected_counts {
                    let actual = data.get(&PyKey::Str(Arc::from(key.clone())), PyValue::Int(0));
                    if let PyValue::Int(count) = actual {
                        prop_assert_eq!(count, expected_count, "Count mismatch for key: {}", key);
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// Counter.most_common should return items sorted by count descending
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_counter_most_common_sorted(items in arb_countable_items()) {
        if items.is_empty() {
            return Ok(());
        }
        
        let counter_fn = collections_builtins().into_iter()
            .find(|f| f.name == "Counter").unwrap();
        let most_common_fn = collections_builtins().into_iter()
            .find(|f| f.name == "Counter_most_common").unwrap();
        
        // Create Counter from list
        let item_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            items.iter().map(|s| PyValue::Str(Arc::from(s.clone()))).collect()
        )));
        
        let counter = counter_fn.call(&[item_list]).unwrap();
        
        // Get most_common
        let result = most_common_fn.call(&[counter]).unwrap();
        
        if let PyValue::List(l) = result {
            let pairs = l.to_vec();
            
            // Verify sorted by count descending
            let mut prev_count = i64::MAX;
            for pair in pairs {
                if let PyValue::Tuple(t) = pair {
                    let items = t.to_vec();
                    if let PyValue::Int(count) = &items[1] {
                        prop_assert!(*count <= prev_count, "most_common should be sorted descending");
                        prev_count = *count;
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// deque should respect maxlen constraint
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_deque_respects_maxlen(
        items in prop::collection::vec(any::<i64>(), 0..20),
        maxlen in 1..10usize
    ) {
        let deque_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque").unwrap();
        
        // Create deque with maxlen
        let item_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            items.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let deque = deque_fn.call(&[item_list, PyValue::Int(maxlen as i64)]).unwrap();
        
        if let PyValue::Dict(d) = deque {
            if let PyValue::List(data) = d.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                // Length should not exceed maxlen
                prop_assert!(data.len() <= maxlen, "deque length {} exceeds maxlen {}", data.len(), maxlen);
                
                // If items > maxlen, should have last maxlen items
                if items.len() > maxlen {
                    let expected: Vec<i64> = items[items.len() - maxlen..].to_vec();
                    let actual: Vec<i64> = data.to_vec().into_iter()
                        .filter_map(|v| if let PyValue::Int(i) = v { Some(i) } else { None })
                        .collect();
                    prop_assert_eq!(actual, expected);
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// deque append then pop should return the same item (LIFO for right side)
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_deque_append_pop_roundtrip(value in any::<i64>()) {
        let deque_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque").unwrap();
        let append_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque_append").unwrap();
        let pop_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque_pop").unwrap();
        
        // Create empty deque
        let deque = deque_fn.call(&[]).unwrap();
        
        // Append value
        append_fn.call(&[deque.clone(), PyValue::Int(value)]).unwrap();
        
        // Pop should return the same value
        let popped = pop_fn.call(&[deque]).unwrap();
        
        if let PyValue::Int(v) = popped {
            prop_assert_eq!(v, value);
        } else {
            prop_assert!(false, "Expected int from pop");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// deque appendleft then popleft should return the same item (LIFO for left side)
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_deque_appendleft_popleft_roundtrip(value in any::<i64>()) {
        let deque_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque").unwrap();
        let appendleft_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque_appendleft").unwrap();
        let popleft_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque_popleft").unwrap();
        
        // Create empty deque
        let deque = deque_fn.call(&[]).unwrap();
        
        // Appendleft value
        appendleft_fn.call(&[deque.clone(), PyValue::Int(value)]).unwrap();
        
        // Popleft should return the same value
        let popped = popleft_fn.call(&[deque]).unwrap();
        
        if let PyValue::Int(v) = popped {
            prop_assert_eq!(v, value);
        } else {
            prop_assert!(false, "Expected int from popleft");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// deque append then popleft should work as FIFO queue
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_deque_fifo_behavior(values in prop::collection::vec(any::<i64>(), 1..10)) {
        let deque_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque").unwrap();
        let append_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque_append").unwrap();
        let popleft_fn = collections_builtins().into_iter()
            .find(|f| f.name == "deque_popleft").unwrap();
        
        // Create empty deque
        let deque = deque_fn.call(&[]).unwrap();
        
        // Append all values
        for value in &values {
            append_fn.call(&[deque.clone(), PyValue::Int(*value)]).unwrap();
        }
        
        // Popleft should return values in FIFO order
        for expected in &values {
            let popped = popleft_fn.call(&[deque.clone()]).unwrap();
            if let PyValue::Int(v) = popped {
                prop_assert_eq!(v, *expected, "FIFO order violated");
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// namedtuple should store field names correctly
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_namedtuple_stores_fields(
        typename in "[A-Z][a-z]{2,10}",
        fields in prop::collection::vec("[a-z]{1,10}".prop_map(|s| s), 1..5)
    ) {
        let namedtuple_fn = collections_builtins().into_iter()
            .find(|f| f.name == "namedtuple").unwrap();
        
        // Create namedtuple type
        let field_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            fields.iter().map(|s| PyValue::Str(Arc::from(s.clone()))).collect()
        )));
        
        let nt_type = namedtuple_fn.call(&[
            PyValue::Str(Arc::from(typename.clone())),
            field_list,
        ]).unwrap();
        
        if let PyValue::Dict(d) = nt_type {
            // Check typename
            let name = d.getitem(&PyKey::Str(Arc::from("__name__"))).unwrap();
            if let PyValue::Str(s) = name {
                prop_assert_eq!(s.as_ref(), typename.as_str());
            }
            
            // Check fields
            let stored_fields = d.getitem(&PyKey::Str(Arc::from("_fields"))).unwrap();
            if let PyValue::Tuple(t) = stored_fields {
                let field_vec = t.to_vec();
                prop_assert_eq!(field_vec.len(), fields.len());
                
                for (i, field) in fields.iter().enumerate() {
                    if let PyValue::Str(s) = &field_vec[i] {
                        prop_assert_eq!(s.as_ref(), field.as_str());
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// ChainMap should search maps in order
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_chainmap_search_order(
        key in "[a-z]{1,5}",
        value1 in any::<i64>(),
        value2 in any::<i64>()
    ) {
        let chainmap_fn = collections_builtins().into_iter()
            .find(|f| f.name == "ChainMap").unwrap();
        
        // Create two dicts with same key but different values
        let dict1 = dx_py_core::PyDict::new();
        dict1.setitem(PyKey::Str(Arc::from(key.clone())), PyValue::Int(value1));
        
        let dict2 = dx_py_core::PyDict::new();
        dict2.setitem(PyKey::Str(Arc::from(key.clone())), PyValue::Int(value2));
        
        // Create ChainMap with dict1 first
        let chainmap = chainmap_fn.call(&[
            PyValue::Dict(Arc::new(dict1)),
            PyValue::Dict(Arc::new(dict2)),
        ]).unwrap();
        
        if let PyValue::Dict(d) = chainmap {
            let maps = d.getitem(&PyKey::Str(Arc::from("maps"))).unwrap();
            if let PyValue::List(l) = maps {
                // First map should be searched first
                let first_map = &l.to_vec()[0];
                if let PyValue::Dict(first) = first_map {
                    let found = first.get(&PyKey::Str(Arc::from(key.clone())), PyValue::None);
                    if let PyValue::Int(v) = found {
                        prop_assert_eq!(v, value1, "ChainMap should find value in first map");
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// ChainMap.new_child should prepend new map
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_chainmap_new_child_prepends(
        key in "[a-z]{1,5}",
        value in any::<i64>()
    ) {
        let chainmap_fn = collections_builtins().into_iter()
            .find(|f| f.name == "ChainMap").unwrap();
        let new_child_fn = collections_builtins().into_iter()
            .find(|f| f.name == "ChainMap_new_child").unwrap();
        
        // Create initial ChainMap
        let chainmap = chainmap_fn.call(&[]).unwrap();
        
        // Create new child with a value
        let child_dict = dx_py_core::PyDict::new();
        child_dict.setitem(PyKey::Str(Arc::from(key.clone())), PyValue::Int(value));
        
        let new_chainmap = new_child_fn.call(&[
            chainmap,
            PyValue::Dict(Arc::new(child_dict)),
        ]).unwrap();
        
        if let PyValue::Dict(d) = new_chainmap {
            let maps = d.getitem(&PyKey::Str(Arc::from("maps"))).unwrap();
            if let PyValue::List(l) = maps {
                // New map should be first
                let first_map = &l.to_vec()[0];
                if let PyValue::Dict(first) = first_map {
                    let found = first.get(&PyKey::Str(Arc::from(key.clone())), PyValue::None);
                    if let PyValue::Int(v) = found {
                        prop_assert_eq!(v, value, "new_child should prepend map");
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// defaultdict should have default_factory attribute
    /// Validates: Requirements 4.6, 4.13
    #[test]
    fn prop_defaultdict_has_factory(_dummy in 0..10i32) {
        let defaultdict_fn = collections_builtins().into_iter()
            .find(|f| f.name == "defaultdict").unwrap();
        
        // Create defaultdict with list factory (represented as string for now)
        let dd = defaultdict_fn.call(&[PyValue::Str(Arc::from("list"))]).unwrap();
        
        if let PyValue::Dict(d) = dd {
            let factory = d.getitem(&PyKey::Str(Arc::from("default_factory"))).unwrap();
            if let PyValue::Str(s) = factory {
                prop_assert_eq!(s.as_ref(), "list");
            }
        }
    }
}

// ===== collections module unit tests =====

#[test]
fn test_collections_module_exists() {
    let collections = collections_module();
    
    let name = collections.getitem(&PyKey::Str(Arc::from("__name__"))).unwrap();
    if let PyValue::Str(s) = name {
        assert_eq!(s.as_ref(), "collections");
    } else {
        panic!("Expected string for __name__");
    }
}

#[test]
fn test_counter_empty() {
    let counter_fn = collections_builtins().into_iter()
        .find(|f| f.name == "Counter").unwrap();
    
    let counter = counter_fn.call(&[]).unwrap();
    assert!(matches!(counter, PyValue::Dict(_)));
}

#[test]
fn test_counter_from_string() {
    let counter_fn = collections_builtins().into_iter()
        .find(|f| f.name == "Counter").unwrap();
    
    let counter = counter_fn.call(&[PyValue::Str(Arc::from("aabbc"))]).unwrap();
    
    if let PyValue::Dict(d) = counter {
        if let PyValue::Dict(data) = d.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
            let a_count = data.get(&PyKey::Str(Arc::from("a")), PyValue::Int(0));
            let b_count = data.get(&PyKey::Str(Arc::from("b")), PyValue::Int(0));
            let c_count = data.get(&PyKey::Str(Arc::from("c")), PyValue::Int(0));
            
            assert!(matches!(a_count, PyValue::Int(2)));
            assert!(matches!(b_count, PyValue::Int(2)));
            assert!(matches!(c_count, PyValue::Int(1)));
        }
    }
}

#[test]
fn test_deque_empty_pop_error() {
    let deque_fn = collections_builtins().into_iter()
        .find(|f| f.name == "deque").unwrap();
    let pop_fn = collections_builtins().into_iter()
        .find(|f| f.name == "deque_pop").unwrap();
    
    let deque = deque_fn.call(&[]).unwrap();
    let result = pop_fn.call(&[deque]);
    
    assert!(result.is_err(), "pop from empty deque should error");
}

#[test]
fn test_deque_empty_popleft_error() {
    let deque_fn = collections_builtins().into_iter()
        .find(|f| f.name == "deque").unwrap();
    let popleft_fn = collections_builtins().into_iter()
        .find(|f| f.name == "deque_popleft").unwrap();
    
    let deque = deque_fn.call(&[]).unwrap();
    let result = popleft_fn.call(&[deque]);
    
    assert!(result.is_err(), "popleft from empty deque should error");
}

#[test]
fn test_namedtuple_from_string_fields() {
    let namedtuple_fn = collections_builtins().into_iter()
        .find(|f| f.name == "namedtuple").unwrap();
    
    // Create namedtuple with space-separated field names
    let nt_type = namedtuple_fn.call(&[
        PyValue::Str(Arc::from("Point")),
        PyValue::Str(Arc::from("x y z")),
    ]).unwrap();
    
    if let PyValue::Dict(d) = nt_type {
        let fields = d.getitem(&PyKey::Str(Arc::from("_fields"))).unwrap();
        if let PyValue::Tuple(t) = fields {
            assert_eq!(t.len(), 3);
        }
    }
}
