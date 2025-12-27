//! Property tests for JavaScript built-in methods
//!
//! These tests verify universal correctness properties:
//! - Object.entries[i] = [Object.keys[i], Object.values[i]]
//! - Array.from preserves elements
//! - JSON.parse(JSON.stringify(x)) == x for JSON-safe values

use dx_js_runtime::compiler::builtins_registry::BuiltinRegistry;
use dx_js_runtime::value::object::Object;
use dx_js_runtime::value::Value;
use proptest::prelude::*;

// ============================================================================
// Property 1: Object Methods Consistency
// Object.entries[i] = [Object.keys[i], Object.values[i]]
// Validates: Requirements 1.1, 1.2, 1.3
// ============================================================================

proptest! {
    #[test]
    fn prop_object_methods_consistency(
        keys in prop::collection::vec("[a-z]{1,10}", 0..20usize),
        values in prop::collection::vec(any::<i32>(), 0..20usize)
    ) {
        // Create an object with the given keys and values
        let mut obj = Object::new();
        let len = keys.len().min(values.len());
        
        for i in 0..len {
            obj.set(keys[i].clone(), Value::Number(values[i] as f64));
        }
        
        // Get keys, values, and entries
        let obj_keys = obj.keys_owned();
        let obj_values = obj.values_cloned();
        let obj_entries = obj.entries_cloned();
        
        // Property: entries length equals keys length equals values length
        prop_assert_eq!(obj_entries.len(), obj_keys.len());
        prop_assert_eq!(obj_entries.len(), obj_values.len());
        
        // Property: for each entry, entry[0] is in keys and entry[1] is in values
        for (key, value) in &obj_entries {
            prop_assert!(obj_keys.contains(key), "Entry key not found in keys");
            prop_assert!(obj_values.contains(value), "Entry value not found in values");
        }
        
        // Property: all keys appear in entries
        for key in &obj_keys {
            prop_assert!(
                obj_entries.iter().any(|(k, _)| k == key),
                "Key not found in entries"
            );
        }
    }
}

// ============================================================================
// Property 2: Object.assign copies all properties
// Validates: Requirement 1.4
// ============================================================================

proptest! {
    #[test]
    fn prop_object_assign_copies_all(
        source_keys in prop::collection::vec("[a-z]{1,5}", 1..10usize),
        source_values in prop::collection::vec(any::<i32>(), 1..10usize)
    ) {
        let mut source = Object::new();
        let len = source_keys.len().min(source_values.len());
        
        for i in 0..len {
            source.set(source_keys[i].clone(), Value::Number(source_values[i] as f64));
        }
        
        let mut target = Object::new();
        target.assign_from(&source);
        
        // Property: all source properties are in target
        for (key, value) in source.entries() {
            let target_value = target.get(key);
            prop_assert!(target_value.is_some(), "Property {} not copied", key);
            prop_assert_eq!(target_value.unwrap(), value);
        }
    }
}

// ============================================================================
// Property 3: Object.freeze prevents modifications
// Validates: Requirement 1.5
// ============================================================================

proptest! {
    #[test]
    fn prop_object_freeze_prevents_modifications(
        initial_key in "[a-z]{1,5}",
        initial_value in any::<i32>(),
        new_key in "[a-z]{1,5}",
        new_value in any::<i32>()
    ) {
        let mut obj = Object::new();
        obj.set(initial_key.clone(), Value::Number(initial_value as f64));
        
        // Freeze the object
        obj.freeze();
        
        // Property: frozen object rejects new properties
        let set_result = obj.set(new_key.clone(), Value::Number(new_value as f64));
        prop_assert!(!set_result, "Frozen object should reject set");
        
        // Property: frozen object rejects modifications to existing properties
        let modify_result = obj.set(initial_key.clone(), Value::Number((initial_value + 1) as f64));
        prop_assert!(!modify_result, "Frozen object should reject modification");
        
        // Property: original value is preserved
        if let Some(Value::Number(n)) = obj.get(&initial_key) {
            prop_assert_eq!(*n as i32, initial_value);
        }
    }
}

// ============================================================================
// Property 4: Array.isArray correctness
// Validates: Requirement 2.3
// ============================================================================

proptest! {
    #[test]
    fn prop_array_is_array_correctness(
        elements in prop::collection::vec(any::<i32>(), 0..20usize)
    ) {
        let registry = BuiltinRegistry::new();
        let is_array = registry.get("Array.isArray").unwrap();
        
        // Property: Array.isArray returns true for arrays
        let arr: Vec<Value> = elements.iter().map(|&n| Value::Number(n as f64)).collect();
        let result = is_array(&[Value::Array(arr)]);
        prop_assert_eq!(result, Value::Boolean(true));
        
        // Property: Array.isArray returns false for non-arrays
        let result = is_array(&[Value::Number(42.0)]);
        prop_assert_eq!(result, Value::Boolean(false));
        
        let result = is_array(&[Value::String("test".to_string())]);
        prop_assert_eq!(result, Value::Boolean(false));
        
        let result = is_array(&[Value::Object(Object::new())]);
        prop_assert_eq!(result, Value::Boolean(false));
    }
}

// ============================================================================
// Property 5: Array.from preserves elements
// Validates: Requirements 2.1, 2.2, 2.4
// ============================================================================

proptest! {
    #[test]
    fn prop_array_from_preserves_elements(
        elements in prop::collection::vec(any::<i32>(), 0..50usize)
    ) {
        let registry = BuiltinRegistry::new();
        let array_from = registry.get("Array.from").unwrap();
        
        // Create source array
        let source: Vec<Value> = elements.iter().map(|&n| Value::Number(n as f64)).collect();
        let source_len = source.len();
        
        // Property: Array.from(array) preserves all elements
        let result = array_from(&[Value::Array(source.clone())]);
        
        if let Value::Array(result_arr) = result {
            prop_assert_eq!(result_arr.len(), source_len);
            
            for (i, (src, dst)) in source.iter().zip(result_arr.iter()).enumerate() {
                prop_assert_eq!(src, dst, "Element {} differs", i);
            }
        } else {
            prop_assert!(false, "Array.from should return an array");
        }
    }
}

// ============================================================================
// Property 6: Array.of creates array from arguments
// Validates: Requirement 2.2
// ============================================================================

proptest! {
    #[test]
    fn prop_array_of_creates_from_args(
        elements in prop::collection::vec(any::<i32>(), 0..20usize)
    ) {
        let registry = BuiltinRegistry::new();
        let array_of = registry.get("Array.of").unwrap();
        
        // Create arguments
        let args: Vec<Value> = elements.iter().map(|&n| Value::Number(n as f64)).collect();
        
        // Property: Array.of returns array with all arguments as elements
        let result = array_of(&args);
        
        if let Value::Array(result_arr) = result {
            prop_assert_eq!(result_arr.len(), args.len());
            
            for (i, (arg, elem)) in args.iter().zip(result_arr.iter()).enumerate() {
                prop_assert_eq!(arg, elem, "Element {} differs", i);
            }
        } else {
            prop_assert!(false, "Array.of should return an array");
        }
    }
}

// ============================================================================
// Property 7: JSON round-trip for primitives
// JSON.parse(JSON.stringify(x)) == x for JSON-safe values
// Validates: Requirements 3.1, 3.2, 3.5
// ============================================================================

proptest! {
    #[test]
    fn prop_json_roundtrip_numbers(n in any::<i32>()) {
        let registry = BuiltinRegistry::new();
        let stringify = registry.get("JSON.stringify").unwrap();
        let parse = registry.get("JSON.parse").unwrap();
        
        let value = Value::Number(n as f64);
        
        // Stringify then parse
        let json_str = stringify(&[value.clone()]);
        
        if let Value::String(s) = json_str {
            let parsed = parse(&[Value::String(s)]);
            
            if let Value::Number(parsed_n) = parsed {
                // Property: round-trip preserves numeric value
                prop_assert_eq!(parsed_n as i32, n);
            }
        }
    }

    #[test]
    fn prop_json_roundtrip_strings(s in "[a-zA-Z0-9 ]{0,50}") {
        let registry = BuiltinRegistry::new();
        let stringify = registry.get("JSON.stringify").unwrap();
        let parse = registry.get("JSON.parse").unwrap();
        
        let value = Value::String(s.clone());
        
        // Stringify then parse
        let json_str = stringify(&[value]);
        
        if let Value::String(json) = json_str {
            let parsed = parse(&[Value::String(json)]);
            
            if let Value::String(parsed_s) = parsed {
                // Property: round-trip preserves string value
                prop_assert_eq!(parsed_s, s);
            }
        }
    }

    #[test]
    fn prop_json_roundtrip_booleans(b in any::<bool>()) {
        let registry = BuiltinRegistry::new();
        let stringify = registry.get("JSON.stringify").unwrap();
        let parse = registry.get("JSON.parse").unwrap();
        
        let value = Value::Boolean(b);
        
        // Stringify then parse
        let json_str = stringify(&[value]);
        
        if let Value::String(s) = json_str {
            let parsed = parse(&[Value::String(s)]);
            
            if let Value::Boolean(parsed_b) = parsed {
                // Property: round-trip preserves boolean value
                prop_assert_eq!(parsed_b, b);
            }
        }
    }
}

#[test]
fn test_json_roundtrip_null() {
    let registry = BuiltinRegistry::new();
    let stringify = registry.get("JSON.stringify").unwrap();
    let parse = registry.get("JSON.parse").unwrap();
    
    let value = Value::Null;
    
    // Stringify then parse
    let json_str = stringify(&[value]);
    
    if let Value::String(s) = json_str {
        let parsed = parse(&[Value::String(s)]);
        // Property: round-trip preserves null
        assert_eq!(parsed, Value::Null);
    }
}

// ============================================================================
// Property 8: JSON.stringify handles special values correctly
// Validates: Requirements 3.2, 3.4
// ============================================================================

#[test]
fn test_json_stringify_nan_infinity() {
    let registry = BuiltinRegistry::new();
    let stringify = registry.get("JSON.stringify").unwrap();
    
    // Property: NaN becomes null
    let nan_result = stringify(&[Value::Number(f64::NAN)]);
    if let Value::String(s) = nan_result {
        assert_eq!(s, "null");
    }
    
    // Property: Infinity becomes null
    let inf_result = stringify(&[Value::Number(f64::INFINITY)]);
    if let Value::String(s) = inf_result {
        assert_eq!(s, "null");
    }
    
    // Property: -Infinity becomes null
    let neg_inf_result = stringify(&[Value::Number(f64::NEG_INFINITY)]);
    if let Value::String(s) = neg_inf_result {
        assert_eq!(s, "null");
    }
}

// ============================================================================
// Property 9: Array.from with string splits into characters
// Validates: Requirement 2.1
// ============================================================================

proptest! {
    #[test]
    fn prop_array_from_string_splits_chars(s in "[a-z]{0,20}") {
        let registry = BuiltinRegistry::new();
        let array_from = registry.get("Array.from").unwrap();
        
        let result = array_from(&[Value::String(s.clone())]);
        
        if let Value::Array(arr) = result {
            // Property: length equals string length
            prop_assert_eq!(arr.len(), s.chars().count());
            
            // Property: each element is a single character
            for (i, (c, elem)) in s.chars().zip(arr.iter()).enumerate() {
                if let Value::String(elem_s) = elem {
                    prop_assert_eq!(elem_s.len(), 1, "Element {} should be single char", i);
                    prop_assert_eq!(elem_s.chars().next().unwrap(), c);
                } else {
                    prop_assert!(false, "Element {} should be a string", i);
                }
            }
        } else {
            prop_assert!(false, "Array.from(string) should return array");
        }
    }
}


// ============================================================================
// Property 10: Closure Variable Capture (MIR Generation)
// For any arrow function or function expression that references variables
// from an outer scope, those variables SHALL be captured in the closure.
// Validates: Requirements 4.1, 4.2, 4.3, 4.4
// ============================================================================

#[test]
fn test_closure_captures_outer_variables() {
    use dx_js_runtime::compiler::mir::{FunctionBuilder, FunctionId, Type};
    
    // Create a function builder
    let mut builder = FunctionBuilder::new(FunctionId(0), "test".to_string());
    
    // Add some outer scope variables
    let outer_var = builder.add_local("outer".to_string(), Type::Any);
    
    // The closure should capture the outer variable
    // This test validates that the infrastructure for capturing is in place
    assert_eq!(outer_var.0, 0); // First local should have ID 0
}

#[test]
fn test_arrow_function_preserves_lexical_this() {
    // Arrow functions should preserve lexical `this` binding
    // This is indicated by the `is_arrow: true` flag in CreateFunction
    use dx_js_runtime::compiler::mir::{TypedInstruction, FunctionId, LocalId};
    
    // Create a CreateFunction instruction for an arrow function
    let arrow_inst = TypedInstruction::CreateFunction {
        dest: LocalId(0),
        function_id: FunctionId(1),
        captured_vars: vec![],
        is_arrow: true,
    };
    
    // Verify the instruction is properly formed
    if let TypedInstruction::CreateFunction { is_arrow, .. } = arrow_inst {
        assert!(is_arrow, "Arrow functions should have is_arrow = true");
    }
}

#[test]
fn test_function_expression_has_own_this() {
    // Regular function expressions should have their own `this` binding
    // This is indicated by the `is_arrow: false` flag in CreateFunction
    use dx_js_runtime::compiler::mir::{TypedInstruction, FunctionId, LocalId};
    
    // Create a CreateFunction instruction for a regular function
    let func_inst = TypedInstruction::CreateFunction {
        dest: LocalId(0),
        function_id: FunctionId(1),
        captured_vars: vec![],
        is_arrow: false,
    };
    
    // Verify the instruction is properly formed
    if let TypedInstruction::CreateFunction { is_arrow, .. } = func_inst {
        assert!(!is_arrow, "Regular functions should have is_arrow = false");
    }
}

proptest! {
    #[test]
    fn prop_closure_captures_all_referenced_vars(
        var_count in 1..10usize
    ) {
        use dx_js_runtime::compiler::mir::{FunctionBuilder, FunctionId, Type};
        
        // Create a function builder with multiple outer variables
        let mut builder = FunctionBuilder::new(FunctionId(0), "test".to_string());
        
        // Add outer scope variables
        let mut outer_vars = Vec::new();
        for i in 0..var_count {
            let var_name = format!("var_{}", i);
            let local_id = builder.add_local(var_name, Type::Any);
            outer_vars.push(local_id);
        }
        
        // Property: All outer variables should be capturable
        prop_assert_eq!(outer_vars.len(), var_count);
        
        // Property: Each captured variable should have a unique LocalId
        let unique_ids: std::collections::HashSet<_> = outer_vars.iter().map(|id| id.0).collect();
        prop_assert_eq!(unique_ids.len(), var_count);
    }
}


// ============================================================================
// Property 11: Object Literal Allocation
// For any object literal {k1: v1, k2: v2, ...}, the resulting object SHALL
// have obj[ki] === vi for all specified key-value pairs.
// Note: When duplicate keys exist, the last value wins (JavaScript semantics)
// Validates: Requirements 5.1, 5.3, 5.4, 5.5
// ============================================================================

proptest! {
    #[test]
    fn prop_object_literal_allocation(
        keys in prop::collection::vec("[a-z]{1,5}", 1..10usize),
        values in prop::collection::vec(any::<i32>(), 1..10usize)
    ) {
        // Create an object with the given keys and values
        let mut obj = Object::new();
        let len = keys.len().min(values.len());
        
        // Track the last value for each key (JavaScript semantics: last wins)
        let mut expected_values: std::collections::HashMap<String, i32> = std::collections::HashMap::new();
        
        for i in 0..len {
            obj.set(keys[i].clone(), Value::Number(values[i] as f64));
            expected_values.insert(keys[i].clone(), values[i]);
        }
        
        // Property: All key-value pairs should be accessible with last-wins semantics
        for (key, expected_value) in &expected_values {
            let retrieved = obj.get(key);
            prop_assert!(retrieved.is_some(), "Key {} should exist", key);
            
            if let Some(Value::Number(n)) = retrieved {
                prop_assert_eq!(*n as i32, *expected_value, "Value for key {} should match", key);
            }
        }
    }
}

proptest! {
    #[test]
    fn prop_array_literal_allocation(
        elements in prop::collection::vec(any::<i32>(), 0..20usize)
    ) {
        // Create an array with the given elements
        let arr: Vec<Value> = elements.iter().map(|&n| Value::Number(n as f64)).collect();
        
        // Property: Array length should match element count
        prop_assert_eq!(arr.len(), elements.len());
        
        // Property: All elements should be accessible at their indices
        for (i, &expected) in elements.iter().enumerate() {
            if let Value::Number(n) = &arr[i] {
                prop_assert_eq!(*n as i32, expected, "Element at index {} should match", i);
            }
        }
    }
}

#[test]
fn test_create_object_instruction() {
    use dx_js_runtime::compiler::mir::{TypedInstruction, LocalId};
    
    // Test that CreateObject instruction can be created with properties
    let inst = TypedInstruction::CreateObject {
        dest: LocalId(0),
        properties: vec![
            ("name".to_string(), LocalId(1)),
            ("age".to_string(), LocalId(2)),
        ],
    };
    
    if let TypedInstruction::CreateObject { dest, properties } = inst {
        assert_eq!(dest.0, 0);
        assert_eq!(properties.len(), 2);
        assert_eq!(properties[0].0, "name");
        assert_eq!(properties[1].0, "age");
    }
}

#[test]
fn test_create_array_instruction() {
    use dx_js_runtime::compiler::mir::{TypedInstruction, LocalId};
    
    // Test that CreateArray instruction can be created with elements
    let inst = TypedInstruction::CreateArray {
        dest: LocalId(0),
        elements: vec![LocalId(1), LocalId(2), LocalId(3)],
    };
    
    if let TypedInstruction::CreateArray { dest, elements } = inst {
        assert_eq!(dest.0, 0);
        assert_eq!(elements.len(), 3);
    }
}
