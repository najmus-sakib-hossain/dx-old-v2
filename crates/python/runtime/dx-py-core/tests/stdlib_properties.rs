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
