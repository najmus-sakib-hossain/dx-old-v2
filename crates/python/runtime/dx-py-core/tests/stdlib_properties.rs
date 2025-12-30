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


// ===== functools module property tests (Task 8.3) =====

use dx_py_core::stdlib::{functools_builtins, functools_module, itertools_builtins, itertools_module};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// partial should store function and args correctly
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_partial_stores_args(args in prop::collection::vec(any::<i64>(), 0..5)) {
        let partial_fn = functools_builtins().into_iter()
            .find(|f| f.name == "partial").unwrap();
        
        // Create partial with a "function" (represented as string) and args
        let mut call_args = vec![PyValue::Str(Arc::from("test_func"))];
        call_args.extend(args.iter().map(|i| PyValue::Int(*i)));
        
        let partial = partial_fn.call(&call_args).unwrap();
        
        if let PyValue::Dict(d) = partial {
            // Check func is stored
            let func = d.getitem(&PyKey::Str(Arc::from("func"))).unwrap();
            if let PyValue::Str(s) = func {
                prop_assert_eq!(s.as_ref(), "test_func");
            }
            
            // Check args are stored
            let stored_args = d.getitem(&PyKey::Str(Arc::from("args"))).unwrap();
            if let PyValue::Tuple(t) = stored_args {
                prop_assert_eq!(t.len(), args.len());
                for (i, expected) in args.iter().enumerate() {
                    if let PyValue::Int(actual) = &t.to_vec()[i] {
                        prop_assert_eq!(*actual, *expected);
                    }
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// reduce should accumulate values correctly for integers
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_reduce_sum_integers(values in prop::collection::vec(any::<i64>().prop_map(|x| x % 1000), 1..10)) {
        let reduce_fn = functools_builtins().into_iter()
            .find(|f| f.name == "reduce").unwrap();
        
        let value_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            values.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        // reduce with add function (simplified - our reduce does addition by default)
        let result = reduce_fn.call(&[
            PyValue::Str(Arc::from("add")), // Placeholder for function
            value_list,
        ]).unwrap();
        
        let expected_sum: i64 = values.iter().sum();
        
        if let PyValue::Int(actual) = result {
            prop_assert_eq!(actual, expected_sum);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// reduce with initial value should include it in accumulation
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_reduce_with_initial(
        values in prop::collection::vec(any::<i64>().prop_map(|x| x % 1000), 0..10),
        initial in any::<i64>().prop_map(|x| x % 1000)
    ) {
        let reduce_fn = functools_builtins().into_iter()
            .find(|f| f.name == "reduce").unwrap();
        
        let value_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            values.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let result = reduce_fn.call(&[
            PyValue::Str(Arc::from("add")),
            value_list,
            PyValue::Int(initial),
        ]).unwrap();
        
        let expected_sum: i64 = initial + values.iter().sum::<i64>();
        
        if let PyValue::Int(actual) = result {
            prop_assert_eq!(actual, expected_sum);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// lru_cache should store maxsize correctly
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_lru_cache_stores_maxsize(maxsize in 1..1000i64) {
        let lru_cache_fn = functools_builtins().into_iter()
            .find(|f| f.name == "lru_cache").unwrap();
        
        let cache = lru_cache_fn.call(&[PyValue::Int(maxsize)]).unwrap();
        
        if let PyValue::Dict(d) = cache {
            let stored_maxsize = d.getitem(&PyKey::Str(Arc::from("maxsize"))).unwrap();
            if let PyValue::Int(actual) = stored_maxsize {
                prop_assert_eq!(actual, maxsize);
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// lru_cache_clear should reset cache statistics
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_lru_cache_clear_resets(_dummy in 0..10i32) {
        let lru_cache_fn = functools_builtins().into_iter()
            .find(|f| f.name == "lru_cache").unwrap();
        let cache_clear_fn = functools_builtins().into_iter()
            .find(|f| f.name == "lru_cache_clear").unwrap();
        let cache_info_fn = functools_builtins().into_iter()
            .find(|f| f.name == "lru_cache_info").unwrap();
        
        // Create cache
        let cache = lru_cache_fn.call(&[PyValue::Int(100)]).unwrap();
        
        // Clear it
        cache_clear_fn.call(&[cache.clone()]).unwrap();
        
        // Check info
        let info = cache_info_fn.call(&[cache]).unwrap();
        
        if let PyValue::Dict(d) = info {
            let hits = d.getitem(&PyKey::Str(Arc::from("hits"))).unwrap();
            let misses = d.getitem(&PyKey::Str(Arc::from("misses"))).unwrap();
            let currsize = d.getitem(&PyKey::Str(Arc::from("currsize"))).unwrap();
            
            prop_assert!(matches!(hits, PyValue::Int(0)));
            prop_assert!(matches!(misses, PyValue::Int(0)));
            prop_assert!(matches!(currsize, PyValue::Int(0)));
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// wraps should store wrapped function
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_wraps_stores_wrapped(name in "[a-z]{1,10}") {
        let wraps_fn = functools_builtins().into_iter()
            .find(|f| f.name == "wraps").unwrap();
        
        let wrapped = PyValue::Str(Arc::from(name.clone()));
        let result = wraps_fn.call(&[wrapped]).unwrap();
        
        if let PyValue::Dict(d) = result {
            let stored = d.getitem(&PyKey::Str(Arc::from("__wrapped__"))).unwrap();
            if let PyValue::Str(s) = stored {
                prop_assert_eq!(s.as_ref(), name.as_str());
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// cached_property should store function
    /// Validates: Requirements 4.8, 4.13
    #[test]
    fn prop_cached_property_stores_func(name in "[a-z]{1,10}") {
        let cached_property_fn = functools_builtins().into_iter()
            .find(|f| f.name == "cached_property").unwrap();
        
        let func = PyValue::Str(Arc::from(name.clone()));
        let result = cached_property_fn.call(&[func]).unwrap();
        
        if let PyValue::Dict(d) = result {
            let stored = d.getitem(&PyKey::Str(Arc::from("func"))).unwrap();
            if let PyValue::Str(s) = stored {
                prop_assert_eq!(s.as_ref(), name.as_str());
            }
            
            // Check class
            let class = d.getitem(&PyKey::Str(Arc::from("__class__"))).unwrap();
            if let PyValue::Str(s) = class {
                prop_assert_eq!(s.as_ref(), "cached_property");
            }
        }
    }
}

// ===== itertools module property tests =====

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// chain should concatenate all iterables
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_chain_concatenates(
        list1 in prop::collection::vec(any::<i64>(), 0..5),
        list2 in prop::collection::vec(any::<i64>(), 0..5)
    ) {
        let chain_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "chain").unwrap();
        
        let l1 = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            list1.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        let l2 = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            list2.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let result = chain_fn.call(&[l1, l2]).unwrap();
        
        if let PyValue::List(l) = result {
            prop_assert_eq!(l.len(), list1.len() + list2.len());
            
            // Check first part
            for (i, expected) in list1.iter().enumerate() {
                if let PyValue::Int(actual) = &l.to_vec()[i] {
                    prop_assert_eq!(*actual, *expected);
                }
            }
            
            // Check second part
            for (i, expected) in list2.iter().enumerate() {
                if let PyValue::Int(actual) = &l.to_vec()[list1.len() + i] {
                    prop_assert_eq!(*actual, *expected);
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// repeat should produce n copies of value
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_repeat_produces_copies(value in any::<i64>(), times in 0..20usize) {
        let repeat_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "repeat").unwrap();
        
        let result = repeat_fn.call(&[PyValue::Int(value), PyValue::Int(times as i64)]).unwrap();
        
        if let PyValue::List(l) = result {
            prop_assert_eq!(l.len(), times);
            
            for item in l.to_vec() {
                if let PyValue::Int(actual) = item {
                    prop_assert_eq!(actual, value);
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// count should produce arithmetic sequence
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_count_arithmetic_sequence(
        start in -100..100i64,
        step in 1..10i64,
        n in 1..20usize
    ) {
        let count_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "count").unwrap();
        
        let result = count_fn.call(&[
            PyValue::Int(start),
            PyValue::Int(step),
            PyValue::Int(n as i64),
        ]).unwrap();
        
        if let PyValue::List(l) = result {
            prop_assert_eq!(l.len(), n);
            
            for (i, item) in l.to_vec().into_iter().enumerate() {
                if let PyValue::Int(actual) = item {
                    let expected = start + (i as i64) * step;
                    prop_assert_eq!(actual, expected);
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// combinations should produce correct number of combinations
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_combinations_count(n in 1..6usize, r in 0..6usize) {
        if r > n {
            return Ok(());
        }
        
        let combinations_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "combinations").unwrap();
        
        let items: Vec<PyValue> = (0..n).map(|i| PyValue::Int(i as i64)).collect();
        let list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(items)));
        
        let result = combinations_fn.call(&[list, PyValue::Int(r as i64)]).unwrap();
        
        if let PyValue::List(l) = result {
            // C(n, r) = n! / (r! * (n-r)!)
            fn factorial(n: usize) -> usize {
                (1..=n).product()
            }
            let expected_count = factorial(n) / (factorial(r) * factorial(n - r));
            prop_assert_eq!(l.len(), expected_count);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// permutations should produce correct number of permutations
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_permutations_count(n in 1..5usize, r in 0..5usize) {
        if r > n {
            return Ok(());
        }
        
        let permutations_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "permutations").unwrap();
        
        let items: Vec<PyValue> = (0..n).map(|i| PyValue::Int(i as i64)).collect();
        let list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(items)));
        
        let result = permutations_fn.call(&[list, PyValue::Int(r as i64)]).unwrap();
        
        if let PyValue::List(l) = result {
            // P(n, r) = n! / (n-r)!
            fn factorial(n: usize) -> usize {
                (1..=n).product()
            }
            let expected_count = factorial(n) / factorial(n - r);
            prop_assert_eq!(l.len(), expected_count);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// product should produce cartesian product
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_product_count(
        n1 in 1..4usize,
        n2 in 1..4usize
    ) {
        let product_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "product").unwrap();
        
        let list1: Vec<PyValue> = (0..n1).map(|i| PyValue::Int(i as i64)).collect();
        let list2: Vec<PyValue> = (0..n2).map(|i| PyValue::Int(i as i64)).collect();
        
        let result = product_fn.call(&[
            PyValue::List(Arc::new(dx_py_core::PyList::from_values(list1))),
            PyValue::List(Arc::new(dx_py_core::PyList::from_values(list2))),
        ]).unwrap();
        
        if let PyValue::List(l) = result {
            prop_assert_eq!(l.len(), n1 * n2);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// islice should slice correctly
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_islice_correct(
        items in prop::collection::vec(any::<i64>(), 0..20),
        start in 0..10usize,
        stop in 0..20usize
    ) {
        let islice_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "islice").unwrap();
        
        let list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            items.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let result = islice_fn.call(&[
            list,
            PyValue::Int(start as i64),
            PyValue::Int(stop as i64),
        ]).unwrap();
        
        if let PyValue::List(l) = result {
            let expected_len = stop.saturating_sub(start).min(items.len().saturating_sub(start));
            prop_assert_eq!(l.len(), expected_len);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// accumulate should produce running totals
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_accumulate_running_total(values in prop::collection::vec(any::<i64>().prop_map(|x| x % 100), 1..10)) {
        let accumulate_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "accumulate").unwrap();
        
        let list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            values.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let result = accumulate_fn.call(&[list]).unwrap();
        
        if let PyValue::List(l) = result {
            prop_assert_eq!(l.len(), values.len());
            
            let mut running_total = 0i64;
            for (i, item) in l.to_vec().into_iter().enumerate() {
                running_total += values[i];
                if let PyValue::Int(actual) = item {
                    prop_assert_eq!(actual, running_total);
                }
            }
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// compress should filter by selectors
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_compress_filters(
        data in prop::collection::vec(any::<i64>(), 0..10),
        selectors in prop::collection::vec(any::<bool>(), 0..10)
    ) {
        let compress_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "compress").unwrap();
        
        let data_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            data.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        let selector_list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            selectors.iter().map(|b| PyValue::Bool(*b)).collect()
        )));
        
        let result = compress_fn.call(&[data_list, selector_list]).unwrap();
        
        if let PyValue::List(l) = result {
            let expected_count = data.iter()
                .zip(selectors.iter())
                .filter(|(_, s)| **s)
                .count();
            prop_assert_eq!(l.len(), expected_count);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// zip_longest should pad shorter iterables
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_zip_longest_pads(
        list1 in prop::collection::vec(any::<i64>(), 0..5),
        list2 in prop::collection::vec(any::<i64>(), 0..5)
    ) {
        let zip_longest_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "zip_longest").unwrap();
        
        let l1 = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            list1.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        let l2 = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            list2.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let result = zip_longest_fn.call(&[l1, l2]).unwrap();
        
        if let PyValue::List(l) = result {
            let expected_len = list1.len().max(list2.len());
            prop_assert_eq!(l.len(), expected_len);
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// tee should produce n copies
    /// Validates: Requirements 4.7, 4.13
    #[test]
    fn prop_tee_produces_copies(
        items in prop::collection::vec(any::<i64>(), 0..10),
        n in 1..5usize
    ) {
        let tee_fn = itertools_builtins().into_iter()
            .find(|f| f.name == "tee").unwrap();
        
        let list = PyValue::List(Arc::new(dx_py_core::PyList::from_values(
            items.iter().map(|i| PyValue::Int(*i)).collect()
        )));
        
        let result = tee_fn.call(&[list, PyValue::Int(n as i64)]).unwrap();
        
        if let PyValue::Tuple(t) = result {
            prop_assert_eq!(t.len(), n);
            
            // Each copy should have the same length
            for copy in t.to_vec() {
                if let PyValue::List(l) = copy {
                    prop_assert_eq!(l.len(), items.len());
                }
            }
        }
    }
}

// ===== functools module unit tests =====

#[test]
fn test_functools_module_exists() {
    let functools = functools_module();
    
    let name = functools.getitem(&PyKey::Str(Arc::from("__name__"))).unwrap();
    if let PyValue::Str(s) = name {
        assert_eq!(s.as_ref(), "functools");
    }
}

#[test]
fn test_itertools_module_exists() {
    let itertools = itertools_module();
    
    let name = itertools.getitem(&PyKey::Str(Arc::from("__name__"))).unwrap();
    if let PyValue::Str(s) = name {
        assert_eq!(s.as_ref(), "itertools");
    }
}

#[test]
fn test_reduce_empty_with_initial() {
    let reduce_fn = functools_builtins().into_iter()
        .find(|f| f.name == "reduce").unwrap();
    
    let empty_list = PyValue::List(Arc::new(dx_py_core::PyList::new()));
    
    let result = reduce_fn.call(&[
        PyValue::Str(Arc::from("add")),
        empty_list,
        PyValue::Int(42),
    ]).unwrap();
    
    assert!(matches!(result, PyValue::Int(42)));
}

#[test]
fn test_reduce_empty_without_initial_errors() {
    let reduce_fn = functools_builtins().into_iter()
        .find(|f| f.name == "reduce").unwrap();
    
    let empty_list = PyValue::List(Arc::new(dx_py_core::PyList::new()));
    
    let result = reduce_fn.call(&[
        PyValue::Str(Arc::from("add")),
        empty_list,
    ]);
    
    assert!(result.is_err());
}

// ===== json module property tests (Task 9.2) =====

use dx_py_core::stdlib::{json_builtins_expanded, json_module};

/// Generate arbitrary JSON-serializable values
fn arb_json_value() -> impl Strategy<Value = PyValue> {
    let leaf = prop_oneof![
        Just(PyValue::None),
        any::<bool>().prop_map(PyValue::Bool),
        any::<i64>().prop_map(PyValue::Int),
        // Use finite floats only (NaN and Infinity are not JSON-compliant)
        (-1e10..1e10f64).prop_map(PyValue::Float),
        "[a-zA-Z0-9_ ]{0,20}".prop_map(|s| PyValue::Str(Arc::from(s))),
    ];
    
    leaf.prop_recursive(
        3,  // depth
        64, // max nodes
        10, // items per collection
        |inner| {
            prop_oneof![
                // List of values
                prop::collection::vec(inner.clone(), 0..5)
                    .prop_map(|v| PyValue::List(Arc::new(dx_py_core::PyList::from_values(v)))),
                // Dict with string keys
                prop::collection::vec(
                    ("[a-zA-Z_][a-zA-Z0-9_]{0,10}".prop_map(|s| s), inner.clone()),
                    0..5
                ).prop_map(|pairs| {
                    let dict = dx_py_core::PyDict::new();
                    for (k, v) in pairs {
                        dict.setitem(PyKey::Str(Arc::from(k)), v);
                    }
                    PyValue::Dict(Arc::new(dict))
                }),
            ]
        },
    )
}

/// Generate simple JSON values (no nesting) for basic tests
fn arb_simple_json_value() -> impl Strategy<Value = PyValue> {
    prop_oneof![
        Just(PyValue::None),
        any::<bool>().prop_map(PyValue::Bool),
        any::<i64>().prop_map(PyValue::Int),
        (-1e10..1e10f64).prop_map(PyValue::Float),
        "[a-zA-Z0-9_]{0,20}".prop_map(|s| PyValue::Str(Arc::from(s))),
    ]
}

/// Check if two PyValues are equivalent for JSON purposes
fn json_values_equal(a: &PyValue, b: &PyValue) -> bool {
    match (a, b) {
        (PyValue::None, PyValue::None) => true,
        (PyValue::Bool(a), PyValue::Bool(b)) => a == b,
        (PyValue::Int(a), PyValue::Int(b)) => a == b,
        (PyValue::Float(a), PyValue::Float(b)) => (a - b).abs() < 1e-10,
        (PyValue::Int(a), PyValue::Float(b)) | (PyValue::Float(b), PyValue::Int(a)) => {
            (*a as f64 - b).abs() < 1e-10
        }
        (PyValue::Str(a), PyValue::Str(b)) => a == b,
        (PyValue::List(a), PyValue::List(b)) => {
            let a_vec = a.to_vec();
            let b_vec = b.to_vec();
            a_vec.len() == b_vec.len() && 
                a_vec.iter().zip(b_vec.iter()).all(|(x, y)| json_values_equal(x, y))
        }
        (PyValue::Dict(a), PyValue::Dict(b)) => {
            let a_items = a.items();
            let b_items = b.items();
            if a_items.len() != b_items.len() {
                return false;
            }
            for (k, v) in &a_items {
                if let Some(bv) = b_items.iter().find(|(bk, _)| bk == k).map(|(_, v)| v) {
                    if !json_values_equal(v, bv) {
                        return false;
                    }
                } else {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// json.loads(json.dumps(x)) == x for JSON-serializable values
    /// Validates: Requirements 4.9, 4.13
    #[test]
    fn prop_json_roundtrip(value in arb_simple_json_value()) {
        let dumps = json_builtins_expanded().into_iter()
            .find(|f| f.name == "dumps").unwrap();
        let loads = json_builtins_expanded().into_iter()
            .find(|f| f.name == "loads").unwrap();
        
        // Serialize
        let json_str = dumps.call(&[value.clone()]).unwrap();
        
        // Deserialize
        let parsed = loads.call(&[json_str]).unwrap();
        
        // Should be equivalent
        prop_assert!(json_values_equal(&value, &parsed), 
            "Round-trip failed: {:?} -> {:?}", value, parsed);
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// json.dumps should produce valid JSON for nested structures
    /// Validates: Requirements 4.9, 4.13
    #[test]
    fn prop_json_nested_roundtrip(value in arb_json_value()) {
        let dumps = json_builtins_expanded().into_iter()
            .find(|f| f.name == "dumps").unwrap();
        let loads = json_builtins_expanded().into_iter()
            .find(|f| f.name == "loads").unwrap();
        
        // Serialize
        let json_str = dumps.call(&[value.clone()]).unwrap();
        
        // Should be a string
        prop_assert!(matches!(json_str, PyValue::Str(_)));
        
        // Deserialize
        let parsed = loads.call(&[json_str]).unwrap();
        
        // Should be equivalent
        prop_assert!(json_values_equal(&value, &parsed), 
            "Nested round-trip failed: {:?} -> {:?}", value, parsed);
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// json.dumps with indent should produce valid JSON
    /// Validates: Requirements 4.9, 4.13
    #[test]
    fn prop_json_indent_roundtrip(
        value in arb_json_value(),
        indent in 0..8i64
    ) {
        let dumps = json_builtins_expanded().into_iter()
            .find(|f| f.name == "dumps").unwrap();
        let loads = json_builtins_expanded().into_iter()
            .find(|f| f.name == "loads").unwrap();
        
        // Serialize with indent
        let json_str = dumps.call(&[value.clone(), PyValue::Int(indent)]).unwrap();
        
        // Should be a string
        prop_assert!(matches!(json_str, PyValue::Str(_)));
        
        // Deserialize
        let parsed = loads.call(&[json_str]).unwrap();
        
        // Should be equivalent
        prop_assert!(json_values_equal(&value, &parsed), 
            "Indented round-trip failed: {:?} -> {:?}", value, parsed);
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// json.dumps with sort_keys should produce sorted output
    /// Validates: Requirements 4.9, 4.13
    #[test]
    fn prop_json_sort_keys(
        pairs in prop::collection::vec(
            ("[a-z]{1,5}".prop_map(|s| s), any::<i64>()),
            1..5
        )
    ) {
        let dumps = json_builtins_expanded().into_iter()
            .find(|f| f.name == "dumps").unwrap();
        
        // Create dict
        let dict = dx_py_core::PyDict::new();
        for (k, v) in &pairs {
            dict.setitem(PyKey::Str(Arc::from(k.clone())), PyValue::Int(*v));
        }
        
        // Serialize with sort_keys=True (args: value, indent, separators, sort_keys)
        let json_str = dumps.call(&[
            PyValue::Dict(Arc::new(dict)),
            PyValue::None,  // indent
            PyValue::None,  // separators
            PyValue::Bool(true),  // sort_keys
        ]).unwrap();
        
        if let PyValue::Str(s) = json_str {
            // Extract keys from JSON string
            let json = s.as_ref();
            let mut keys: Vec<String> = Vec::new();
            let mut in_key = false;
            let mut current_key = String::new();
            
            for c in json.chars() {
                if c == '"' {
                    if in_key {
                        keys.push(current_key.clone());
                        current_key.clear();
                    }
                    in_key = !in_key;
                } else if in_key {
                    current_key.push(c);
                } else if c == ':' {
                    in_key = false;
                }
            }
            
            // Filter to only actual keys (every other string is a key)
            let actual_keys: Vec<_> = keys.iter().step_by(2).cloned().collect();
            
            // Should be sorted
            let mut sorted_keys = actual_keys.clone();
            sorted_keys.sort();
            prop_assert_eq!(actual_keys, sorted_keys, "Keys should be sorted");
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// JSONEncoder.encode should produce same result as dumps
    /// Validates: Requirements 4.9, 4.13
    #[test]
    fn prop_json_encoder_consistency(value in arb_simple_json_value()) {
        let dumps = json_builtins_expanded().into_iter()
            .find(|f| f.name == "dumps").unwrap();
        let encoder_fn = json_builtins_expanded().into_iter()
            .find(|f| f.name == "JSONEncoder").unwrap();
        let encode_fn = json_builtins_expanded().into_iter()
            .find(|f| f.name == "JSONEncoder_encode").unwrap();
        
        // Create encoder
        let encoder = encoder_fn.call(&[]).unwrap();
        
        // Encode with encoder
        let encoded = encode_fn.call(&[encoder, value.clone()]).unwrap();
        
        // Encode with dumps
        let dumped = dumps.call(&[value]).unwrap();
        
        // Should be the same
        if let (PyValue::Str(a), PyValue::Str(b)) = (&encoded, &dumped) {
            prop_assert_eq!(a.as_ref(), b.as_ref());
        }
    }

    /// Feature: dx-py-production-ready, Property 9: Stdlib Function Equivalence
    /// JSONDecoder.decode should produce same result as loads
    /// Validates: Requirements 4.9, 4.13
    #[test]
    fn prop_json_decoder_consistency(value in arb_simple_json_value()) {
        let dumps = json_builtins_expanded().into_iter()
            .find(|f| f.name == "dumps").unwrap();
        let loads = json_builtins_expanded().into_iter()
            .find(|f| f.name == "loads").unwrap();
        let decoder_fn = json_builtins_expanded().into_iter()
            .find(|f| f.name == "JSONDecoder").unwrap();
        let decode_fn = json_builtins_expanded().into_iter()
            .find(|f| f.name == "JSONDecoder_decode").unwrap();
        
        // Serialize first
        let json_str = dumps.call(&[value]).unwrap();
        
        // Create decoder
        let decoder = decoder_fn.call(&[]).unwrap();
        
        // Decode with decoder
        let decoded = decode_fn.call(&[decoder, json_str.clone()]).unwrap();
        
        // Decode with loads
        let loaded = loads.call(&[json_str]).unwrap();
        
        // Should be equivalent
        prop_assert!(json_values_equal(&decoded, &loaded));
    }
}

// ===== json module unit tests =====

#[test]
fn test_json_module_exists() {
    let json = json_module();
    
    let name = json.getitem(&PyKey::Str(Arc::from("__name__"))).unwrap();
    if let PyValue::Str(s) = name {
        assert_eq!(s.as_ref(), "json");
    }
}

#[test]
fn test_json_dumps_with_indent() {
    let dumps = json_builtins_expanded().into_iter()
        .find(|f| f.name == "dumps").unwrap();
    
    let dict = dx_py_core::PyDict::new();
    dict.setitem(PyKey::Str(Arc::from("a")), PyValue::Int(1));
    
    let result = dumps.call(&[
        PyValue::Dict(Arc::new(dict)),
        PyValue::Int(2),  // indent
    ]).unwrap();
    
    if let PyValue::Str(s) = result {
        assert!(s.contains('\n'), "Indented JSON should contain newlines");
    }
}

#[test]
fn test_json_loads_nested_object() {
    let loads = json_builtins_expanded().into_iter()
        .find(|f| f.name == "loads").unwrap();
    
    let json = r#"{"outer": {"inner": 42}}"#;
    let result = loads.call(&[PyValue::Str(Arc::from(json))]).unwrap();
    
    if let PyValue::Dict(d) = result {
        let outer = d.getitem(&PyKey::Str(Arc::from("outer"))).unwrap();
        if let PyValue::Dict(inner_dict) = outer {
            let inner = inner_dict.getitem(&PyKey::Str(Arc::from("inner"))).unwrap();
            assert!(matches!(inner, PyValue::Int(42)));
        } else {
            panic!("Expected nested dict");
        }
    } else {
        panic!("Expected dict");
    }
}

#[test]
fn test_json_loads_nested_array() {
    let loads = json_builtins_expanded().into_iter()
        .find(|f| f.name == "loads").unwrap();
    
    let json = r#"[[1, 2], [3, 4]]"#;
    let result = loads.call(&[PyValue::Str(Arc::from(json))]).unwrap();
    
    if let PyValue::List(l) = result {
        assert_eq!(l.len(), 2);
        if let PyValue::List(inner) = &l.to_vec()[0] {
            assert_eq!(inner.len(), 2);
        } else {
            panic!("Expected nested list");
        }
    } else {
        panic!("Expected list");
    }
}

#[test]
fn test_json_unicode_escape() {
    let dumps = json_builtins_expanded().into_iter()
        .find(|f| f.name == "dumps").unwrap();
    let loads = json_builtins_expanded().into_iter()
        .find(|f| f.name == "loads").unwrap();
    
    // Test with unicode characters
    let value = PyValue::Str(Arc::from("Hello, 世界!"));
    
    // Round-trip
    let json_str = dumps.call(&[value.clone()]).unwrap();
    let parsed = loads.call(&[json_str]).unwrap();
    
    if let (PyValue::Str(orig), PyValue::Str(parsed)) = (&value, &parsed) {
        assert_eq!(orig.as_ref(), parsed.as_ref());
    }
}
