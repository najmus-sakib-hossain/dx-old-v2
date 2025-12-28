//! Property-based tests for the DX-Py interpreter
//!
//! These tests verify the interpreter's correctness using property-based testing.
//! The main property tested is VM execution equivalence: executing bytecode
//! should produce results consistent with Python semantics.

use proptest::prelude::*;
use dx_py_interpreter::{VirtualMachine, Dispatcher, InterpreterResult};
use dx_py_interpreter::opcodes::Opcode;
use dx_py_core::pylist::PyValue;
use dx_py_core::pyframe::PyFrame;
use dx_py_core::pyfunction::{PyFunction, CodeRef, Parameter, ParameterKind};
use std::sync::Arc;

/// Generate arbitrary integer values within a reasonable range
fn arb_int() -> impl Strategy<Value = i64> {
    -10_000i64..10_000i64
}

/// Generate arbitrary float values
fn arb_float() -> impl Strategy<Value = f64> {
    (-10_000.0f64..10_000.0f64).prop_filter("not nan or inf", |n| n.is_finite())
}

/// Generate arbitrary boolean values
fn arb_bool() -> impl Strategy<Value = bool> {
    prop::bool::ANY
}

/// Generate arbitrary simple PyValue (non-recursive)
fn arb_simple_value() -> impl Strategy<Value = PyValue> {
    prop_oneof![
        Just(PyValue::None),
        arb_bool().prop_map(PyValue::Bool),
        arb_int().prop_map(PyValue::Int),
        arb_float().prop_map(PyValue::Float),
    ]
}

/// Generate arbitrary string values
fn arb_string() -> impl Strategy<Value = String> {
    prop::string::string_regex("[a-zA-Z0-9 ]{0,20}").unwrap()
}

/// Generate arbitrary PyValue including strings
fn arb_value() -> impl Strategy<Value = PyValue> {
    prop_oneof![
        Just(PyValue::None),
        arb_bool().prop_map(PyValue::Bool),
        arb_int().prop_map(PyValue::Int),
        arb_float().prop_map(PyValue::Float),
        arb_string().prop_map(|s| PyValue::Str(Arc::from(s))),
    ]
}

/// Generate pairs of integers for binary operations
fn arb_int_pair() -> impl Strategy<Value = (i64, i64)> {
    (arb_int(), arb_int())
}

/// Generate pairs of integers where the second is non-zero (for division)
fn arb_int_pair_nonzero_divisor() -> impl Strategy<Value = (i64, i64)> {
    (arb_int(), arb_int().prop_filter("non-zero", |n| *n != 0))
}

/// Generate pairs of floats for binary operations
fn arb_float_pair() -> impl Strategy<Value = (f64, f64)> {
    (arb_float(), arb_float())
}

/// Generate pairs of floats where the second is non-zero (for division)
fn arb_float_pair_nonzero_divisor() -> impl Strategy<Value = (f64, f64)> {
    (arb_float(), arb_float().prop_filter("non-zero", |n| n.abs() > 1e-10))
}

/// Helper to create a simple function for testing
fn create_test_function(name: &str, num_locals: u16, num_args: u8) -> Arc<PyFunction> {
    let params: Vec<Parameter> = (0..num_args)
        .map(|i| Parameter {
            name: format!("arg{}", i),
            kind: ParameterKind::PositionalOrKeyword,
            default: None,
            annotation: None,
        })
        .collect();
    
    Arc::new(PyFunction::new(
        name,
        CodeRef {
            bytecode_offset: 0,
            num_locals,
            stack_size: 16,
            num_args,
            num_kwonly_args: 0,
        },
        params,
    ))
}

/// Execute bytecode and return the result
fn execute_bytecode(
    bytecode: Vec<u8>,
    constants: Vec<PyValue>,
    names: Vec<String>,
    locals: Vec<PyValue>,
) -> InterpreterResult<PyValue> {
    let func = create_test_function("test", locals.len() as u16, 0);
    let mut frame = PyFrame::new(func, None);
    
    // Set up locals
    for (i, value) in locals.into_iter().enumerate() {
        frame.set_local(i, value);
    }
    
    let dispatcher = Dispatcher::new(bytecode, constants, names);
    dispatcher.execute(&mut frame)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Feature: dx-py-production-ready, Property 2: VM Execution Equivalence
    /// Validates: Requirements 2.1-2.11
    ///
    /// For any integer addition, the VM SHALL produce the correct sum.
    #[test]
    fn vm_integer_addition((a, b) in arb_int_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,    // Load a
            Opcode::LoadFast as u8, 1, 0,    // Load b
            Opcode::BinaryAdd as u8,         // a + b
            Opcode::Return as u8,            // Return result
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(sum) = result {
            prop_assert_eq!(sum, a + b, "Integer addition failed: {} + {} = {} (expected {})", a, b, sum, a + b);
        } else {
            prop_assert!(false, "Expected Int result, got {:?}", result);
        }
    }

    /// For any integer subtraction, the VM SHALL produce the correct difference.
    #[test]
    fn vm_integer_subtraction((a, b) in arb_int_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinarySub as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(diff) = result {
            prop_assert_eq!(diff, a - b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any integer multiplication, the VM SHALL produce the correct product.
    #[test]
    fn vm_integer_multiplication((a, b) in arb_int_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryMul as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(prod) = result {
            prop_assert_eq!(prod, a * b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any integer floor division with non-zero divisor, the VM SHALL produce the correct quotient.
    #[test]
    fn vm_integer_floor_division((a, b) in arb_int_pair_nonzero_divisor()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryFloorDiv as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(quot) = result {
            prop_assert_eq!(quot, a / b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any integer modulo with non-zero divisor, the VM SHALL produce the correct remainder.
    #[test]
    fn vm_integer_modulo((a, b) in arb_int_pair_nonzero_divisor()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryMod as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(rem) = result {
            prop_assert_eq!(rem, a % b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any float addition, the VM SHALL produce the correct sum.
    #[test]
    fn vm_float_addition((a, b) in arb_float_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryAdd as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Float(a), PyValue::Float(b)],
        ).unwrap();
        
        if let PyValue::Float(sum) = result {
            let expected = a + b;
            prop_assert!((sum - expected).abs() < 1e-10 || (sum.is_nan() && expected.is_nan()),
                "Float addition failed: {} + {} = {} (expected {})", a, b, sum, expected);
        } else {
            prop_assert!(false, "Expected Float result");
        }
    }

    /// For any float division with non-zero divisor, the VM SHALL produce the correct quotient.
    #[test]
    fn vm_float_division((a, b) in arb_float_pair_nonzero_divisor()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryDiv as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Float(a), PyValue::Float(b)],
        ).unwrap();
        
        if let PyValue::Float(quot) = result {
            let expected = a / b;
            prop_assert!((quot - expected).abs() < 1e-10 || (quot.is_nan() && expected.is_nan()),
                "Float division failed: {} / {} = {} (expected {})", a, b, quot, expected);
        } else {
            prop_assert!(false, "Expected Float result");
        }
    }

    /// For any integer negation, the VM SHALL produce the correct negated value.
    #[test]
    fn vm_integer_negation(a in arb_int()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::UnaryNeg as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a)],
        ).unwrap();
        
        if let PyValue::Int(neg) = result {
            prop_assert_eq!(neg, -a);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any boolean, NOT SHALL produce the correct negated value.
    #[test]
    fn vm_boolean_not(a in arb_bool()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::UnaryNot as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Bool(a)],
        ).unwrap();
        
        if let PyValue::Bool(neg) = result {
            prop_assert_eq!(neg, !a);
        } else {
            prop_assert!(false, "Expected Bool result");
        }
    }

    /// For any two integers, comparison operations SHALL produce correct results.
    #[test]
    fn vm_integer_comparison((a, b) in arb_int_pair()) {
        // Test equality
        let bytecode_eq = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::CompareEq as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode_eq,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Bool(eq) = result {
            prop_assert_eq!(eq, a == b);
        } else {
            prop_assert!(false, "Expected Bool result for ==");
        }
        
        // Test less than
        let bytecode_lt = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::CompareLt as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode_lt,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Bool(lt) = result {
            prop_assert_eq!(lt, a < b);
        } else {
            prop_assert!(false, "Expected Bool result for <");
        }
    }

    /// For any value, loading a constant and returning it SHALL preserve the value.
    #[test]
    fn vm_load_const_round_trip(value in arb_simple_value()) {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![value.clone()],
            vec![],
            vec![],
        ).unwrap();
        
        match (&value, &result) {
            (PyValue::None, PyValue::None) => {}
            (PyValue::Bool(a), PyValue::Bool(b)) => prop_assert_eq!(a, b),
            (PyValue::Int(a), PyValue::Int(b)) => prop_assert_eq!(a, b),
            (PyValue::Float(a), PyValue::Float(b)) => {
                prop_assert!((a - b).abs() < 1e-10 || (a.is_nan() && b.is_nan()));
            }
            _ => prop_assert!(false, "Value type mismatch: {:?} vs {:?}", value, result),
        }
    }

    /// For any value stored in a local, loading it SHALL return the same value.
    #[test]
    fn vm_store_load_local_round_trip(value in arb_simple_value()) {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,   // Load constant
            Opcode::StoreFast as u8, 0, 0,  // Store to local 0
            Opcode::LoadFast as u8, 0, 0,   // Load from local 0
            Opcode::Return as u8,           // Return
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![value.clone()],
            vec![],
            vec![PyValue::None], // Pre-allocate local
        ).unwrap();
        
        match (&value, &result) {
            (PyValue::None, PyValue::None) => {}
            (PyValue::Bool(a), PyValue::Bool(b)) => prop_assert_eq!(a, b),
            (PyValue::Int(a), PyValue::Int(b)) => prop_assert_eq!(a, b),
            (PyValue::Float(a), PyValue::Float(b)) => {
                prop_assert!((a - b).abs() < 1e-10 || (a.is_nan() && b.is_nan()));
            }
            _ => prop_assert!(false, "Value type mismatch"),
        }
    }

    /// For any list of values, BUILD_TUPLE SHALL create a tuple with those values.
    #[test]
    fn vm_build_tuple(values in prop::collection::vec(arb_int(), 0..5)) {
        let count = values.len();
        let mut bytecode = Vec::new();
        
        // Load all values as constants
        for i in 0..count {
            bytecode.push(Opcode::LoadConst as u8);
            bytecode.push(i as u8);
            bytecode.push(0);
        }
        
        // Build tuple
        bytecode.push(Opcode::BuildTuple as u8);
        bytecode.push(count as u8);
        bytecode.push(0);
        
        // Return
        bytecode.push(Opcode::Return as u8);
        
        let constants: Vec<PyValue> = values.iter().map(|&v| PyValue::Int(v)).collect();
        
        let result = execute_bytecode(bytecode, constants, vec![], vec![]).unwrap();
        
        if let PyValue::Tuple(tuple) = result {
            prop_assert_eq!(tuple.len(), count);
            for (i, &expected) in values.iter().enumerate() {
                if let Ok(PyValue::Int(actual)) = tuple.getitem(i as i64) {
                    prop_assert_eq!(actual, expected);
                } else {
                    prop_assert!(false, "Expected Int at index {}", i);
                }
            }
        } else {
            prop_assert!(false, "Expected Tuple result");
        }
    }

    /// For any list of values, BUILD_LIST SHALL create a list with those values.
    #[test]
    fn vm_build_list(values in prop::collection::vec(arb_int(), 0..5)) {
        let count = values.len();
        let mut bytecode = Vec::new();
        
        // Load all values as constants
        for i in 0..count {
            bytecode.push(Opcode::LoadConst as u8);
            bytecode.push(i as u8);
            bytecode.push(0);
        }
        
        // Build list
        bytecode.push(Opcode::BuildList as u8);
        bytecode.push(count as u8);
        bytecode.push(0);
        
        // Return
        bytecode.push(Opcode::Return as u8);
        
        let constants: Vec<PyValue> = values.iter().map(|&v| PyValue::Int(v)).collect();
        
        let result = execute_bytecode(bytecode, constants, vec![], vec![]).unwrap();
        
        if let PyValue::List(list) = result {
            prop_assert_eq!(list.len(), count);
            for (i, &expected) in values.iter().enumerate() {
                if let Ok(PyValue::Int(actual)) = list.getitem(i as i64) {
                    prop_assert_eq!(actual, expected);
                } else {
                    prop_assert!(false, "Expected Int at index {}", i);
                }
            }
        } else {
            prop_assert!(false, "Expected List result");
        }
    }

    /// For any conditional jump, the VM SHALL take the correct branch.
    #[test]
    fn vm_conditional_jump(condition in arb_bool()) {
        // if condition: return 1 else: return 0
        // Bytecode layout:
        // 0: LoadFast 0, 0       (3 bytes)
        // 3: PopJumpIfFalse 10, 0 (3 bytes) - jump to offset 10 if false
        // 6: LoadConst 0, 0      (3 bytes) - load 1
        // 9: Return              (1 byte)
        // 10: LoadConst 1, 0     (3 bytes) - load 0
        // 13: Return             (1 byte)
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,       // 0-2: Load condition
            Opcode::PopJumpIfFalse as u8, 10, 0, // 3-5: Jump to offset 10 if false
            Opcode::LoadConst as u8, 0, 0,     // 6-8: Load 1 (true branch)
            Opcode::Return as u8,              // 9: Return 1
            Opcode::LoadConst as u8, 1, 0,     // 10-12: Load 0 (false branch)
            Opcode::Return as u8,              // 13: Return 0
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::Int(1), PyValue::Int(0)],
            vec![],
            vec![PyValue::Bool(condition)],
        ).unwrap();
        
        if let PyValue::Int(v) = result {
            let expected = if condition { 1 } else { 0 };
            prop_assert_eq!(v, expected);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any bitwise AND operation, the VM SHALL produce the correct result.
    #[test]
    fn vm_bitwise_and((a, b) in arb_int_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryAnd as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(res) = result {
            prop_assert_eq!(res, a & b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any bitwise OR operation, the VM SHALL produce the correct result.
    #[test]
    fn vm_bitwise_or((a, b) in arb_int_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryOr as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(res) = result {
            prop_assert_eq!(res, a | b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }

    /// For any bitwise XOR operation, the VM SHALL produce the correct result.
    #[test]
    fn vm_bitwise_xor((a, b) in arb_int_pair()) {
        let bytecode = vec![
            Opcode::LoadFast as u8, 0, 0,
            Opcode::LoadFast as u8, 1, 0,
            Opcode::BinaryXor as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![],
            vec![],
            vec![PyValue::Int(a), PyValue::Int(b)],
        ).unwrap();
        
        if let PyValue::Int(res) = result {
            prop_assert_eq!(res, a ^ b);
        } else {
            prop_assert!(false, "Expected Int result");
        }
    }
}

/// Additional specific tests for edge cases
#[cfg(test)]
mod specific_tests {
    use super::*;

    #[test]
    fn test_division_by_zero_int() {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::LoadConst as u8, 1, 0,
            Opcode::BinaryFloorDiv as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::Int(10), PyValue::Int(0)],
            vec![],
            vec![],
        );
        
        assert!(result.is_err(), "Division by zero should fail");
    }

    #[test]
    fn test_modulo_by_zero() {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::LoadConst as u8, 1, 0,
            Opcode::BinaryMod as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::Int(10), PyValue::Int(0)],
            vec![],
            vec![],
        );
        
        assert!(result.is_err(), "Modulo by zero should fail");
    }

    #[test]
    fn test_string_concatenation() {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::LoadConst as u8, 1, 0,
            Opcode::BinaryAdd as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![
                PyValue::Str(Arc::from("hello")),
                PyValue::Str(Arc::from(" world")),
            ],
            vec![],
            vec![],
        ).unwrap();
        
        if let PyValue::Str(s) = result {
            assert_eq!(&*s, "hello world");
        } else {
            panic!("Expected Str result");
        }
    }

    #[test]
    fn test_string_repetition() {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::LoadConst as u8, 1, 0,
            Opcode::BinaryMul as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![
                PyValue::Str(Arc::from("ab")),
                PyValue::Int(3),
            ],
            vec![],
            vec![],
        ).unwrap();
        
        if let PyValue::Str(s) = result {
            assert_eq!(&*s, "ababab");
        } else {
            panic!("Expected Str result");
        }
    }

    #[test]
    fn test_stack_operations() {
        // Test DUP: push 5, dup, add -> should be 10
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,  // Push 5
            Opcode::Dup as u8,              // Duplicate
            Opcode::BinaryAdd as u8,        // Add
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::Int(5)],
            vec![],
            vec![],
        ).unwrap();
        
        if let PyValue::Int(v) = result {
            assert_eq!(v, 10);
        } else {
            panic!("Expected Int result");
        }
    }

    #[test]
    fn test_rot2() {
        // Push 1, 2, rot2, return top -> should be 1
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,  // Push 1
            Opcode::LoadConst as u8, 1, 0,  // Push 2
            Opcode::Rot2 as u8,             // Swap
            Opcode::Return as u8,           // Return top (was 1)
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::Int(1), PyValue::Int(2)],
            vec![],
            vec![],
        ).unwrap();
        
        if let PyValue::Int(v) = result {
            assert_eq!(v, 1);
        } else {
            panic!("Expected Int result");
        }
    }

    #[test]
    fn test_none_comparison() {
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::LoadConst as u8, 0, 0,
            Opcode::CompareIs as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::None],
            vec![],
            vec![],
        ).unwrap();
        
        if let PyValue::Bool(b) = result {
            assert!(b, "None is None should be True");
        } else {
            panic!("Expected Bool result");
        }
    }

    #[test]
    fn test_mixed_type_arithmetic() {
        // int + float should produce float
        let bytecode = vec![
            Opcode::LoadConst as u8, 0, 0,
            Opcode::LoadConst as u8, 1, 0,
            Opcode::BinaryAdd as u8,
            Opcode::Return as u8,
        ];
        
        let result = execute_bytecode(
            bytecode,
            vec![PyValue::Int(5), PyValue::Float(2.5)],
            vec![],
            vec![],
        ).unwrap();
        
        if let PyValue::Float(f) = result {
            assert!((f - 7.5).abs() < 1e-10);
        } else {
            panic!("Expected Float result");
        }
    }
}
